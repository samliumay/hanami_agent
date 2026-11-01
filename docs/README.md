# Hanami Agent documentation

Hanami Agent is a terminal AI agent written in Rust. The crate lives in
[`hanami_agent/`](../hanami_agent) (package name `kuzey_agent`, from the project's old name).

## Docs

| Doc | What it answers |
| --- | --- |
| [Getting started](getting-started.md) | How do I install, build and run it, and what happens on the first run? |
| [Configuration](configuration.md) | Which providers and models exist, where API keys go, what `temp` / `top_p` / `top_k` are set to |
| [Architecture](architecture.md) | How is the crate laid out, and what happens during one turn? |
| [Tools](tools.md) | What can the model do on my machine, with which arguments, and when am I asked first? |
| [Subagents](subagents.md) | What are `explorer` and `coder`, and how does `create_subagent` work? |
| [Security](security.md) | What protects me: approval prompts, terminal escaping, key storage |
| [Known limitations](limitations.md) | What is not enforced or not checked in the current code? |
| [Development](development.md) | How do I build, test, lint and format, and what does CI run? |
| [Troubleshooting](troubleshooting.md) | An error came up. What does it mean? |

Release notes: [CHANGELOG.md](../CHANGELOG.md).

## Module map

```text
hanami_agent/src/
├── main.rs                  # Entry point: first-run check, configuration, chat loop
├── agents.rs                # AgentDef presets (explorer, coder) + the shared agents::run loop
├── configuration.rs         # ConfigurationStyle (Env / Manual) + configure()
├── configuration/
│   ├── env_config.rs        # .hanami/.env: first-run template, provider menu, saving keys
│   └── manual_config.rs     # Prompts for provider, API key (masked) and model
├── providers.rs             # ProviderKind, ProviderConfig, ChatMessage, Reply + send()
├── providers/
│   ├── anthropic.rs         # Anthropic Messages API
│   ├── deepseek.rs          # DeepSeek Chat Completions (with reasoning_content)
│   ├── glm.rs               # Z.ai GLM Chat Completions (with reasoning_content)
│   ├── google.rs            # Google Gemini, through the gemini-rust crate
│   ├── kimi.rs              # Moonshot Kimi Chat Completions (with reasoning_content)
│   ├── ollama.rs            # Local Ollama /api/chat
│   └── openai.rs            # OpenAI Responses API
├── tools.rs                 # ToolSpec, ToolCall, specs(), approval check, execute()
├── tools/
│   ├── edit_file.rs         # Exact search-and-replace in an existing file
│   ├── read_file.rs         # Reads a text file; is_free_to_read() decides about asking
│   ├── run_command.rs       # sh -c with a 30 s timeout and capped output
│   ├── spawn_agent.rs       # The create_subagent tool
│   ├── time.rs              # get_current_time
│   └── write_file.rs        # Creates or overwrites a file
└── helpers.rs               # @file mentions, path autocomplete, for_terminal()
```

> [!NOTE]
> The working tree may contain unfinished modules (for example `src/helpers/`) that are not part
> of the committed code. These docs describe the committed code on `main`.
