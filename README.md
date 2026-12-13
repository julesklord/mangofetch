<table border="0">
  <tr>
    <td width="200" align="center" valign="top">
      <img src="docs/assets/logo.svg" width="180" alt="MangoFetch logo">
    </td>
    <td valign="top">
      <h1>mangofetch (TUI / Core)</h1>
      <p><strong>Fast, Tropical, Pure Rust.</strong><br/>
      <em>The core engine SDK, shared CLI layer, and interactive Terminal User Interface (TUI) frontend of the mangoSuite.</em></p>
      <p>
        <a href="https://crates.io/crates/mangofetch"><img src="https://img.shields.io/crates/v/mangofetch?style=plastic&color=orange" alt="Crates.io"></a>
        <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-blue?style=plastic" alt="License GPL-3.0"></a>
        <img src="https://img.shields.io/badge/Built%20With-Rust-red?style=plastic&logo=rust" alt="Built with Rust">
        <img src="https://img.shields.io/badge/Architecture-Asynchronous-brightgreen?style=plastic" alt="Async">
        <img src="https://img.shields.io/badge/Concurrency-Tokio-purple?style=plastic" alt="Tokio">
      </p>
    </td>
  </tr>
</table>

---

<p align="center">
  <img src="docs/assets/shot.png" alt="MangoFetch in action" />
</p>

___

