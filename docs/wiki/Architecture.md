# 🏗️ Technical Architecture

MangoFetch is built as a modular download ecosystem in **Rust**. It separates core downloading, shared CLI orchestration, terminal UI, and runtime plugins across dedicated workspace crates and sibling frontends.

## 📦 Workspace & Suite Structure

Inside the `mangofetch` repository, there are four workspace crates:

1. **`mangofetch-core`**: The central headless download engine.
   - Fully asynchronous on `tokio` (`reqwest`, `librqbit`, `tokio-util`).
   - Houses `PlatformRegistry::with_default_platforms()` (behind the default `platforms` feature) and the `PlatformDownloader` trait.
   - Manages the **Download Queue** (`queue.rs`) with active concurrency slots, active-item completion guards, and crash-safe persistence to `recovery.json`.
   - Implements native engines:
     - **Direct Downloader**: Multi-segment parallel HTTP downloader.
     - **Native HLS Downloader**: M3U8 parser supporting AES-128 segment decryption (`aes` + `cbc`) and parallel chunk fetching.
     - **BitTorrent Engine**: Embedded `librqbit` for magnet links and `.torrent` URLs.
     - **P2P Relay Client**: Chunked TCP relay protocol (`p2p:<4-word-code>`) with `MANGOFETCH_RELAY` support.
   - Handles **FFmpeg** and **yt-dlp** orchestration, auth/cookie/IP error classification (`translate_ytdlp_error`), and fallback error surfacing.
   - Implements **Atomic Dependency Provisioning** (`dependencies.rs`): downloads (`yt-dlp`, `ffmpeg`, `deno`, `aria2c`) are staged to unique temporary files (`stage_executable_temp`), verified (`--version` / SHA-256 via `tool_hashes.json`), and atomically renamed (`commit_staged_binary`). Honors `MANGOFETCH_OFFLINE=1` to skip background freshness checks/downloads.

2. **`mangofetch-cli-common`**: Shared CLI frontend library.
   - Defines all `clap` subcommands (`Commands`), global theme builder (`brutalist`, `zen`, `auto`), command dispatch (`dispatch_command`), queue tracking (`wait_for_queue`), output cards, and `indicatif` progress reporting (`CLIReporter`).
   - Consumed by both `mangofetch` (`mangofetch-tui`) and the standalone `mangofetch-cli` repository.

3. **`mangofetch` (`mangofetch-tui/`)**: The default workspace binary.
   - Launches the interactive `ratatui` TUI (13 built-in themes, mouse support, Vim command mode) when invoked with no subcommand, or delegates CLI subcommands to `mangofetch-cli-common`.

4. **`mangofetch-plugin-sdk`**: Runtime plugin SDK (`ABI_VERSION = 1`).
   - Exposes `MangoFetchPlugin`, `PluginHost`, `export_plugin!`, and `PluginManifest`.

### Sibling Suite Repositories
* **`mangofetch-cli`**: Standalone pure-CLI crate consuming `mangofetch-cli-common` for headless scripts and automation.
* **`mangofetch-gui`**: Hardware-accelerated desktop application built with `egui` & `eframe`.

---

## 🔄 Download Lifecycle

```mermaid
graph TD
    A["Resource URL / Magnet / P2P Code"] --> B["PlatformRegistry::with_default_platforms()"]
    B --> C["find_platform() -> PlatformDownloader"]
    C -->|Dedicated Extractor| D["Native / Hybrid Metadata Extraction"]
    C -->|Generic Fallback| E["Invoke yt-dlp Metadata Extraction"]
    C -->|P2P / Magnet| F["Connect Relay / Torrent Swarm"]
    D & E & F --> G["DownloadQueue::enqueue()"]
    G --> H["Queued State (in recovery.json)"]
    H -->|Queue slot opens| I["Active State (Downloading)"]
    I -->|HTTP / HLS / P2P / Torrent| J["Fetch Chunks & Decrypt (if HLS)"]
    J --> K["Subprocess Post-Processing (FFmpeg Mux/Extract)"]
    K --> L["Atomic / Validated Output"]
    L --> M["Completed State"]
```

---

## ⚡ Technical Highlights

### 🖥️ Native Decrypting HLS Downloader
MangoFetch includes a native HLS engine in Rust that fetches `.m3u8` playlists, resolves segment URIs, decrypts AES-128 segments on the fly, and assembles streams without spawning unnecessary wrappers.

### 🛡️ Atomic Binary Provisioning & Subprocess Safety
- `stage_executable_temp` + `commit_staged_binary` ensure managed binary updates never overwrite a running `yt-dlp` or `ffmpeg` executable in place.
- Subprocess invocations pass explicit `OsStr` arguments (avoiding shell interpolation) and sanitize output filenames via `sanitize-filename`.

### 🔌 Dynamic Plugins
The plugin manager loads compiled shared libraries (`.so`, `.dll`, `.dylib`) via `libloading` and validates `ABI_VERSION` before initialization.
