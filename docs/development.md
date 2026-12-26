# Development

All commands run in the crate folder:

```bash
cd hanami_agent/hanami_agent
```

## Commands

| Task | Command |
| --- | --- |
| Build (debug) | `cargo build` |
| Build (release) | `cargo build --release` |
| Run | `cargo run` (or `cargo run --release`) |
| Test | `cargo test` |
| Lint | `cargo clippy` |
| Check formatting | `cargo fmt --check` |
| Format | `cargo fmt` |

The binary is `target/debug/kuzey_agent` or `target/release/kuzey_agent`.

> [!TIP]
> Run Hanami from a scratch folder while you test tools, so the model's file writes land somewhere
> harmless. The repo's `.gitignore` already ignores `write_file_trial/` and any `*_trial/` folder.

## Tests

`cargo test` runs the unit tests next to the code:

| Module | What is tested |
| --- | --- |
| `helpers` | `for_terminal` keeps normal text, replaces escape codes and bidi characters, turns `\r\n` into `\n`; `split_mention` ignores e-mail addresses |
| `tools::read_file` | `is_free_to_read` allows files in the crate folder and asks for outside paths, missing files and `.env*` files; `run` refuses `/dev/zero` and folders |
| `tools::run_command` | `cut` keeps short output and shortens long output |

The `read_file` tests depend on the current folder: `cargo test` runs in the crate folder, where
`Cargo.toml` is. One test briefly creates `.env.read_file_test` there.

There are no tests for the providers or the agent loop yet; they need a live API.

## CI

[`.github/workflows/ci.yml`](../.github/workflows/ci.yml) runs on every push to `main` and on every
pull request, on `ubuntu-latest` with the latest stable Rust, inside `hanami_agent/`:

| Step | Command | Blocks the build? |
| --- | --- | --- |
| Build | `cargo build --locked` | yes |
| Test | `cargo test --locked` | yes |
| Clippy | `cargo clippy --locked` | only on errors; clippy warnings do not fail the step |
| Formatting | `cargo fmt --check` | **no** (`continue-on-error: true`) |

> [!NOTE]
> The formatting step is non-blocking on purpose: the code is not fully `rustfmt`-clean yet, so
> `cargo fmt --check` currently reports differences. Clippy currently reports a few warnings as
> well. Neither fails CI.

`--locked` means `Cargo.lock` must be up to date. If you change dependencies, commit the updated
`Cargo.lock`.

## Minimum Rust version

The crate needs **Rust 1.88 or newer**:

- `edition = "2024"` needs 1.85;
- `if let ... && ...` chains (let chains), used in `providers/openai.rs` and
  `configuration/env_config.rs`, were stabilised in 1.88.

`Cargo.toml` does not declare a `rust-version`, so an older toolchain fails with a compile error
rather than a clear message. CI always uses the latest stable, so it does not check the minimum.

## Project layout

The crate lives in `hanami_agent/` inside the repo. Its package name is still `kuzey_agent`, from
the project's old name; renaming it would change the binary name. The module map is in the
[docs index](README.md#module-map), and the design is in [Architecture](architecture.md).

## Dependencies

| Crate | Used for |
| --- | --- |
| `tokio` | Async runtime, files, processes, timeouts |
| `reqwest` (with `json`) | HTTP calls to providers |
| `serde`, `serde_json` | JSON requests, responses and tool schemas |
| `gemini-rust` | Google Gemini client |
| `inquire` | Menus, masked key prompt, `You:` prompt with autocomplete |
| `chrono` | `get_current_time` |
| `ignore`, `fuzzy-matcher` | Declared in `Cargo.toml` but not used by the code yet |

## Releases

The version is in `hanami_agent/Cargo.toml`. Changes are recorded in
[CHANGELOG.md](../CHANGELOG.md). The existing release is tagged `0.1.0`.
