# Subagents

The main agent can hand a focused task to a **subagent**. A subagent has its own empty history, its
own system prompt and a smaller tool list, and it uses the same provider, model and API key as the
main agent. Only its final answer comes back to the main conversation, which keeps the main
history short.

Source: [`agents.rs`](../hanami_agent/src/agents.rs) and
[`tools/spawn_agent.rs`](../hanami_agent/src/tools/spawn_agent.rs).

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

Neither list contains `create_subagent`, so a subagent is not offered the tool to start more
subagents.

> [!WARNING]
> These lists only decide which tool schemas the subagent's model is **shown**. They are not
> checked when a call runs. See [Known limitations](limitations.md#subagent-tool-lists-are-not-enforced).

## How a subagent runs

1. The main model calls `create_subagent` with `agent` and `user_prompt`. No approval is asked.
2. `spawn_agent::run()` looks up the `AgentDef` with `agents::find_agent()`.
3. It clones the parent's `ProviderConfig` and replaces `system_prompt` with the subagent's.
   Temperature, `top_p`, `top_k`, model and key stay the same.
4. It filters `tools::specs()` down to the names in `AgentDef.tools`.
5. It starts a new history containing only `ChatMessage::User(user_prompt)`.
6. It runs `agents::run()` with the label `explorer` or `coder` and the subagent's `max_rounds`.
   Tool calls print as `[explorer -> tool] ...` or `[coder -> tool] ...`.
7. The subagent's final text becomes the output of the `create_subagent` call. If it fails (for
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

## Adding a subagent

Add an `AgentDef` to `AGENTS` in `agents.rs`:

```rust
AgentDef {
    name: "reviewer",
    description: "Reads code and reports problems without changing anything.",
    system_prompt: "You are a code review subagent. ...",
    tools: &["read_file"],
    max_rounds: 6,
},
```

The `create_subagent` schema picks up the new name and description automatically.

Loading subagent definitions from files in `.hanami/agents/` is **planned**, not built.
