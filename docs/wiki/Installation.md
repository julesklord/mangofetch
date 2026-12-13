# 🚀 Installation Guide

This guide covers installing the interactive Terminal User Interface (TUI) client and integrating the core engine in Rust.

## 📋 System Requirements

* **Operating Systems**: Windows 10/11, Linux, macOS, and BSD.
* **Rust (`stable`)**: Required only when building from source or integrating `mangofetch-core` / `mangofetch-plugin-sdk`.

---

## 🛠️ External Tools (`yt-dlp` & `FFmpeg`)

MangoFetch uses external tools for generic extraction and stream muxing:

1. **[FFmpeg](https://ffmpeg.org/)**: Used for muxing separate audio/video streams and audio conversion.
2. **[yt-dlp](https://github.com/yt-dlp/yt-dlp)**: Powers fallback extraction for 1000+ websites.

> [!TIP]
> You do **not** need a separate Python 3 installation when using MangoFetch's auto-provisioned standalone `yt-dlp` binary. On missing or outdated tools, MangoFetch stages downloads into temporary files, verifies `--version` and SHA-256 checksums (`tool_hashes.json`), and commits updates atomically. Set `MANGOFETCH_OFFLINE=1` to disable network tool downloads during offline use or tests.

---

## 📦 Installing the TUI

### 1. Via Cargo (Recommended)
Install `mangofetch` to your system path:
```bash
cargo install mangofetch
```

> [!NOTE]
> Both `mangofetch` and `mangofetch-cli` install a binary named `mangofetch`. Install `mangofetch` if you want the interactive TUI + CLI, or `mangofetch-cli` if you only want the non-interactive CLI binary.

### 2. Building from Source
Clone and build the default workspace crate (`mangofetch-tui`):

```bash
git clone https://github.com/julesklord/mangofetch.git
cd mangofetch
cargo build --release
```

The binary will be located at `./target/release/mangofetch`.

To verify the offline test suite locally:
```bash
MANGOFETCH_OFFLINE=1 cargo test --workspace --bins --tests
```

### 3. Running the TUI
Simply run `mangofetch` without subcommands to launch the TUI directly:
```bash
mangofetch
```

---

## 📚 Using `mangofetch-core` as a Rust Library

Integrate `mangofetch-core` directly into bots, servers, or custom software by adding it to `Cargo.toml`:

```toml
[dependencies]
mangofetch-core = "0.8.1"
```

Or use the latest development branch from Git:
```toml
[dependencies]
mangofetch-core = { git = "https://github.com/julesklord/mangofetch", branch = "main" }
```
