//! Manages subagent type definitions: built-in presets (`explorer`, `coder`) plus
//! custom JSON definitions stored in `.hanami/agents/*.json`.
//!
//! Each `.json` file in `.hanami/agents/` defines a [`SubagentType`]:
//! ```json
//! {
//!   "name": "reviewer",
//!   "description": "Reads code and reports bugs without editing files.",
//!   "system_prompt": "You are a code reviewer. Be concise and specific.",
//!   "tools": ["read_file", "get_current_time"],
//!   "max_rounds": 6
//! }
//! ```
//!
//! If a custom file uses the same `name` as a built-in agent, it overrides the built-in
//! definition. `"create_subagent"` is always stripped from custom tool lists so subagents
//! cannot recursively spawn more subagents.

use crate::agents::{AGENTS, AgentDef};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Default directory where custom subagent `.json` definitions live.
pub const DEFAULT_AGENTS_DIR: &str = ".hanami/agents";

/// Default maximum tool-calling rounds when `max_rounds` is omitted or `0`.
pub const DEFAULT_MAX_ROUNDS: usize = 6;

/// Upper bound on `max_rounds` for custom subagents to prevent runaway loops.
pub const MAX_ALLOWED_ROUNDS: usize = 20;

/// Tools that a subagent is allowed to declare.
/// `"create_subagent"` is intentionally excluded to prevent recursive spawning.
pub const KNOWN_SUBAGENT_TOOLS: &[&str] = &[
    "read_file",
    "write_file",
    "edit_file",
    "run_command",
    "get_current_time",
];

fn default_max_rounds() -> usize {
    DEFAULT_MAX_ROUNDS
}

/// Owned, serializable definition of a subagent type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubagentType {
    pub name: String,
    pub description: String,
    pub system_prompt: String,
    #[serde(default)]
    pub tools: Vec<String>,
    #[serde(default = "default_max_rounds")]
    pub max_rounds: usize,
}

impl From<&AgentDef> for SubagentType {
    fn from(def: &AgentDef) -> Self {
        Self {
            name: def.name.to_string(),
            description: def.description.to_string(),
            system_prompt: def.system_prompt.to_string(),
            tools: def.tools.iter().map(|t| (*t).to_string()).collect(),
            max_rounds: def.max_rounds,
        }
    }
}

/// Ensures `.hanami/agents/` exists so users can drop custom subagent JSON files into it.
pub async fn ensure_agents_dir() -> std::io::Result<()> {
    tokio::fs::create_dir_all(DEFAULT_AGENTS_DIR).await
}

/// Returns true if `name` is safe to use as both a subagent identifier and a `.json` filename.
///
/// Only ASCII letters, digits, `_`, and `-` are allowed (1..=64 chars, starting with a letter
/// or digit). This blocks path-traversal names such as `../evil`.
pub fn is_valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    name.len() <= 64
        && first.is_ascii_alphanumeric()
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// Validates and normalizes a [`SubagentType`], returning a clean copy or an error message.
///
/// - Trims whitespace on `name`, `description`, and `system_prompt`.
/// - Clamps `max_rounds` into `1..=MAX_ALLOWED_ROUNDS` (`0` becomes [`DEFAULT_MAX_ROUNDS`]).
/// - Deduplicates `tools` and drops `"create_subagent"` or unknown tool names.
pub fn validate_and_normalize(mut def: SubagentType) -> Result<SubagentType, String> {
    def.name = def.name.trim().to_string();
    def.description = def.description.trim().to_string();
    def.system_prompt = def.system_prompt.trim().to_string();

    if !is_valid_name(&def.name) {
        return Err(format!(
            "invalid subagent name '{}': use 1-64 ASCII letters, digits, '_' or '-', starting with a letter or digit",
            def.name
        ));
    }
    if def.description.is_empty() {
        return Err(format!(
            "subagent '{}' must have a non-empty 'description'",
            def.name
        ));
    }
    if def.system_prompt.is_empty() {
        return Err(format!(
            "subagent '{}' must have a non-empty 'system_prompt'",
            def.name
        ));
    }

    if def.max_rounds == 0 {
        def.max_rounds = DEFAULT_MAX_ROUNDS;
    } else if def.max_rounds > MAX_ALLOWED_ROUNDS {
        def.max_rounds = MAX_ALLOWED_ROUNDS;
    }

    let mut clean_tools = Vec::new();
    for raw in def.tools {
        let tool = raw.trim();
        if tool.is_empty() {
            continue;
        }
        if tool == "create_subagent" {
            eprintln!(
                "Warning: subagent '{}' cannot include 'create_subagent'; ignoring it.",
                def.name
            );
            continue;
        }
        if !KNOWN_SUBAGENT_TOOLS.contains(&tool) {
            eprintln!(
                "Warning: subagent '{}' references unknown tool '{tool}'; ignoring it.",
                def.name
            );
            continue;
        }
        if !clean_tools.iter().any(|t| t == tool) {
            clean_tools.push(tool.to_string());
        }
    }
    def.tools = clean_tools;

    Ok(def)
}

