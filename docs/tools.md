# Tools

The model can call six tools. Their schemas are built by `tools::specs()` in
[`tools.rs`](../hanami_agent/src/tools.rs), and `tools::execute()` runs them. Every tool returns a
plain string to the model; failures come back as text starting with `Error` so the model can react.

Hanami has no web search tool on purpose. The model can use `curl` through `run_command` when it
needs the web.

## Approval at a glance

`needs_aproval()` in `tools.rs` decides whether you are asked first:

| Tool | Asks first? | Why |
| --- | --- | --- |
| `get_current_time` | Never | Reads the clock only |
| `read_file` | Only when `is_free_to_read(path)` is false | Reading inside your folder is harmless; reading elsewhere could send secrets to the provider |
| `write_file` | Always | Creates or overwrites files |
| `edit_file` | Always | Changes files |
| `run_command` | Always | Can do anything your user can do |
| `create_subagent` | Never | Falls through to the default (`_ => false`); the subagent's own risky tool calls still ask. See [Known limitations](limitations.md#create_subagent-runs-without-approval) |

The prompt looks like this:

```text
? Allow ?
run_command
{"command":"ls -la","path":"."}
> yes
  no
```

The question passes through [`for_terminal()`](security.md#terminal-escaping). Answering `no` returns
`Tool Call declined for this tool call.` to the model. `Esc` or `Ctrl+C` returns
`Tool Call declined: the approval prompt was cancelled.` In both cases the turn goes on, and the
model decides what to do next.

## `get_current_time`

Returns the current local date and time as RFC 3339 with the UTC offset, for example
`2026-11-01T14:03:12.123456789+03:00`.

| Argument | Type | Required |
| --- | --- | --- |
| none | | |

Source: [`tools/time.rs`](../hanami_agent/src/tools/time.rs).

## `read_file`

Reads a text file and returns its contents.

| Argument | Type | Required | Meaning |
| --- | --- | --- | --- |
| `path` | string | yes | Path of the file, relative to the folder Hanami was started in, or absolute |

Rules, in order:

1. The path must be a **regular file**. Folders and devices such as `/dev/zero` are refused with
   `Error: '<path>' is not a regular file.`
2. Files larger than **1 000 000 bytes** are refused; the error suggests `run_command` with `head`,
   `tail` or `grep` instead.
3. The contents must be valid UTF-8, otherwise reading fails with an error.

### When does it ask? `is_free_to_read`

`is_free_to_read(path)` in [`tools/read_file.rs`](../hanami_agent/src/tools/read_file.rs) returns
true, and the read runs without a prompt, only when **all** of these hold:

- `canonicalize(path)` succeeds. This resolves `..` and symlinks into the real path, so
  `../../.ssh/id_rsa` or a symlink pointing outside does not count as inside. A path that does not
  exist cannot be resolved, so it asks.
- The current folder can be found and resolved too.
- The resolved path starts with the resolved current folder (the folder Hanami was started in).
- The file name does not start with `.env` (so `.env`, `.env.local` and `.hanami/.env` ask).

Anything else asks first. Note that other secret-looking files *inside* the folder (for example a
private key someone left there) are read without asking.

## `write_file`

Creates a file, or overwrites it completely if it exists. Always asks first.

| Argument | Type | Required | Meaning |
| --- | --- | --- | --- |
| `path` | string | yes | File to create or overwrite |
| `content` | string | yes | The full new contents |

Missing parent folders are created. On success it returns `Wrote <n> bytes to '<path>'`. There is
no restriction to the current folder; the approval prompt is the only check.

Source: [`tools/write_file.rs`](../hanami_agent/src/tools/write_file.rs).

## `edit_file`

Replaces an exact piece of text in an existing file. Always asks first.

| Argument | Type | Required | Meaning |
| --- | --- | --- | --- |
| `path` | string | yes | File to edit |
| `old_content` | string | yes | The exact text to find, including spaces and indentation |
| `new_content` | string | yes | The replacement text |
| `replace_all` | boolean | no | Replace every match instead of one. Default `false` |

It refuses when:

- `old_content` is empty (use `write_file` instead);
- `old_content` and `new_content` are the same;
- the file cannot be read;
- `old_content` is not found;
- `old_content` appears more than once and `replace_all` is not `true`.

On success it returns `Edited '<path>' (<n> replacement(s)).`

Source: [`tools/edit_file.rs`](../hanami_agent/src/tools/edit_file.rs).

## `run_command`

Runs a shell command. Always asks first.

| Argument | Type | Required | Meaning |
| --- | --- | --- | --- |
| `path` | string | yes | Folder to run the command in; must exist and be a directory |
| `command` | string | yes | Passed to `sh -c` |

- Times out after **30 seconds**; the process is killed and the model gets
  `Error: command timed out after 30 seconds.`
- stdout and stderr are each cut to **20 000 characters**, with a note saying how many were dropped.
- The result looks like `exit code: 0\nstdout:...\nstderr:...`; the exit code is `killed` when the
  process ended by a signal.
- The command runs with your user's permissions and environment. There is no sandbox.
- Needs `sh`, so it does not work on Windows yet.

Source: [`tools/run_command.rs`](../hanami_agent/src/tools/run_command.rs).

## `create_subagent`

Hands a subtask to a built-in subagent with its own fresh history and returns the subagent's final
answer as the tool output. Never asks first.

| Argument | Type | Required | Meaning |
| --- | --- | --- | --- |
| `agent` | string, one of `explorer`, `coder` | yes | Which subagent to run. The enum and its descriptions are built from `AGENTS` |
| `user_prompt` | string | yes | The task and context for the subagent; it sees nothing else from the conversation |

Errors come back as `Error: unknown subagent '<name>'.` or `Subagent '<name>' failed: <error>`.
See [Subagents](subagents.md).

Source: [`tools/spawn_agent.rs`](../hanami_agent/src/tools/spawn_agent.rs).

## Adding a tool

1. Create `src/tools/<name>.rs` with `pub(super) fn spec() -> ToolSpec` and
   `pub(super) async fn run(args: &Value) -> String`.
2. Add `mod <name>;` and the spec to `specs()` in `tools.rs`.
3. Add a match arm in `execute()`.
4. If it changes anything, add its name to `needs_aproval()`.
5. If a subagent should have it, add the name to that subagent's `tools` in `agents.rs`.
