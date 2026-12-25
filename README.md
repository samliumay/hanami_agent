# <img src="./hanami-blossom.png" width="96" alt="Hanami Products blossom logo" /> Hanami Agent

[![CI](https://github.com/samliumay/hanami_agent/actions/workflows/ci.yml/badge.svg)](https://github.com/samliumay/hanami_agent/actions/workflows/ci.yml)
![version](https://img.shields.io/badge/version-0.1.0-blue)

A terminal AI agent written from scratch in Rust. You chat with a model, and it can use tools on
your machine (read and write files, run shell commands, hand subtasks to subagents) to get things
done. It works with Anthropic, OpenAI, Google Gemini, DeepSeek, GLM (Z.ai), Moonshot Kimi and a
local Ollama.

> [!NOTE]
> **Done with curiosity and Rust.** This is a learning project. The code is full of notes and open
> questions, and it is not hardened. Read [Known limitations](docs/limitations.md) before you point
> it at anything you care about. PRs are very welcome.

> [!IMPORTANT]
> The project was renamed from "Kuzey Agent". The crate, the binary and the start-up banner are
> still called `kuzey_agent` / "Kuzey Agent 0.1.0".

## Quick start

Needs Rust 1.88 or newer ([rustup](https://rustup.rs)) on Linux or macOS.

```bash
git clone https://github.com/samliumay/hanami_agent.git
cd hanami_agent/hanami_agent
cargo run --release
```

On the first run Hanami creates `.hanami/.env` in the folder you started it from. Pick `Env` to
keep API keys in that file, or `Manual` to type a key for this session only. Then pick a provider
and a model and start chatting. Type `/exit` to quit.

Run it in a folder you don't mind changing: the agent can write files and run commands there, after
asking you.

## Documentation

| Doc | What it answers |
| --- | --- |
| [Getting started](docs/getting-started.md) | Install, build, first run, the `.hanami/.env` flow |
| [Configuration](docs/configuration.md) | Providers, models, API key variables, model settings |
| [Architecture](docs/architecture.md) | How one turn flows through the agent loop, providers and tools |
| [Tools](docs/tools.md) | Every tool, its arguments, and which ones ask for approval |
| [Subagents](docs/subagents.md) | The `explorer` and `coder` subagents |
| [Security](docs/security.md) | The approval model, terminal escaping, where keys are stored |
| [Known limitations](docs/limitations.md) | What is not enforced or checked yet |
| [Development](docs/development.md) | Build, test, clippy, fmt, CI, minimum Rust version |
| [Troubleshooting](docs/troubleshooting.md) | Common errors and what to do |

The full index is [docs/README.md](docs/README.md). Release notes are in [CHANGELOG.md](CHANGELOG.md).

## Roadmap

- [x] Chat loop, tool calling, approval prompts, `@file` mentions
- [x] Gemini, Claude, OpenAI, Ollama, DeepSeek, GLM and Kimi providers
- [x] `edit_file` tool
- [x] Configuration and API keys from a `.env` file (`.hanami/.env`)
- [x] Subagent system (`create_subagent` with `explorer` and `coder`)
- [x] Dynamic file-based subagent definitions in `.hanami/agents/` (`/agents` menu + tool-list enforcement)
- [ ] Windows support, streaming responses, better tests

## Branches

`main` is always the usable version; clone this one. New work happens on feature branches and is
merged into `main` through pull requests.