/// Returns the built-in subagent presets converted into owned [`SubagentType`] values.
pub fn builtin_types() -> Vec<SubagentType> {
    AGENTS.iter().map(SubagentType::from).collect()
}

/// Returns true if `name` matches one of the built-in presets (`explorer`, `coder`).
pub fn is_builtin_name(name: &str) -> bool {
    crate::agents::find_agent(name).is_some()
}

/// Loads all built-in subagents plus any valid custom `.json` definitions in `.hanami/agents/`.
pub fn load_all_types() -> Vec<SubagentType> {
    load_all_types_from(Path::new(DEFAULT_AGENTS_DIR))
}

/// Loads all built-in subagents merged with valid `*.json` files from `dir`.
///
/// If a file in `dir` defines a subagent with the same name as a built-in preset, the custom
/// file overrides that preset. Malformed files log a warning to stderr and are skipped.
pub fn load_all_types_from(dir: &Path) -> Vec<SubagentType> {
    let mut types = builtin_types();

    let Ok(entries) = std::fs::read_dir(dir) else {
        return types;
    };

    let mut json_paths: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    json_paths.sort();

    for path in json_paths {
        let content = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) => {
                eprintln!(
                    "Warning: could not read subagent file '{}': {e}",
                    path.display()
                );
                continue;
            }
        };

        let parsed: SubagentType = match serde_json::from_str(&content) {
            Ok(def) => def,
            Err(e) => {
                eprintln!(
                    "Warning: invalid JSON in subagent file '{}': {e}",
                    path.display()
                );
                continue;
            }
        };

        let normalized = match validate_and_normalize(parsed) {
            Ok(def) => def,
            Err(e) => {
                eprintln!("Warning: skipping subagent file '{}': {e}", path.display());
                continue;
            }
        };

        if let Some(existing) = types.iter_mut().find(|t| t.name == normalized.name) {
            *existing = normalized;
        } else {
            types.push(normalized);
        }
    }

    types
}

/// Looks up a subagent type by name across built-in presets and `.hanami/agents/`.
pub fn find_type(name: &str) -> Option<SubagentType> {
    find_type_in(Path::new(DEFAULT_AGENTS_DIR), name)
}

/// Looks up a subagent type by name across built-in presets and `dir`.
pub fn find_type_in(dir: &Path, name: &str) -> Option<SubagentType> {
    load_all_types_from(dir)
        .into_iter()
        .find(|t| t.name == name)
}

/// Lists the names of custom subagent `.json` files stored in `.hanami/agents/`.
pub fn list_custom_type_names() -> Vec<String> {
    list_custom_type_names_in(Path::new(DEFAULT_AGENTS_DIR))
}

/// Lists the names of custom subagent `.json` files stored in `dir`.
pub fn list_custom_type_names_in(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };

    let mut names: Vec<String> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|ext| ext == "json"))
        .filter_map(|p| {
            p.file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
        })
        .collect();
    names.sort();
    names
}

/// Validates and saves a custom subagent definition into `.hanami/agents/<name>.json`.
pub fn save_type(def: &SubagentType) -> Result<PathBuf, String> {
    save_type_to(Path::new(DEFAULT_AGENTS_DIR), def)
}

/// Validates and saves a custom subagent definition into `<dir>/<name>.json`.
pub fn save_type_to(dir: &Path, def: &SubagentType) -> Result<PathBuf, String> {
    let normalized = validate_and_normalize(def.clone())?;

    std::fs::create_dir_all(dir)
        .map_err(|e| format!("could not create '{}': {e}", dir.display()))?;

    let path = dir.join(format!("{}.json", normalized.name));
    let json = serde_json::to_string_pretty(&normalized)
        .map_err(|e| format!("could not serialize subagent '{}': {e}", normalized.name))?;

    std::fs::write(&path, format!("{json}\n"))
        .map_err(|e| format!("could not write '{}': {e}", path.display()))?;

    Ok(path)
}

