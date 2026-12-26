# Configuration

Hanami is configured interactively at start-up. There are no command-line flags, and the program
does not read process environment variables: API keys come either from a `.env` file that Hanami
parses itself, or from a masked prompt. Everything else is set in code.

Source: [`configuration.rs`](../hanami_agent/src/configuration.rs),
[`configuration/env_config.rs`](../hanami_agent/src/configuration/env_config.rs),
[`configuration/manual_config.rs`](../hanami_agent/src/configuration/manual_config.rs),
[`providers.rs`](../hanami_agent/src/providers.rs).

## Two ways to configure

| Style | Where the key comes from | Saved to disk? |
| --- | --- | --- |
| `Env` | The `.env` file (`.hanami/.env` by default, or a path you type). A missing key is asked for once and then saved. | Yes, in that file |
| `Manual` | A masked prompt | No |

Both return the same triple `(provider, api_key, model)`. If a prompt is cancelled, or the `Env`
flow cannot create or read its file, the program prints `Exiting...` and stops. The step-by-step
flow is in [Getting started](getting-started.md#the-first-run).

## The `.hanami/.env` file

`.hanami/.env` is relative to the folder you start Hanami from. On the first run it is created
with this template:

```env
# Hanami Agent API Keys
ANTHROPIC_API_KEY=
GOOGLE_API_KEY=
OPENAI_API_KEY=
DEEPSEEK_API_KEY=
GLM_API_KEY=
KIMI_API_KEY=
```

| Variable | Provider | Default |
| --- | --- | --- |
| `ANTHROPIC_API_KEY` | Anthropic | empty |
| `GOOGLE_API_KEY` | Google Gemini | empty |
| `OPENAI_API_KEY` | OpenAI | empty |
| `DEEPSEEK_API_KEY` | DeepSeek | empty |
| `GLM_API_KEY` | GLM (Z.ai) | empty |
| `KIMI_API_KEY` | Moonshot Kimi | empty |

Ollama has no variable because it needs no key.

How the file is parsed:

- One `KEY=VALUE` per line. Blank lines and lines starting with `#` are skipped.
- The line is split at the **first** `=`, so values that contain `=` stay intact.
- Spaces around the key and value are trimmed, and surrounding `"` or `'` quotes are removed.
- A key with an empty value counts as not configured.
- `export KEY=...` is **not** understood (the key would be read as `export KEY`).

> [!WARNING]
> When Hanami saves a newly entered key, it **rewrites the whole file**: a header comment plus the
> six variables above, in that order. Any other lines or comments you added are lost.

> [!CAUTION]
> The file holds API keys in plain text and is created with default file permissions. See
> [Security](security.md#where-api-keys-are-stored). The repo's `.gitignore` ignores `.env` files,
> but if you run Hanami inside another project, make sure that project ignores `.hanami/` too.

## Providers

| Provider | Menu name | Key | Endpoint | API style |
| --- | --- | --- | --- | --- |
| Ollama | `ollama` | none | `http://localhost:11434/api/chat` | Ollama chat |
| Anthropic | `anthropic` | `ANTHROPIC_API_KEY` | `https://api.anthropic.com/v1/messages` | Messages API, `anthropic-version: 2023-06-01` |
| Google Gemini | `google` | `GOOGLE_API_KEY` | set by the [`gemini-rust`](https://crates.io/crates/gemini-rust) crate | Gemini `generateContent` |
| OpenAI | `openai` | `OPENAI_API_KEY` | `https://api.openai.com/v1/responses` | Responses API, `store: false` |
| DeepSeek | `deepseek` | `DEEPSEEK_API_KEY` | `https://api.deepseek.com/chat/completions` | Chat Completions |
| GLM (Z.ai) | `glm` | `GLM_API_KEY` | `https://api.z.ai/api/paas/v4/chat/completions` | Chat Completions |
| Moonshot Kimi | `kimi` | `KIMI_API_KEY` | `https://api.moonshot.ai/v1/chat/completions` | Chat Completions |

All seven support chat and tool calling. Every request times out after 120 seconds.

> [!NOTE]
> **GLM Coding Plan keys** need a different endpoint,
> `https://api.z.ai/api/coding/paas/v4/chat/completions`. There is no setting for it; change the URL
> in [`providers/glm.rs`](../hanami_agent/src/providers/glm.rs) and rebuild.

DeepSeek, GLM and Kimi run with thinking on. Their `reasoning_content` from a tool-calling turn is
stored with the tool calls and sent back on the next request, which these APIs require.

## Models

The model menu is a fixed list per provider, defined in each provider file's
`all_available_models()`. There is no way to type a model name; to use another model, add it to
the list and rebuild.

| Provider | Models in the menu | Defined in |
| --- | --- | --- |
| Ollama | `qwen3.8:latest`, `ornith:9b` | [`providers/ollama.rs`](../hanami_agent/src/providers/ollama.rs) |
| Anthropic | `claude-haiku-4-5-20251001` | [`providers/anthropic.rs`](../hanami_agent/src/providers/anthropic.rs) |
| Google | `models/gemini-4-carbon`, `models/gemini-4-neon`, `models/gemini-4-hydrogen`, `models/gemini-helium`, `models/gemini-3.8-flash`, `models/gemini-3.7-flash`, `models/gemini-3.6-flash`, `models/gemini-3.5-flash-lite`, `models/gemini-flash-latest`, `models/gemini-flash-lite-latest` | [`providers/google.rs`](../hanami_agent/src/providers/google.rs) |
| OpenAI | `gpt-6-luna` | [`providers/openai.rs`](../hanami_agent/src/providers/openai.rs) |
| DeepSeek | `deepseek-flash`, `deepseek-v4-pro` | [`providers/deepseek.rs`](../hanami_agent/src/providers/deepseek.rs) |
| GLM | `glm-5.3`, `glm-5.2` | [`providers/glm.rs`](../hanami_agent/src/providers/glm.rs) |
| Kimi | `kimi-k3` | [`providers/kimi.rs`](../hanami_agent/src/providers/kimi.rs) |

For Ollama, the model must already be pulled (`ollama pull <name>`), and the name must match
exactly.

## Model settings

`ProviderConfig::new()` in [`providers.rs`](../hanami_agent/src/providers.rs) sets these for every
session. They are not configurable at run time.

| Setting | Value | Meaning |
| --- | --- | --- |
| `temp` | `0.7` | Sampling temperature |
| `top_p` | `0.95` | Nucleus sampling: only the most likely tokens that add up to 95% are considered |
| `top_k` | `40` | Only the 40 most likely tokens are considered |
| `system_prompt` | "You are Kuzey, a helpfull terminal agent/assistant. ..." | Sent as the system prompt; subagents replace it with their own |

Not every provider receives every setting:

| Provider | `temp` | `top_p` | `top_k` | Other fixed values |
| --- | --- | --- | --- | --- |
| Ollama | sent | sent | sent | `stream: false` |
| Google | sent | sent | sent | function calling mode `Auto` when tools exist |
| DeepSeek | sent | sent | not sent | in thinking mode the API ignores `temperature` |
| GLM | sent | sent | not sent | |
| Kimi | sent | sent | not sent | |
| Anthropic | not sent | not sent | not sent | `max_tokens: 16000` |
| OpenAI | not sent | not sent | not sent | `store: false` |

## Other fixed limits

These are constants in code, listed here so you know where to look.

| Limit | Value | Where |
| --- | --- | --- |
| Tool rounds per message (main agent) | 10 | `main.rs` |
| Tool rounds for `explorer` / `coder` | 6 / 10 | `agents.rs` |
| Provider request timeout | 120 s | each provider file |
| `run_command` timeout | 30 s | `tools/run_command.rs` |
| `run_command` output cap | 20 000 characters each for stdout and stderr | `tools/run_command.rs` |
| `read_file` size limit | 1 000 000 bytes | `tools/read_file.rs` |
| `@file` path suggestions | 15 | `helpers.rs` |
