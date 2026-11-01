# Getting started

This page takes you from a fresh clone to your first chat.

## Requirements

- **Rust 1.88 or newer.** Install it with [rustup](https://rustup.rs). The crate uses edition 2024
  and `if let ... && ...` chains, which need 1.88. See [Development](development.md#minimum-rust-version).
- **Linux or macOS.** `run_command` starts commands with `sh -c`, so Windows does not work yet.
- **An API key** for one of the hosted providers, or a local [Ollama](https://ollama.com) on
  `localhost:11434`. See [Configuration](configuration.md#providers).

## Build and run

```bash
git clone https://github.com/samliumay/hanami_agent.git
cd hanami_agent/hanami_agent
cargo run --release
```

The binary is called `kuzey_agent` (the project's old name). After a build you can also start it
directly:

```bash
./target/release/kuzey_agent
```

> [!TIP]
> Hanami works on the folder you start it from: `.hanami/.env` is created there, `read_file`
> reads freely only inside it, and relative paths in tool calls are resolved from it. To work on
> another project, `cd` into that project and run the binary by its full path.

## The first run

The banner says `Kuzey Agent 0.1.0`. Then Hanami does the following:

1. **First-run check.** If `.hanami/.env` does not exist in the current folder, it creates the
   `.hanami/` folder and a template `.hanami/.env` with an empty line for each provider key, and
   prints `First run detected: created '.hanami/.env'.` If the file exists, nothing happens.
2. **Choose how to configure.** A menu offers `Env` and `Manual`.

### `Env`: keys from a file

1. `Use the env file at .hanami/.env?` Choose `yes`, or `no (enter custom path)` and type the path
   of another `.env` file. A missing custom file is created from the same template.
2. `Which provider do you want to move with?` Every provider is listed with `(configured)` or
   `(not configured)`. A provider counts as configured when its key has a non-empty value in the
   file. Ollama needs no key, so it is always `(configured)`.
3. If you pick a provider that is `(not configured)`, Hanami asks for its key (the input is masked)
   and writes it into the file, so the next run shows it as `(configured)`. An empty key ends the
   program.
4. `Which model do you want to use?` Pick one from the provider's list.

The file format is described in [Configuration](configuration.md#the-hanamienv-file).

### `Manual`: keys for this session only

1. `Which provider are you going with?`
2. `Please enter your API key:` (masked; skipped for Ollama). The key is kept in memory only and is
   never written to disk.
3. `Which model do you want to use?`

Pressing `Esc` or `Ctrl+C` in any of these menus prints `Exiting...` and ends the program.

## Chatting

After configuration you get a `You:` prompt.

- Type a message and press Enter. The model may answer directly, or call tools first.
- Every tool call is printed as a line such as `[main -> tool] read_file {"path":"Cargo.toml"}`.
  Calls made inside a subagent show the subagent's name instead, for example `[explorer -> tool]`.
- Some tools ask before they run: `Allow ?` followed by the tool name and its arguments, with
  `yes` / `no`. See [Tools](tools.md#approval-at-a-glance).
- `@path/to/file` in your message attaches that file's contents. Path suggestions appear as you
  type after `@` (up to 15; dotfiles appear once you type a `.`), and Tab completes the
  highlighted one.
- The conversation is kept in memory for the session. It is not saved to disk.
- `/exit`, `Esc` or `Ctrl+C` at the `You:` prompt ends the session.

If a turn fails (for example a network error or `Ran out of tool rounds`), the error is printed
and the whole turn is removed from the history, so you can simply try again.

## Next steps

- [Configuration](configuration.md): providers, models and model settings.
- [Tools](tools.md): what the model can do on your machine.
- [Security](security.md) and [Known limitations](limitations.md): read these before you trust it
  with a real project.
