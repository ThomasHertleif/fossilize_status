# AGENTS.md

## Project Overview

`fossilize_status` is a Linux CLI tool written in Rust that detects whether Steam is currently
compiling Vulkan shaders via Valve's [Fossilize](https://github.com/ValveSoftware/Fossilize)
(`fossilize_replay`). It parses the running process list, extracts the Steam App ID from the
shader cache path, then resolves the numeric ID to a game name using the app manifests of the local Steam
installation. It needs no network access or API key.

A legacy Python implementation (`fossilize_status.py`) still lives in the repo for reference
but is no longer the primary tool.

## Repository Layout

```
what_fossilizes/
├── src/
│   ├── main.rs        # CLI entry point, arg parsing, watch loop
│   └── steam.rs       # Game name lookup in local app manifests
├── fossilize_status.py  # Legacy Python script (reference only)
├── Cargo.toml
└── README.md
```

## Build & Run

```bash
# debug build
cargo build

# release build (recommended for normal use)
cargo build --release

# run directly
cargo run -- [OPTIONS]

# run the release binary
./target/release/fossilize_status [OPTIONS]
```

### CLI Flags

| Flag | Short | Description |
|------|-------|-------------|
| `--watch` | `-w` | Poll every 10 s instead of running once |
| `--app-id <ID>` | `-a` | Look up a specific App ID directly (skips process detection) |

## Testing

Unit tests cover `ps` output parsing and the manifest lookup.

```bash
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

Write unit tests in the same file as the code under `#[cfg(test)]` modules.
Integration tests go in `tests/`.

## Code Style & Conventions

- **Edition**: Rust 2024 (`edition = "2024"` in `Cargo.toml`)
- **Formatting**: `rustfmt` with default settings — run `cargo fmt` before committing
- **Lints**: aim for zero `cargo clippy` warnings
- **Error handling**: use `anyhow::Result` and `.context("…")` for propagated errors;
  avoid `.unwrap()` in library/helper code; `.expect("reason")` is acceptable only when
  the invariant is truly guaranteed
- **Logging**: structured tracing via the `tracing` crate — use `info!`, `warn!`, `error!`
  macros; user-facing messages also use `info!` (written to stderr by the subscriber)
- **Instrumentation**: annotate significant functions with `#[instrument]`; use
  `#[instrument(skip(large_arg))]` to avoid logging large data structures
- **No `println!` for diagnostics** — all diagnostic output must go through `tracing`

## Key Data Flow

```
ps -ef
  └─ find "fossilize_replay" + "steamapps/shadercache/"
       └─ extract <app_id> from path segment
            └─ find_game_name() → <library>/steamapps/appmanifest_<app_id>.acf → print "name"
            └─ find_progress() → <steam root>/logs/shader_log.txt → print percentage
```

Libraries are the default Steam roots under `$HOME` (native and Flatpak) plus the `path`
entries of their `libraryfolders.vdf`. Only installed games can be resolved.

## Known Issues & Areas of Active Work

- User-facing output is emitted via `tracing` (stderr) — a dedicated print path for
  quiet/machine-readable output is planned
- Watch mode reprints the same game every 10 s even when nothing has changed

## Security Considerations

- The tool reads from `/proc` indirectly via `ps`; it does not require elevated privileges
- No secrets or API keys are stored anywhere
- The tool only reads local files and makes no network requests
