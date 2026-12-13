# Contributing to MangoFetch

Thanks for taking the time to contribute.

## Prerequisites

- [Rust](https://rustup.rs/) `stable` toolchain (Edition 2021, with `rustfmt` and `clippy` components — configured via `rust-toolchain.toml`)
- [Git](https://git-scm.com/)

## Building and Running

```bash
git clone https://github.com/julesklord/mangofetch.git
cd mangofetch
cargo build -p mangofetch
```

Run the TUI or CLI directly during development:

```bash
cargo run --                          # launch interactive TUI
cargo run -- --help                   # show CLI subcommands and global flags
cargo run -- check                    # verify external tools (yt-dlp, ffmpeg)
cargo run -- info https://example.com/video
```

Build the release binary:

```bash
cargo build --release
```

The binary will be at `target/release/mangofetch` (or `target/release/mangofetch.exe` on Windows).

## Project Structure

```
mangofetch-core/             # Core headless download engine & extractors
└── src/
    ├── core/                # Queue, recovery, dependencies, paths, registry, yt-dlp
    ├── models/              # Media, queue, and settings models
    └── platforms/           # Native platform extractors, magnet/P2P, yt-dlp fallback
mangofetch-cli-common/       # Shared clap commands, reporter, themes, output formatters
mangofetch-tui/              # Interactive ratatui TUI + CLI binary (`mangofetch`)
mangofetch-plugin-sdk/       # Shared plugin ABI & traits
scripts/                     # Smoke test scripts (`daily_test.py`, `test_urls.json`, release script)
docs/                        # GitHub Pages (`index.html`) and Wiki (`docs/wiki/`)
```

## Before Opening a Pull Request

Run these checks locally from the workspace root:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
MANGOFETCH_OFFLINE=1 cargo test --workspace --bins --tests
```

All three must pass cleanly with zero warnings before submitting. When testing live downloads manually, use an isolated `MANGOFETCH_DATA_DIR` and `--output` folder so user history (`recovery.json`) is not polluted.

## What to Work On

- **Core engine & extractors**: Improve reliability, error classification, or platform support in `mangofetch-core/src/platforms/` implementing `PlatformDownloader`.
- **Shared CLI behavior**: Shared subcommands, formatters, or CLI themes go in `mangofetch-cli-common` (used by both `mangofetch` and `mangofetch-cli`).
- **TUI UX**: Interactive terminal views, themes, and keybindings live in `mangofetch-tui/src/tui/`.
- **Documentation**: Keep `README.md`, `ROADMAP.md`, and `docs/wiki/` aligned with code changes.

## Commit Style

Follow [Conventional Commits](https://www.conventionalcommits.org/): `feat:`, `fix:`, `refactor:`, `docs:`, `chore:`. Keep the subject under 72 characters.

## Security Issues

Do not file public issues for security problems. See [SECURITY.md](SECURITY.md).

## License

By contributing you agree that your changes are licensed under [GPL-3.0-or-later](LICENSE).
