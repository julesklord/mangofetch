# 🥭 MangoFetch TUI / Core Wiki

Welcome to the official documentation for **mangofetch**, the core library SDK, shared CLI runner, and master Terminal User Interface (TUI) frontend of the `mangoSuite`.

This workspace contains four crates:
1. **`mangofetch`** (`mangofetch-tui/`): Master terminal dashboard client using `ratatui` (runs by default when launched without subcommands) plus CLI command support.
2. **`mangofetch-cli-common`**: Shared CLI subcommand parser, dispatch engine, themes, progress reporter, and output formatters.
3. **`mangofetch-core`**: Asynchronous download engine used across all suite clients.
4. **`mangofetch-plugin-sdk`**: Extension library (`ABI_VERSION = 1`) for dynamic extraction plugins.

---

## 🧭 Navigation

### 🚀 Getting Started
* **[Installation Guide](Installation.md)**: How to install the TUI client or import `mangofetch-core` in Rust.
* **[Quick Start Guide](Quick-Start.md)**: First download with CLI or TUI in under 60 seconds.

### 🛠️ User Guides
* **[TUI Experience](TUI-Experience.md)**: Interactive Terminal User Interface, 13 built-in themes, Vim command mode, and mouse support.
* **[CLI Reference](CLI-Guide.md)**: All CLI subcommands, global flags, and environment variables.
* **[Configuration](Configuration.md)**: Fine-tuning `settings.json`, download paths, concurrency, and proxy settings.
* **[P2P Sharing](P2P-Sharing.md)**: Sending and receiving files directly via `p2p:` share codes.

### 🏗️ Technical Architecture
* **[The Core Engine](Architecture.md)**: Asynchronous queue, `PlatformRegistry`, atomic binary provisioning, and recovery logic.
* **[Platform Registry](Platforms.md)**: Registered extractors, `yt-dlp` fallback, and platform notes.
* **[Plugin Development](Plugin-Development.md)**: Building custom plugins using `mangofetch-plugin-sdk`.

---

## 🍊 The mangoSuite
For headless scripts or desktop GUIs, you can also use the sibling frontends:
* **[mangofetch-cli](https://github.com/julesklord/mangofetch-cli)**: Scriptable, pure CLI frontend for headless/server use.
* **[mangofetch-gui](https://github.com/julesklord/mangofetch-gui)**: Hardware-accelerated desktop client built with `egui` & `eframe`.

---

## 🛡️ License
MangoFetch is licensed under **GPL-3.0-or-later**.
