# fossilize_status

> Check which Steam game is currently compiling Vulkan shaders on Linux.

When Steam runs [Fossilize](https://github.com/ValveSoftware/Fossilize) (`fossilize_replay`) to
pre-compile Vulkan shaders for a game, `fossilize_status` detects that process and tells you
which game it is — by name, not just a numeric App ID.

---

## Usage

```sh
fossilize_status           # check once and exit
fossilize_status --watch   # poll every 10 seconds
fossilize_status --app-id 220     # look up an installed game by App ID
```

### Flags

| Flag | Short | Description |
|------|-------|-------------|
| `--watch` | `-w` | Keep running, re-checking every 10 seconds |
| `--app-id <ID>` | `-a` | Look up a specific Steam App ID (skips process detection) |

---

## Installation

### From source

```sh
git clone https://github.com/<you>/what_fossilizes
cd what_fossilizes
cargo build --release
# binary is at ./target/release/fossilize_status
```

Copy the binary somewhere on your `$PATH`:

```sh
cp target/release/fossilize_status ~/.local/bin/
```

### Requirements

- Linux (uses `ps -ef` and relies on Steam's `steamapps/shadercache/` path layout)
- Rust toolchain (1.85+ / edition 2024) — install via [rustup](https://rustup.rs)

---

## How does it work? (Rust)

1. **Detect the shader compile process** — `ps -ef` is scanned for any `fossilize_replay`
   invocation whose command line contains `steamapps/shadercache/`. The path segment
   immediately after `shadercache/` is the numeric Steam App ID.

2. **Resolve the App ID to a game name** — The tool reads `appmanifest_<id>.acf` from your
   Steam libraries (the default install locations, including Flatpak, plus those listed in
   `libraryfolders.vdf`). No network access or API key is needed, but only installed games
   can be resolved.

3. **Print the result** — One line on stdout, such as `Resident Evil 6: 2%`. The percentage
   comes from Steam's `logs/shader_log.txt` and is left out until Steam has logged it. Warnings
   and errors go to stderr. In watch mode the check repeats every 10 seconds.

---

## How does it work? (old Python script)

> The Python script (`fossilize_status.py`) is kept for reference but is no longer maintained.

The script used `ps` to find the current `fossilize_replay` process, then fetched all App IDs
from the [Steam API](https://partner.steamgames.com/doc/webapi/ISteamApps#GetAppList) and cached
them locally in `XDG_CACHE_HOME/fossilize_status/` or `~/.cache/fossilize_status/` as a JSON
file (~14 MB). It searched that JSON for the matching App ID and printed the game name.

To run the legacy script:

```sh
python fossilize_status.py
```

---

## Project structure

```
what_fossilizes/
├── src/
│   ├── main.rs        # CLI entry point, arg parsing, watch loop
│   └── steam.rs       # Game name lookup in local app manifests
├── fossilize_status.py  # Legacy Python script (reference only)
├── Cargo.toml
└── README.md
```

---

## Dependencies

| Crate | Purpose |
|-------|---------|
| `clap` | CLI argument parsing |
| `anyhow` | Ergonomic error propagation |
| `tracing` / `tracing-subscriber` | Structured logging |