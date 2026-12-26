use super::{ChatMessage, ProviderConfig, Reply};
use crate::tools::{ToolCall, ToolSpec};
use serde_json::{Value, json};
use std::time::Duration;

pub(super) fn all_available_models() -> Vec<&'static str> {
    vec!["qwen3.8", "qwen3.6"]
}

pub(super) async fn send(
    _config: &ProviderConfig,
    _history: &[ChatMessage],
    _tools: &[ToolSpec],
) -> Result<Reply, Box<dyn std::error::Error>> {
    let mut messages: Vec<Value> = vec![json!({
        "role": "system",
        "content": _config.system_prompt
    })];

    for entry in _history {
        match entry {
            ChatMessage::User(text) => {
                messages.push(json!({
                    "role": "user",
                    "content": text,
                }));
            }
            ChatMessage::Assistant(text) => {
                messages.push(json!({
                    "role": "assistant",
                    "content": text
                }));
            }
            ChatMessage::ToolCalls { calls, .. } => {
                let tool_calls: Vec<Value> = calls
                    .iter()
                    .map(|c| {
                        json!({
                            "function": {
                                "name": c.name,
                                "arguments": c.args
                            }
                        })
                    })
                    .collect();

                messages.push(json!({"role": "assistant", "tool_calls": tool_calls}));
            }
            ChatMessage::ToolResult { name, output, .. } => {
                messages.push(json!({
                    "role": "tool",
                    "tool_name": name,
                    "content": output,

                }));
            }
        }
    }

    let tool_list: Vec<Value> = _tools
        .iter()
        .map(|t| {
            json!({
                "type": "function",
                "function": {
                    "name": t.name,
                    "description": t.description,
                    "parameters": t.parameters
                }
            })
        })
        .collect();

    let body = json!({
        "model": _config.model,
        "messages": messages,
        "tools": tool_list,
        "stream": false,
        "options": {
            "temperature":_config.temp,
            "top_p": _config.top_p,
            "top_k": _config.top_k,
        }
    });

    let client = reqwest::Client::new();

    let response: Value = client
        .post("http://localhost:11434/api/chat")
        .timeout(Duration::from_secs(120))
        .json(&body) // turn body to JSON for the request
        .send()
        .await? //Waits for the server and return on error.
        .json()
        .await?; //read the reply body as json. 

    // Ollama sends the error as a plain string: {"error": "model 'x' not found"}.
    if let Some(msg) = response["error"].as_str() {
        return Err(format!("Ollama error: {msg}").into());
    }

    if let Some(calls) = response["message"]["tool_calls"].as_array() {
        let calls: Vec<ToolCall> = calls
            .iter()
            .map(|c| ToolCall {
                id: None, // Ollama does not give ids to tool calls.
                name: c["function"]["name"].as_str().unwrap_or("").to_string(),
                args: c["function"]["arguments"].clone(),
                signature: None, //This is just for gemini.
            })
            .collect();
        if !calls.is_empty() {
            return Ok(Reply::ToolCalls {
                calls,
                reasoning: None,
            });
        };
    };

    // The end part is pretty-print, to see the shape. but is it build in or not I do not know.
    // println!("{response:#}");

    let answer = response["message"]["content"]
        .as_str()
        .unwrap_or("")
        .to_string();

    Ok(Reply::Text(answer))
}