/// Removes `.hanami/agents/<name>.json` if it exists.
/// Returns `Ok(true)` if removed, `Ok(false)` if no custom file existed.
pub fn delete_type(name: &str) -> Result<bool, String> {
    delete_type_in(Path::new(DEFAULT_AGENTS_DIR), name)
}

/// Removes `<dir>/<name>.json` if it exists.
pub fn delete_type_in(dir: &Path, name: &str) -> Result<bool, String> {
    if !is_valid_name(name) {
        return Err(format!("invalid subagent name '{name}'"));
    }

    let path = dir.join(format!("{name}.json"));
    if !path.exists() {
        return Ok(false);
    }

    std::fs::remove_file(&path)
        .map_err(|e| format!("could not remove '{}': {e}", path.display()))?;
    Ok(true)
}

/// Formats all subagent types into a readable summary for terminal display.
pub fn format_types_summary(types: &[SubagentType]) -> String {
    let mut out = String::from("Available subagents:\n");
    for t in types {
        let origin = if is_builtin_name(&t.name) {
            "built-in"
        } else {
            "custom"
        };
        let tools = if t.tools.is_empty() {
            String::from("(none)")
        } else {
            t.tools.join(", ")
        };
        out.push_str(&format!(
            "  - {} [{}] (max_rounds: {})\n    {}\n    tools: {}\n",
            t.name, origin, t.max_rounds, t.description, tools
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "hanami_subagent_type_test_{label}_{}_{}",
            std::process::id(),
            nanos
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn missing_dir_falls_back_to_builtins() {
        let missing = std::env::temp_dir().join("hanami_does_not_exist_agents_dir");
        let types = load_all_types_from(&missing);
        let names: Vec<&str> = types.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, vec!["explorer", "coder"]);
    }

    #[test]
    fn save_load_and_delete_custom_subagent() {
        let dir = make_temp_dir("crud");
        let custom = SubagentType {
            name: "reviewer".to_string(),
            description: "Reviews code for bugs without changing files.".to_string(),
            system_prompt: "You are a concise code reviewer.".to_string(),
            tools: vec![
                "read_file".to_string(),
                "create_subagent".to_string(), // must be stripped
                "read_file".to_string(),       // duplicate must be removed
                "nonexistent_tool".to_string(),
            ],
            max_rounds: 5,
        };

        let saved_path = save_type_to(&dir, &custom).unwrap();
        assert!(saved_path.is_file());

        let loaded = find_type_in(&dir, "reviewer").unwrap();
        assert_eq!(loaded.name, "reviewer");
        assert_eq!(loaded.tools, vec!["read_file"]);
        assert_eq!(loaded.max_rounds, 5);

        assert!(delete_type_in(&dir, "reviewer").unwrap());
        assert!(find_type_in(&dir, "reviewer").is_none());
        assert!(!delete_type_in(&dir, "reviewer").unwrap());

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn custom_file_overrides_builtin_and_malformed_file_is_skipped() {
        let dir = make_temp_dir("override");

        let custom_explorer = SubagentType {
            name: "explorer".to_string(),
            description: "Custom explorer override.".to_string(),
            system_prompt: "Custom prompt.".to_string(),
            tools: vec!["read_file".to_string()],
            max_rounds: 99, // clamped to MAX_ALLOWED_ROUNDS
        };
        save_type_to(&dir, &custom_explorer).unwrap();
        std::fs::write(dir.join("broken.json"), "{ not valid json").unwrap();

        let types = load_all_types_from(&dir);
        assert_eq!(types.len(), 2);
        let explorer = types.iter().find(|t| t.name == "explorer").unwrap();
        assert_eq!(explorer.description, "Custom explorer override.");
        assert_eq!(explorer.max_rounds, MAX_ALLOWED_ROUNDS);

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn rejects_invalid_and_traversal_names() {
        assert!(!is_valid_name(""));
        assert!(!is_valid_name("../evil"));
        assert!(!is_valid_name("foo/bar"));
        assert!(!is_valid_name("-starts-with-dash"));
        assert!(is_valid_name("reviewer_v2-fast"));
    }
}
