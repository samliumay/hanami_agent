# Subagents

The main agent can hand a focused task to a **subagent**. A subagent has its own empty history, its
own system prompt and a smaller tool list, and it uses the same provider, model and API key as the
main agent. Only its final answer comes back to the main conversation, which keeps the main
history short.

Source: [`agents.rs`](../hanami_agent/src/agents.rs),
[`tools/spawn_agent.rs`](../hanami_agent/src/tools/spawn_agent.rs),
[`helpers/subagent_type_management.rs`](../hanami_agent/src/helpers/subagent_type_management.rs), and
[`helpers/subagent_management.rs`](../hanami_agent/src/helpers/subagent_management.rs).

## Built-in subagents

They are defined in the `AGENTS` constant in `agents.rs`.

| Name | Purpose | Intended tools | Max rounds |
| --- | --- | --- | --- |
| `explorer` | Read-only: explore files and search the codebase | `read_file`, `get_current_time` | 6 |
| `coder` | Read, write and edit files, and run commands to finish a coding task | `read_file`, `write_file`, `edit_file`, `run_command`, `get_current_time` | 10 |

System prompts:

- `explorer`: "You are a codebase explorer subagent. Read files to answer the questions concisely.
  Do not modify files."
- `coder`: "You are a coding subagent. Complete the given task using your tools and return a
  concise summary of what you did."

Neither list contains `create_subagent`, so a subagent cannot recursively spawn more subagents.
Tool lists are enforced at runtime in `agents::run()` through `subagent_management::is_tool_allowed()`:
if a subagent tries to call a tool not in its allowed list, the call is rejected before
`tools::execute()` runs.

## How a subagent runs

1. The main model calls `create_subagent` with `agent` and `user_prompt`. No approval is asked.
2. `spawn_agent::run()` delegates to `subagent_management::run_subagent()`, which resolves the
   subagent via `subagent_type_management::find_type()` (checking built-in presets and
   `.hanami/agents/*.json`).
3. `subagent_management::prepare_subagent()` clones the parent's `ProviderConfig`, swaps in the
   subagent's `system_prompt`, filters `tools::specs()` down to the subagent's allowed tools
   (always excluding `create_subagent`), and starts a fresh history with `ChatMessage::User(user_prompt)`.
4. It runs `agents::run()` with the subagent's name as label and its `max_rounds`. Tool calls print
   as `[<name> -> tool] ...` and are checked against `allowed_tools` before running.
5. The subagent's final text becomes the output of the `create_subagent` call. If it fails (for
   example `Ran out of tool rounds`), the main model gets `Subagent '<name>' failed: <error>`
   instead, and the main turn continues.

The subagent's history is dropped when it finishes.

Tool calls made by a subagent go through the same `tools::execute()`, so the same approval rules
apply: a `coder` that wants to write a file or run a command asks you first, just like the main
agent. The approval prompt does not name the subagent; the `[coder -> tool]` line just above it
does.

## Why `Box::pin`

`agents::run` calls `tools::execute`, which calls `spawn_agent::run`, which calls `agents::run`
again. An `async fn` that (indirectly) calls itself would have a future of infinite size, so the
compiler refuses it. Wrapping the inner call in `Box::pin(...)` moves that future to the heap,
which gives it a known size.

## Adding a custom subagent

You can add custom subagents without editing Rust code in two ways:

1. **In chat with `/agents`:** Type `/agents` at the `You:` prompt to list subagents, create or
   update a custom subagent, or delete one. Changes are saved to `.hanami/agents/<name>.json` and
   picked up immediately in the current session.
2. **Directly as JSON in `.hanami/agents/`:** Create `.hanami/agents/reviewer.json`:

```json
{
  "name": "reviewer",
  "description": "Reads code and reports problems without changing anything.",
  "system_prompt": "You are a code review subagent. Be concise and specific.",
  "tools": ["read_file", "get_current_time"],
  "max_rounds": 6
}
```

Rules for custom files:

- `name` must be 1–64 ASCII letters, digits, `_`, or `-`, starting with a letter or digit.
- If a custom file uses the same `name` as a built-in preset (`explorer` or `coder`), it overrides
  that preset.
- `max_rounds` defaults to `6` and is capped at `20`.
- `create_subagent` and unknown tool names are stripped with a warning.

To add a new **built-in** preset in code, add an `AgentDef` to `AGENTS` in `agents.rs`.