<!--toc:start-->
- [Overview](#overview)
- [The mangoSuite](#the-mangosuite)
- [Cross-Platform Compatibility](#cross-platform-compatibility)
- [Using as a Rust Library (mangofetch-core)](#using-as-a-rust-library-mangofetch-core)
- [TUI Installation & Run](#tui-installation--run)
  - [Via Cargo (Recommended)](#via-cargo-recommended)
  - [From Source](#from-source)
  - [Running the TUI](#running-the-tui)
- [Technical Architecture](#technical-architecture)
- [How the Engine Works](#how-the-engine-works)
- [Command Reference](#command-reference)
- [Environment Variables](#environment-variables)
- [Acknowledgments](#acknowledgments)
- [Contributing](#contributing)
- [License](#license)
<!--toc:end-->

## Overview

MangoFetch downloads media quickly across multiple platforms. It provides granular control over video and audio formats without complex configuration.

The **`mangofetch-core`** engine uses Tokio and Reqwest alongside native Rust extractors, BitTorrent (`librqbit`), and P2P relay transfers, while wrapping `yt-dlp` and `ffmpeg` to support over 1000 platforms.

This workspace contains four crates:
1. **`mangofetch`** (`mangofetch-tui/`): The interactive terminal frontend built with `ratatui`. Launches by default without arguments and also dispatches CLI subcommands.
2. **`mangofetch-cli-common`**: Shared CLI command definitions/dispatch (`clap`), output themes (`brutalist`, `zen`, `auto`), progress reporter, and formatters used by both `mangofetch` and `mangofetch-cli`.
3. **`mangofetch-core`**: The headless asynchronous download engine and unified `PlatformRegistry`.
4. **`mangofetch-plugin-sdk`**: The plugin SDK (`ABI_VERSION = 1`) for extending the engine's capabilities.

## The mangoSuite

MangoFetch is modularized across dedicated repositories:
* **[mangofetch](https://github.com/julesklord/mangofetch)** (This repo): Core engine SDK (`mangofetch-core`), shared CLI layer (`mangofetch-cli-common`), plugin SDK (`mangofetch-plugin-sdk`), and interactive Ratatui TUI (`mangofetch`).
* **[mangofetch-cli](https://github.com/julesklord/mangofetch-cli)**: Scriptable, pure CLI frontend for headless execution and server batch jobs.
* **[mangofetch-gui](https://github.com/julesklord/mangofetch-gui)**: Hardware-accelerated desktop GUI built with `egui` & `eframe`.

## Cross-Platform Compatibility

MangoFetch runs natively on multiple architectures and operating systems.

- **Operating Systems:** Windows (10/11), macOS (Intel and Apple Silicon), GNU/Linux, and BSD.
- **Architectures:** AMD64, ARM64, and ARMv7. It operates on desktops, MacBooks, and Raspberry Pi.
- **Atomic Dependency Management:** The engine detects missing binaries like `yt-dlp` and `ffmpeg`, stages updates to temporary files, verifies `--version` and SHA-256 checksums (`tool_hashes.json`), and commits them atomically so active runs never hit partially overwritten executables.

___

<p align="center">
  <img src="docs/assets/demo.gif" alt="MangoFetch TUI demo" />
</p>

---

## Using as a Rust Library (mangofetch-core)

Integrate `mangofetch-core` directly into Discord bots, web servers, or custom applications.

Add it to `Cargo.toml`:
```toml
[dependencies]
mangofetch-core = "0.8.1"
```

**Engine Capabilities:**
* **Unified Platform Registry:** `PlatformRegistry::with_default_platforms()` registers all native extractors, BitTorrent/P2P handlers, and the `yt-dlp` fallback in one call.
* **Simple Telemetry:** Track progress via `tokio::sync::mpsc` channels and the `DownloadReporter` trait.
* **Unified Traits:** Use the `PlatformDownloader` trait for video platforms, torrents, P2P transfers, and direct links.
* **Dependency Automation:** The engine manages and atomically updates external binaries (`yt-dlp`, `ffmpeg`).
* **Recovery:** The download manager persists queue state to `recovery.json` and handles retries and network interruptions.

---

## TUI Installation & Run

### Via Cargo (Recommended)

Install the TUI to your system path:

```zsh
cargo install mangofetch
```

### From Source

```zsh
git clone https://github.com/julesklord/mangofetch.git
cd mangofetch
cargo build --release
```

The compiled binary will be at `target/release/mangofetch`.

### Running the TUI

Simply run the binary without any arguments to launch the interactive TUI directly:

```zsh
mangofetch
```

> [!NOTE]
> You can still pass CLI subcommands to this binary (e.g., `mangofetch check`, `mangofetch info <url>`), while running it without a subcommand launches the TUI immediately.

Set `MANGOFETCH_OFFLINE=1` to run the offline workspace test suite without hitting external downloads:

```bash
MANGOFETCH_OFFLINE=1 cargo test --workspace --bins --tests
```

---

## Technical Architecture

The modular design separates the core engine, shared CLI runner, and terminal UI.

```mermaid
graph TD
    User([Terminal / App User]) -->|TUI Events / CLI| Frontend(mangofetch TUI)
    Script([Scripts / CI]) -->|CLI Subcommands| StandaloneCLI(mangofetch-cli)

    subgraph MangoFetch Workspace
        Frontend -->|TUI State & Events| Core(mangofetch-core)
        Frontend -->|CLI Subcommands| Common(mangofetch-cli-common)
        StandaloneCLI -->|Delegates CLI| Common
        Common -->|Dispatch & MPSC| Core

        subgraph Core Engine
            Core --> Manager[Manager: Queue & Recovery]
            Core --> Registry[Platform Registry]
            Manager --> IO[Tokio Async I/O]
            Registry --> Ext_Native[Native Extractors]
            Registry --> Ext_Generic[Generic Extractor]
        end

        Core -.->|Dynamic Loading| SDK(mangofetch-plugin-sdk)
    end

    Ext_Generic -->|Wraps| YTDLP[yt-dlp Binary]
    Ext_Native -->|Muxes Audio/Video| FFmpeg[FFmpeg Binary]
    Ext_Native -->|BitTorrent / P2P| RQBit[librqbit]
    YTDLP -.-> Network((Internet))
    IO -.-> Network
    IO --> Disk[(Local Storage)]
```

### Core Components

- **`mangofetch-core`**: Manages the download queue, recovery state, platform extractors, and atomic dependency provisioning.
- **`mangofetch-cli-common`**: Provides shared `clap` command definitions, dispatch logic, output formatting, themes, and terminal progress bars.
- **`mangofetch` (`mangofetch-tui/`)**: The interactive terminal dashboard using `ratatui` (with 13 built-in tropical/visual themes) plus full CLI support.
- **`mangofetch-plugin-sdk`**: A toolkit for extending features at runtime via shared libraries.

---

## How the Engine Works

The queue processes multiple items concurrently. It isolates failures and triggers automatic retries.

```mermaid
stateDiagram-v2
    [*] --> Queued : Submit URL
    Queued --> FetchingMetadata : Worker Thread Picks Item
    FetchingMetadata --> Active : Media Info Resolved
    FetchingMetadata --> Error : Network/Parse Failure

    state Active {
        [*] --> Allocating
        Allocating --> Downloading : Progress Stream via MPSC
        Downloading --> Muxing : Audio+Video Merge (FFmpeg)
        Muxing --> [*]
    }

    Active --> Paused : User Pauses
    Paused --> Active : User Resumes
    Active --> Seeding : BitTorrent Complete
    Seeding --> Complete : Seed Goal Reached
    Active --> Complete : Success
    Active --> Error : Interruption / Connection Drop
    Error --> Queued : Retry Logic Triggered (Auto-Recovery)
    Complete --> [*]
```

### Internal Features

- **Progress Reporting:** Background channels provide updates without blocking the UI.
- **Atomic Binary Provisioning:** Locates, verifies (`--version` and SHA-256), and atomically swaps `ffmpeg` and `yt-dlp`.
- **Smart Error Classification:** Surfaces actionable authentication, cookie, and IP-block errors cleanly across extractors and `yt-dlp` fallback.

---

## Command Reference

View the **[Official Wiki](docs/wiki/Home.md)** for full details.

* **[Installation Guide](docs/wiki/Installation.md)**
* **[Quick Start Guide](docs/wiki/Quick-Start.md)**
* **[CLI Command Reference](docs/wiki/CLI-Guide.md)**
* **[TUI Interactive Guide](docs/wiki/TUI-Experience.md)**
* **[Technical Architecture](docs/wiki/Architecture.md)**

**Global Flags:** `-v, --verbose`, `--theme <brutalist|zen|auto>` (default: `auto`), `--ascii-only`, `-h, --help`, `-V, --version`.

| Command | Key Options / Notes | Description |
| :--- | :--- | :--- |
| `mangofetch` | *(no subcommand)* | Launch the interactive TUI. |
| `mangofetch download <url>` | `-o`, `-q`, `-a/--audio-only`, `-y/--yes`, `--video-format`, `--audio-format`, `--audio-quality` | Download media from a URL, magnet link, or `p2p:` code. |
| `mangofetch download-multiple <file>` | `-o`, `-y/--yes`, `--video-format`, `--audio-format`, `--audio-quality` | Batch process links from a text file. |
| `mangofetch info <url>` | `<url>` | View metadata without downloading. |
| `mangofetch send <file>` | `<file>` | Share a local file via P2P (`p2p:` share code). |
| `mangofetch list` | `--active`, `--queued`, `--completed`, `--failed` | View current queue and recovery items. |
| `mangofetch clean` | `--finished`, `--failed`, `--logs` | Clear queue history or old log files (>7d / >100MB). |
| `mangofetch config` | `get <key>`, `set <key> <val>`, `list` | Inspect or modify settings. |
| `mangofetch check` | — | Verify `yt-dlp` and `FFmpeg` availability. |
| `mangofetch update` | — | Update managed external binaries. |
| `mangofetch logs` | `--tail <lines>` (default `20`) | View recent application logs. |
| `mangofetch about` | `version`, `roadmap`, `changelog`, `terms` | Show version, roadmap, changelog, and license info. |

*(Short `mango` subcommand aliases are planned — see [ROADMAP.md](ROADMAP.md).)*

## Environment Variables

| Variable | Purpose |
| :--- | :--- |
| `MANGOFETCH_DATA_DIR` | Override the application data directory (config, `recovery.json`, logs, managed `bin/`). |
| `MANGOFETCH_OFFLINE` | Set `1` or `true` to disable automatic network binary downloads/freshness checks. |
| `MANGOFETCH_RELAY` | Override the default P2P relay address (`relay.tonho.wtf:9009`). |
| `TWITCH_CLIENT_ID` | Optional Twitch GQL client ID for native Twitch metadata lookup (otherwise falls back to `yt-dlp`). |

---

## Acknowledgments

- **[OmniGet](https://github.com/tonhowtf/omniget)** — Inspired the original engine logic.
- **[yt-dlp](https://github.com/yt-dlp/yt-dlp)** — Handles broad extractor fallback.

## Contributing

Submit pull requests for features or fixes. Open an issue first for major changes. See [CONTRIBUTING.md](CONTRIBUTING.md) for details.

## License

<p align="center">
  Built by <a href="https://github.com/julesklord">Jules</a>,
  <a href="https://github.com/tonhowtf">tonhowtf</a> (omniget) and collaborators.<br>
  Released under the GPL-3.0-or-later License.
</p>
