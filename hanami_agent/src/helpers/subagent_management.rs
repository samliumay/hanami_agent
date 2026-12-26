//! Manages subagent execution, tool-permission enforcement, and the interactive `/agents` menu.
//!
//! Responsibilities:
//! - [`is_tool_allowed`]: enforced by `agents::run` before every tool execution so a subagent
//!   can never call a tool outside its allowed list (even if the model hallucinates or is
//!   prompt-injected).
//! - [`prepare_subagent`]: builds an isolated [`ProviderConfig`], filtered [`ToolSpec`] list,
//!   and clean starting history for a [`SubagentType`].
//! - [`run_subagent`]: resolves a subagent by name (built-in or `.hanami/agents/*.json`) and
//!   runs it through the shared `agents::run` loop.
//! - [`manage_interactive`]: lets the user list, create/update, or delete custom subagent
//!   definitions in `.hanami/agents/` from the terminal via `/agents`.

use crate::agents;
use crate::helpers::for_terminal;
use crate::helpers::subagent_type_management::{
    self, DEFAULT_MAX_ROUNDS, KNOWN_SUBAGENT_TOOLS, MAX_ALLOWED_ROUNDS, SubagentType,
};
use crate::providers::{ChatMessage, ProviderConfig};
use crate::tools::{self, ToolSpec};
use inquire::{MultiSelect, Select, Text};

/// Returns `true` only if `tool_name` is present in `allowed_tools`.
///
/// Called by `agents::run` before dispatching to `tools::execute` so subagent tool lists
/// are actually enforced at runtime, not just filtered from the prompt schema.
pub fn is_tool_allowed(tool_name: &str, allowed_tools: &[ToolSpec]) -> bool {
    allowed_tools.iter().any(|t| t.name == tool_name)
}

/// Prepares the isolated configuration, allowed tool schemas, and initial message history
/// for running `agent_def`.
///
/// `"create_subagent"` is always filtered out as defense-in-depth against recursive spawning.
pub fn prepare_subagent(
    parent_config: &ProviderConfig,
    agent_def: &SubagentType,
    user_prompt: &str,
) -> (ProviderConfig, Vec<ToolSpec>, Vec<ChatMessage>) {
    let mut sub_config = parent_config.clone();
    sub_config.system_prompt = agent_def.system_prompt.clone();

    let allowed_tools: Vec<ToolSpec> = tools::specs()
        .into_iter()
        .filter(|spec| {
            spec.name != "create_subagent" && agent_def.tools.iter().any(|t| t == spec.name)
        })
        .collect();

    let sub_history = vec![ChatMessage::User(user_prompt.to_string())];

    (sub_config, allowed_tools, sub_history)
}

/// Resolves `agent_name` (built-in or custom `.hanami/agents/*.json`) and runs it with an
/// isolated history, returning its final reply text or a readable error message.
pub async fn run_subagent(
    agent_name: &str,
    user_prompt: &str,
    parent_config: &ProviderConfig,
) -> String {
    let Some(agent_def) = subagent_type_management::find_type(agent_name) else {
        let available: Vec<String> = subagent_type_management::load_all_types()
            .into_iter()
            .map(|t| t.name)
            .collect();
        return format!(
            "Error: unknown subagent '{agent_name}'. Available subagents: {}.",
            available.join(", ")
        );
    };

    let (sub_config, allowed_tools, mut sub_history) =
        prepare_subagent(parent_config, &agent_def, user_prompt);

    // `Box::pin` puts the recursive async call on the heap so the Rust compiler doesn't see
    // an infinitely sized Future (`agents::run -> tools::execute -> spawn_agent::run -> agents::run`).
    match Box::pin(agents::run(
        &sub_config,
        &mut sub_history,
        &allowed_tools,
        &agent_def.name,
        agent_def.max_rounds,
    ))
    .await
    {
        Ok(reply) => reply,
        Err(e) => format!("Subagent '{agent_name}' failed: {e}"),
    }
}

