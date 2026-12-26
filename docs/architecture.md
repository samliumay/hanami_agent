# Architecture

Hanami is one binary. `main.rs` runs the chat loop, `configuration` picks the provider, model and
key, `agents.rs` runs the tool loop, `providers` talks to the model APIs, `tools` does the work on
your machine, and `helpers` handles `@file` mentions and safe terminal output. The module map is in the
[docs index](README.md#module-map).

## Start-up

1. Print the banner `Kuzey Agent 0.1.0`.
2. `env_config::ensure_initialized()` creates `.hanami/.env` if it is missing.
3. The user picks `Env` or `Manual`; `configuration::configure()` returns
   `(ProviderKind, Option<api_key>, model)`. See [Configuration](configuration.md).
4. `ProviderConfig::new()` adds the fixed model settings and the system prompt.
5. `tools::specs()` builds the list of all six tool schemas.
6. An empty `Vec<ChatMessage>` history is created and the `You:` loop starts.

## One turn

```mermaid
sequenceDiagram
    actor U as User
    participant M as main.rs
    participant A as agents::run
    participant P as providers::send
    participant T as tools::execute
    U->>M: message (with @file mentions)
    M->>M: expand_mentions, push ChatMessage::User
    M->>A: run(config, history, all tools, "main", 10)
    loop up to max_rounds
        A->>P: history + tool schemas
        P-->>A: Reply::Text or Reply::ToolCalls
        alt Reply::Text
            A-->>M: final text
        else Reply::ToolCalls
            loop each call
                A->>T: execute(call)
                opt needs approval
                    T->>U: Allow? yes / no
                    U-->>T: answer
                end
                T-->>A: output string (or "declined")
            end
            A->>A: push ToolCalls + ToolResults to history
        end
    end
    M->>U: for_terminal(text)
```

In words:

1. `main.rs` remembers where the turn starts, expands `@file` mentions with
   `helpers::expand_mentions()`, and pushes `ChatMessage::User`.
2. `agents::run()` calls `providers::send()` with the whole history and the tool schemas.
3. On `Reply::Text`, it pushes `ChatMessage::Assistant` and returns the text.
4. On `Reply::ToolCalls`, it prints `[main -> tool] <name> <args>` for each call and runs it with
   `tools::execute()`. That function asks for approval when the tool needs it, then dispatches to
   the tool. Every tool returns a `String`; errors are returned as text, so the model sees them.
5. The calls (with any reasoning text) and the results are appended to the history, and the loop
   sends the next request.
6. After `max_rounds` rounds without a text reply, `run()` returns `Ran out of tool rounds`.
7. `main.rs` prints the reply through `helpers::for_terminal()`. On any error it prints it and
   truncates the history back to the start of the turn, so the history never ends with tool calls
   that have no results.

## Messages and replies

Defined in [`providers.rs`](../hanami_agent/src/providers.rs).

| Type | Variants |
| --- | --- |
| `ChatMessage` | `User(text)`, `Assistant(text)`, `ToolCalls { calls, reasoning }`, `ToolResult { id, name, output }` |
| `Reply` | `Text(text)`, `ToolCalls { calls, reasoning }` |
| `ToolCall` | `id` (OpenAI, Anthropic, DeepSeek, GLM, Kimi), `name`, `args` (JSON), `signature` (Gemini's thought signature, sent back unchanged) |

The history is provider-neutral. Each provider file translates it into its own request format on
every call and parses the response back into a `Reply`. The whole history is sent each time;
nothing is stored on the provider side (OpenAI is called with `store: false`).

## Providers

`providers::send()` matches on `ProviderKind` and calls the provider's `send()`. Each one:

- builds the messages from the history (Anthropic groups tool results into one `user` message;
  Gemini groups function responses into one `user` message; OpenAI sends one `function_call` item
  per call);
- sends the system prompt in the provider's place for it (`system`, `instructions`, a `system`
  message, or Gemini's system instruction);
- converts `ToolSpec`s into the provider's tool format;
- returns an error when the response JSON has an `error` field (Google: when the SDK returns an
  error);
- returns `Reply::ToolCalls` if the response contains tool calls, otherwise `Reply::Text`.

Google is the only provider that uses an SDK crate (`gemini-rust`). The others use `reqwest` with
hand-built JSON. Details per provider are in [Configuration](configuration.md#providers).

## Tools

[`tools.rs`](../hanami_agent/src/tools.rs) holds:

- `ToolSpec { name, description, parameters }`, where `parameters` is a JSON Schema;
- `specs()`, which returns all six specs;
- `needs_aproval()`, the approval rule;
- `execute()`, which asks if needed and then dispatches by name.

Each tool lives in its own file under `tools/` with a `spec()` and an async `run(args)`. See
[Tools](tools.md).

## Subagents

`create_subagent` calls `spawn_agent::run()`, which runs `agents::run()` again with a fresh history,
the subagent's system prompt and a filtered tool list. Because that makes the async functions
recursive, the inner call is wrapped in `Box::pin`. See [Subagents](subagents.md).

```text
main.rs
  └─ agents::run("main", full history, all tools, 10 rounds)
       └─ tools::execute("create_subagent")
            └─ spawn_agent::run
                 └─ Box::pin(agents::run("explorer" | "coder", fresh history, filtered tools))
```

## Helpers

[`helpers.rs`](../hanami_agent/src/helpers.rs):

| Item | What it does |
| --- | --- |
| `MentionCompleter` | `inquire` autocompleter: when the current word starts with `@`, suggests up to 15 paths from that folder, sorted, dotfiles hidden unless you type `.` |
| `expand_mentions()` | For each word `@path` that is an existing file, appends `<file path="...">contents</file>` to the message |
| `for_terminal()` | Replaces control characters (except newline and tab) and bidi override characters with `U+FFFD`; turns `\r\n` into `\n`. See [Security](security.md#terminal-escaping) |
