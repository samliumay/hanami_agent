# Known limitations

This page describes how the current code behaves where that is weaker than you might expect. Each
item was checked against the source. They are listed so you can work around them; fixes are
welcome.

## Security-related

### Subagent tool lists are not enforced

A subagent's `tools` list in [`agents.rs`](../hanami_agent/src/agents.rs) is used only to filter
the tool schemas sent to the subagent's model (`spawn_agent::run`). `tools::execute()` does not
know which agent is calling and runs any tool name it recognises.

So if an `explorer` model calls `write_file`, `run_command` or `create_subagent` anyway (by
hallucinating a name it was not shown, or because injected text told it to), the call runs. The
normal approval prompt still appears for `write_file`, `edit_file` and `run_command`, so read the
`[explorer -> tool]` line above the prompt. A `create_subagent` call from a subagent would run
without a prompt, and nesting has no depth limit beyond each subagent's round limit.

### `create_subagent` runs without approval

`needs_aproval()` in [`tools.rs`](../hanami_agent/src/tools.rs) has no case for `create_subagent`,
so it falls through to `_ => false`. Starting a subagent never asks. The subagent's own
`write_file`, `edit_file` and `run_command` calls (and `read_file` outside the folder) still ask,
but each subagent run costs provider calls (up to 6 or 10 rounds) without your say.

### `.hanami/.env` is written with default permissions

[`env_config.rs`](../hanami_agent/src/configuration/env_config.rs) creates and rewrites the file
with `tokio::fs::write`, which uses the default mode (usually `0644`). API keys in it may be
readable by other local users. Run `chmod 600 .hanami/.env` yourself. See
[Security](security.md#where-api-keys-are-stored).

### Some printed text is not escaped

The arguments in the `[label -> tool]` line and error messages printed by `main.rs` do not pass
through `for_terminal()`. JSON escapes most control characters in the arguments, but not bidi
characters. See [Security](security.md#terminal-escaping).

## Provider handling

### The HTTP status of provider responses is not checked

The `reqwest`-based providers (Anthropic, OpenAI, DeepSeek, GLM, Kimi, Ollama) call `.send()` and
then parse the body as JSON straight away. They never look at the status code. Errors are found
only if the body is JSON with an `error` field. If a provider, proxy or gateway returns an error
page that is not JSON (for example an HTML 502), you get a JSON decoding error instead of the real
reason. A response that is JSON but lacks the expected fields becomes an empty answer. Google goes
through the `gemini-rust` crate and is not covered by this note.

### Malformed tool-call arguments become an empty object

OpenAI, DeepSeek, GLM and Kimi send tool arguments as a JSON string. If that string does not
parse, the code uses `serde_json::from_str(...).unwrap_or(json!({}))`, so the tool receives an empty
object and answers with something like `Error: missing 'path' argument`. The original malformed
text is not shown to you or sent back to the model, which makes such failures hard to diagnose.
Anthropic, Gemini and Ollama return arguments as JSON objects and are not affected.

### Fixed model lists and settings

Models, temperature, `top_p`, `top_k`, `max_tokens` and endpoints (including the GLM Coding Plan URL)
are constants. Changing them means editing the code and rebuilding. See
[Configuration](configuration.md).

## General

- **No streaming.** The answer appears only when the whole turn is done.
- **No saved history.** The conversation lives in memory and is gone after `/exit`.
- **Linux and macOS only.** `run_command` uses `sh -c`.
- **Saving a key rewrites `.env`.** Lines other than the six known variables are dropped. See
  [Configuration](configuration.md#the-hanamienv-file).
- **Leftover name.** The crate, binary, banner and system prompt still say "Kuzey"
  (`kuzey_agent`, `Kuzey Agent 0.1.0`, "You are Kuzey"). This is the current binary name, not a
  different program.