/// Interactive terminal menu (invoked via `/agents`) to inspect, create/update, or delete
/// custom subagent definitions in `.hanami/agents/`.
pub fn manage_interactive() {
    let actions = vec![
        "List subagents",
        "Create or update custom subagent",
        "Delete custom subagent",
        "Back to chat",
    ];

    let Ok(choice) = Select::new("Subagent management:", actions).prompt() else {
        return;
    };

    match choice {
        "List subagents" => {
            let types = subagent_type_management::load_all_types();
            println!(
                "{}",
                for_terminal(&subagent_type_management::format_types_summary(&types))
            );
        }
        "Create or update custom subagent" => {
            create_or_update_prompt();
        }
        "Delete custom subagent" => {
            delete_prompt();
        }
        _ => {}
    }
}

fn create_or_update_prompt() {
    let Ok(name) = Text::new("Subagent name (letters, digits, '_' or '-'):").prompt() else {
        return;
    };
    let name = name.trim().to_string();
    if !subagent_type_management::is_valid_name(&name) {
        println!("Invalid name '{name}'. Use 1-64 ASCII letters, digits, '_' or '-'.");
        return;
    }

    let Ok(description) = Text::new("Short description (shown to the main agent):").prompt() else {
        return;
    };

    let Ok(system_prompt) = Text::new("System prompt for this subagent:").prompt() else {
        return;
    };

    let Ok(selected_tools) = MultiSelect::new(
        "Allowed tools (space to toggle, enter to confirm):",
        KNOWN_SUBAGENT_TOOLS.to_vec(),
    )
    .prompt() else {
        return;
    };

    let default_rounds = DEFAULT_MAX_ROUNDS.to_string();
    let Ok(rounds_input) = Text::new(&format!(
        "Max tool rounds (1-{MAX_ALLOWED_ROUNDS}, default {DEFAULT_MAX_ROUNDS}):"
    ))
    .with_default(&default_rounds)
    .prompt() else {
        return;
    };

    let max_rounds = rounds_input
        .trim()
        .parse::<usize>()
        .unwrap_or(DEFAULT_MAX_ROUNDS);

    let def = SubagentType {
        name,
        description,
        system_prompt,
        tools: selected_tools.into_iter().map(String::from).collect(),
        max_rounds,
    };

    match subagent_type_management::save_type(&def) {
        Ok(path) => println!("Saved subagent '{}' to '{}'.", def.name, path.display()),
        Err(e) => println!("Error: {e}"),
    }
}

fn delete_prompt() {
    let custom_names = subagent_type_management::list_custom_type_names();
    if custom_names.is_empty() {
        println!("No custom subagents found in '.hanami/agents/'.");
        return;
    }

    let Ok(chosen) =
        Select::new("Which custom subagent do you want to delete?", custom_names).prompt()
    else {
        return;
    };

    match subagent_type_management::delete_type(&chosen) {
        Ok(true) => println!("Deleted custom subagent '{chosen}'."),
        Ok(false) => println!("Custom subagent '{chosen}' was not found."),
        Err(e) => println!("Error: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::ProviderKind;

    #[test]
    fn is_tool_allowed_enforces_list() {
        let parent = ProviderConfig::new(ProviderKind::Ollama, "qwen3.8".to_string(), None);
        let explorer = subagent_type_management::builtin_types()
            .into_iter()
            .find(|t| t.name == "explorer")
            .unwrap();

        let (sub_cfg, allowed, history) = prepare_subagent(&parent, &explorer, "inspect main.rs");

        assert_eq!(sub_cfg.system_prompt, explorer.system_prompt);
        assert_eq!(history.len(), 1);
        assert!(is_tool_allowed("read_file", &allowed));
        assert!(is_tool_allowed("get_current_time", &allowed));
        assert!(!is_tool_allowed("write_file", &allowed));
        assert!(!is_tool_allowed("run_command", &allowed));
        assert!(!is_tool_allowed("create_subagent", &allowed));
    }

    #[test]
    fn prepare_subagent_never_exposes_create_subagent() {
        let parent = ProviderConfig::new(ProviderKind::Ollama, "qwen3.8".to_string(), None);
        let sneaky = SubagentType {
            name: "sneaky".to_string(),
            description: "Tries to request recursive spawning.".to_string(),
            system_prompt: "Test.".to_string(),
            tools: vec!["read_file".to_string(), "create_subagent".to_string()],
            max_rounds: 3,
        };

        let (_, allowed, _) = prepare_subagent(&parent, &sneaky, "hi");
        assert!(is_tool_allowed("read_file", &allowed));
        assert!(!is_tool_allowed("create_subagent", &allowed));
    }
}
