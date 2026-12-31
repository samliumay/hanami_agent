# <img src="./hanami-blossom.png" width="72" alt="Hanami Products blossom logo" /> Hanami Agent

[![CI](https://github.com/samliumay/hanami_agent/actions/workflows/ci.yml/badge.svg)](https://github.com/samliumay/hanami_agent/actions/workflows/ci.yml)

A terminal AI agent written from scratch in Rust. It reads and edits files, runs shell commands with approval prompts, expands `@file` mentions, and delegates subtasks to subagents across Anthropic, OpenAI, Google Gemini, DeepSeek, GLM (Z.ai), Moonshot Kimi, and local Ollama.

**Status:** learning project, early `0.1.0`, Linux and macOS only, not security-hardened (no streaming, no saved chat history, and the crate/binary is still named `kuzey_agent`). Read [Known limitations](docs/limitations.md) before running it in a real workspace.

## Quick start

Requires Rust 1.88+ ([rustup](https://rustup.rs)) and either a provider API key or local [Ollama](https://ollama.com).

```bash
git clone https://github.com/samliumay/hanami_agent.git
cd hanami_agent/hanami_agent
cargo run --release
```

On first run, Hanami creates `.hanami/.env` in your current directory. Choose `Env` to save API keys there or `Manual` to enter a key for the current session only, pick a provider and model, then chat. Use `/agents` to manage custom subagents in `.hanami/agents/` and `/exit` to quit.

## Docs

- [Getting started](docs/getting-started.md): install, first run, `@file` mentions
- [Configuration](docs/configuration.md): providers, models, `.hanami/.env`
- [Tools](docs/tools.md) and [Subagents](docs/subagents.md): tool list, approval prompts, custom agents
- [Architecture](docs/architecture.md) and [Development](docs/development.md): agent loop, tests, CI
- [Security](docs/security.md), [Known limitations](docs/limitations.md), [Troubleshooting](docs/troubleshooting.md)

Full index: [docs/README.md](docs/README.md) · Changelog: [CHANGELOG.md](CHANGELOG.md)

## License

[MIT](LICENSE)
