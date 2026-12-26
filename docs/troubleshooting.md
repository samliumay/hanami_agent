# Troubleshooting

## Build

### `` `let` expressions in this position are unstable `` or `feature edition2024 is required`

Your Rust is too old. The crate needs 1.88 or newer:

```bash
rustup update stable
rustc --version
```

### `the lock file needs to be updated but --locked was passed`

You changed `Cargo.toml` without updating `Cargo.lock`. Run `cargo build` once without `--locked`
and commit the new `Cargo.lock`.

## Start-up

### `Error initializing .hanami directory: ...`

Hanami could not create `.hanami/` or `.hanami/.env` in the current folder. Check that you can
write to the folder, or start Hanami from one where you can.

### It asks for my API key again

- You are in a different folder. `.hanami/.env` is relative to where you start Hanami, so each
  folder has its own.
- The key line is empty, commented out, or written as `export KEY=...`, which the parser does not
  understand. See [Configuration](configuration.md#the-hanamienv-file).

### `Warning: could not save key to '...'`

The key works for this session but was not written to the file. Check the file's permissions.

### My comments in `.hanami/.env` disappeared

Saving a new key rewrites the whole file with only the six known variables. This is current
behaviour; see [Known limitations](limitations.md#general).

## Providers

### `<Provider> needs an API key!`

You chose `Manual` and left the key empty. Restart and type the key, or use `Env`.

### `Anthropic error: ...`, `OpenAI error: ...`, `Deepseek error ...`, `GLM error: ...`, `Kimi error: ...`

The provider returned an error message, shown as is. Common causes are a wrong key, no credit or
quota left, or a model name your account cannot use.

### `error decoding response body` or a similar JSON error

The provider answered with something that is not JSON, often an HTML error page from a gateway or
an outage. Hanami does not check the HTTP status, so the real reason is hidden. Try again later,
or test the key with `curl`. See [Known limitations](limitations.md#the-http-status-of-provider-responses-is-not-checked).

### `Ollama error: model '...' not found`

Pull the model first, with exactly the name shown in the menu:

```bash
ollama pull qwen3.8:latest
```

### Connection refused with Ollama

Ollama is not running, or not on `localhost:11434`. Start it with `ollama serve`. The address is
fixed in [`providers/ollama.rs`](../hanami_agent/src/providers/ollama.rs).

### GLM rejects a Coding Plan key

Coding Plan keys need the `api/coding/paas/v4` endpoint. Change the URL in
[`providers/glm.rs`](../hanami_agent/src/providers/glm.rs) and rebuild. See
[Configuration](configuration.md#providers).

### `Gemini request timed out after 120 seconds.` or another timeout

Every provider request times out after 120 seconds. Long answers on slow models can hit this; try
again or pick a faster model.

### `Deepseek returned no choices`, `GLM returned no choices`, `Kimi returned no choices`

The response had no `choices`. The full response is included in the message; it usually explains
the cause.

## During a chat

### `Error Ran out of tool rounds`

The model called tools 10 times in a row without giving an answer. The turn was dropped from the
history. Ask again with a more specific request, or split the task.

### A tool says `Error: missing 'path' argument` although the model clearly sent a path

With OpenAI, DeepSeek, GLM or Kimi, the model's tool arguments may have been invalid JSON, which
Hanami replaces with `{}`. See [Known limitations](limitations.md#malformed-tool-call-arguments-become-an-empty-object).
Asking the model to try again usually works.

### `read_file` asks for approval inside my project

`read_file` is free only inside the folder Hanami was **started** in. If you started it in a parent
or another folder, files in your project count as outside. Files whose name starts with `.env`
always ask. See [Tools](tools.md#when-does-it-ask-is_free_to_read).

### `Error: '<path>' is ... bytes; the limit is 1000000`

`read_file` refuses files over 1 MB. Let the model use `run_command` with `head`, `tail` or `grep`.

### `Error: command timed out after 30 seconds.`

`run_command` kills commands after 30 seconds. Long builds or servers do not fit; run them yourself
in another terminal.

### `run_command` fails on Windows

It uses `sh -c`. Windows is not supported yet; WSL may work.

### Strange `�` characters in the output

That is `for_terminal()` replacing control or bidi characters so they cannot mess with your
terminal. See [Security](security.md#terminal-escaping).
