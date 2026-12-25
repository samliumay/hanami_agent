# Changelog

Hanami Agent (formerly Kuzey Agent) follows [Semantic Versioning](https://semver.org). The version
lives in `hanami_agent/Cargo.toml`, and releases are tagged in git (the first one is `0.1.0`).

While the version is `0.x`, anything can still change between minor versions.

## [Unreleased]

Changes on `main` since 0.1.0. The version in `Cargo.toml` is still `0.1.0`.

### Added

- `edit_file` tool: exact search-and-replace in an existing file, with `replace_all`. Asks first.
- Moonshot Kimi provider.
- Configuration from a `.env` file (`Env`), next to the interactive `Manual` mode. On the first
  run `.hanami/.env` is created; a missing key is asked for once and saved.
- Subagents: the `create_subagent` tool with the built-in `explorer` (read-only) and `coder`
  subagents, dynamic custom definitions in `.hanami/agents/*.json`, an interactive `/agents`
  management command, and runtime enforcement of each subagent's allowed tool list.
- `read_file` asks before reading outside the start folder or any `.env*` file.
- `read_file` refuses non-regular files and files over 1 MB.
- `run_command` output is capped at 20 000 characters each for stdout and stderr.
- Model text, tool names and approval questions pass through `for_terminal()`, which replaces
  terminal escape codes and bidi characters.

### Changed

- The project was renamed from Kuzey Agent to Hanami Agent; the crate folder is now
  `hanami_agent/` (it was `kuzey_agent/` in 0.1.0). The package, binary and banner are still
  `kuzey_agent` / "Kuzey Agent 0.1.0".

## [0.1.0] - 2026-10-09

First version.

### Added

- Terminal chat with a provider and model chosen at start-up. API keys are typed in masked and
  never stored.
- Tool calling, up to 10 rounds per message.
- Providers: Google Gemini, Anthropic Claude, OpenAI (Responses API), Ollama, DeepSeek and
  GLM (Z.ai).
- Tools: `get_current_time`, `read_file`, `write_file`, `run_command`.
- Approval prompt before `write_file` and `run_command` run.
- `@path/to/file` mentions with path autocomplete.
- 120 s request timeout and readable provider error messages.
- CI: build, test, clippy and fmt.

[Unreleased]: https://github.com/samliumay/hanami_agent/compare/0.1.0...main
[0.1.0]: https://github.com/samliumay/hanami_agent/releases/tag/0.1.0
