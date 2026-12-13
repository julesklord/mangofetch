# 🗺️ MangoFetch Engineering Roadmap

> **Authoritative Context:** We prioritize modularity, memory safety, and minimal dependency bloat across the `mangoSuite`.

## Executive Summary

MangoFetch has evolved from a single-crate downloader (`v0.2.x` -> `v0.5.x`) into a modular workspace (`v0.8.1`) with a shared core (`mangofetch-core`), shared CLI runner (`mangofetch-cli-common`), interactive Ratatui TUI (`mangofetch`), standalone CLI (`mangofetch-cli`), desktop GUI (`mangofetch-gui` with `egui`/`eframe`), and runtime plugin SDK (`mangofetch-plugin-sdk`).

---

## 🟢 Completed Phases (v0.3.x – v0.8.1)

- **[x] v0.3.x – v0.5.x - Rebranding & Interactive TUI:** Transitioned to MangoFetch, built the `ratatui` TUI with tropical fruit themes, mouse support, Vim-style command mode, and animations toggle.
- **[x] v0.6.x - Native Extractors, Torrents & Binary Verification:** Added dedicated platform extractors, native HLS decryption, `librqbit` magnet/torrent downloads, and SHA-256 verification for external tools.
- **[x] v0.7.x - Modular mangoSuite Architecture:** Split into dedicated repositories (`mangofetch`, `mangofetch-cli`, and `mangofetch-gui` on `egui`/`eframe`) plus `mangofetch-plugin-sdk`.
- **[x] v0.8.0 - Toolchain & Dependency Modernization:** Upgraded `ratatui` (`0.30`), `rand` (`0.10`), and `indicatif` (`0.18`), switched toolchain to `stable`, and expanded core test coverage.
- **[x] v0.8.1 - Unified CLI Common Crate & Core Hardening:**
  - Extracted `mangofetch-cli-common` and consolidated `PlatformRegistry::with_default_platforms()` in `mangofetch-core`, eliminating >90% CLI duplication between `mangofetch` and `mangofetch-cli`.
  - Added atomic temporary staging + `--version`/SHA-256 verification for `yt-dlp`, `ffmpeg`, `deno`, and `aria2c` updates (`stage_executable_temp` / `commit_staged_binary`).
  - Improved `yt-dlp` error classification (cookies/auth/IP blocks) and surfaced fallback extractor errors instead of masking them.
  - Wired `--audio-only` properly, scoped `wait_for_queue` exit codes cleanly, refreshed `scripts/test_urls.json`, and updated `scripts/daily_test.py` to pass `--yes`.

---

## 🟡 Next Up: Parity & Usability (v0.9.x)

- **[ ] GUI & Extractor Parity:** Align `mangofetch-gui` (`egui`/`eframe`) with the latest `mangofetch-core` `v0.8.1` queue/error improvements and sync upstream extractor fixes.
- **[ ] Short CLI Binary / Subcommand Aliases (`mango`):** Add optional `mango` wrapper aliases (`d`, `dm`, `ls`, `cfg`, etc.) once stabilized without conflicting with subcommands.
- **[ ] Automated Platform Matrix:** Expand non-interactive smoke tests (`scripts/daily_test.py`) with cookie-aware profiles for auth-walled platforms (e.g., Reddit).

---

## 🟠 Ecosystem & Extensibility (v1.0.0)

- **[ ] Plugin SDK Stabilization:** Finalize `ABI_VERSION` guarantees for `mangofetch-plugin-sdk` and dynamic library loading safeguards across Linux/macOS/Windows.
- **[ ] Plugin Manager:** Add CLI commands to discover, install, verify, and update community plugins (`mangofetch plugin install <name>`).
- **[ ] Distributed Swarm & P2P Relay Hardening:** Expand `MANGOFETCH_RELAY` swarm features, resume support, and multi-instance queue coordination.

---

## 🛡️ Continuous Auditing & Quality Standards

1. **Dependency Minimization:** Keep optional dependencies properly feature-gated (`platforms` in `mangofetch-core`) and run `cargo deny check` / `cargo clippy` cleanly with `-D warnings`.
2. **Offline-Safe Test Coverage:** Maintain offline deterministic tests under `MANGOFETCH_OFFLINE=1` alongside isolated live smoke tests (`MANGOFETCH_DATA_DIR`).
3. **Documentation Alignment:** Keep `README.md`, `ROADMAP.md`, `CONTRIBUTING.md`, `docs/wiki/`, and `mangofetch about` outputs synchronized with actual code behavior.
