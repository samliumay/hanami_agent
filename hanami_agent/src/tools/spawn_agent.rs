//! Tool that spawns an isolated subagent (built-in `explorer`/`coder` or custom definitions
//! from `.hanami/agents/*.json`) to handle a subtask.
//!
//! Each subagent gets its own fresh `Vec<ChatMessage>` history, its own `system_prompt`,
//! and a filtered & enforced list of allowed tools, while reusing the parent's provider/model/API key.

use super::ToolSpec;
use crate::helpers::{subagent_management, subagent_type_management};
use crate::providers::ProviderConfig;
use serde_json::{Value, json};

pub(super) fn spec() -> ToolSpec {
    // Collect all built-in and `.hanami/agents/*.json` subagent definitions so the JSON Schema
    // `enum` stays in sync with whatever subagents are currently available.
    let subagents = subagent_type_management::load_all_types();
    let agent_names: Vec<String> = subagents.iter().map(|a| a.name.clone()).collect();
    let agent_descriptions: Vec<String> = subagents
        .iter()
        .map(|a| format!("'{}': {}", a.name, a.description))
        .collect();

    ToolSpec {
        name: "create_subagent",
        description: "Spawns a specialized subagent with its own isolated context to complete a subtask.",
        parameters: json!({
            "type": "object",
            "properties": {
                "agent": {
                    "type": "string",
                    "enum": agent_names,
                    "description": format!("Which specialized subagent to run ({}).", agent_descriptions.join("; "))
                },
                "user_prompt": {
                    "type": "string",
                    "description": "The task instructions and context given to the subagent."
                }
            },
            "required": ["agent", "user_prompt"]
        }),
    }
}

pub(super) async fn run(args: &Value, parent_config: &ProviderConfig) -> String {
    let Some(agent_name) = args["agent"].as_str() else {
        return String::from("Error: missing 'agent' argument.");
    };
    let Some(user_prompt) = args["user_prompt"].as_str() else {
        return String::from("Error: missing 'user_prompt' argument.");
    };

    subagent_management::run_subagent(agent_name, user_prompt, parent_config).await
}
