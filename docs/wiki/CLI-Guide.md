# 🛠️ CLI Reference Guide

The MangoFetch CLI shares one unified command runner (`mangofetch-cli-common`) across both `mangofetch` and `mangofetch-cli`.

> [!NOTE]
> In `mangofetch`, running the binary with **no subcommand** launches the interactive TUI. In `mangofetch-cli`, a subcommand is required.

## 🌐 Global Flags

Pass global flags before the subcommand:

```bash
mangofetch [GLOBAL_FLAGS] <COMMAND>
```

* **`-v, --verbose`**: Enable verbose diagnostic output.
* **`--theme <THEME>`**: Choose CLI output formatting style: `brutalist`, `zen`, or `auto` (default: `auto`, uses brutalist formatting).
* **`--ascii-only`**: Disable Unicode box-drawing/symbols in CLI output.
* **`-h, --help`**: Print help information.
* **`-V, --version`**: Print binary version.

---

## 📥 Media Downloads & P2P

### `download <URL>`
Download a single media URL, magnet link, or `p2p:` share code.
* **Usage**: `mangofetch download <URL> [OPTIONS]`
* **Options**:
  * `-o, --output <PATH>`: Custom output directory.
  * `-q, --quality <LABEL>`: Target resolution/quality (e.g., `1080p`, `720p`, `360p`, `best`).
  * `--video-format <EXT>`: Preferred video container (`mp4`, `mkv`, `webm`).
  * `--audio-format <EXT>`: Preferred audio format (`mp3`, `m4a`, `flac`, `wav`).
  * `--audio-quality <QUALITY>`: Audio bitrate/quality (`320K`, `192K`, `0`).
  * `-a, --audio-only`: Download and extract audio only.
  * `-y, --yes`: Skip interactive confirmation prompt.
* **Exit Behavior**: Waits for newly enqueued task(s) to finish and exits with status `1` if any fails.

### `download-multiple <FILE>`
Batch download URLs listed in a text file (one URL per line; blank lines and `#` comments are skipped).
* **Usage**: `mangofetch download-multiple <FILE> [OPTIONS]`
* **Options**:
  * `-o, --output <PATH>`: Custom output directory.
  * `--video-format <EXT>`: Preferred video container (`mp4`, `mkv`, `webm`).
  * `--audio-format <EXT>`: Preferred audio format (`mp3`, `m4a`, `flac`, `wav`).
  * `--audio-quality <QUALITY>`: Audio bitrate/quality (`320K`, `192K`, `0`).
  * `-y, --yes`: Skip confirmation prompt.

### `send <FILE>`
Share a local file via MangoFetch's P2P relay and print a `p2p:` share code for recipients.
* **Usage**: `mangofetch send <FILE>`

---

## 🔍 Discovery & Inspection

### `info <URL>`
Inspect media metadata without starting a download.
* **Usage**: `mangofetch info <URL>`
* **Output**: Shows title, author, resolved platform, duration, media type, and available qualities.

---

## 🚦 Queue Management

### `list`
View downloads stored in the queue/recovery history.
* **Usage**: `mangofetch list [FILTERS]`
* **Filters**: `--active`, `--queued`, `--completed`, `--failed`.

### `clean`
Clear finished items, failed items, or old logs safely without removing unrelated queue entries.
* **Usage**: `mangofetch clean [OPTIONS]`
* **Options**:
  * `--finished`: Remove completed entries.
  * `--failed`: Remove failed entries.
  * `--logs`: Remove log files older than 7 days (or exceeding 100 MB total).

---

## ⚙️ Configuration

### `config`
Inspect or update `settings.json` directly from the terminal.
* **Subcommands**:
  * `list`: Print all current settings as formatted JSON.
  * `get <KEY>`: Read a specific dot-separated setting (e.g., `download.video_quality`).
  * `set <KEY> <VALUE>`: Update a setting (e.g., `mangofetch config set appearance.tui_theme pitaya`).

---

## 📋 System & Maintenance

### `check`
Verify that external dependencies (`yt-dlp`, `FFmpeg`) are installed and executable.

### `update`
Force-check and atomically update managed external tools (`yt-dlp`, `FFmpeg`).

### `logs`
Print recent log entries for debugging.
* **Usage**: `mangofetch logs [--tail <LINES>]` (default: `20`).

### `about`
Show application metadata, license, roadmap, or changelog.
* **Subcommands**: `version`, `roadmap`, `changelog`, `terms` (or run `mangofetch about` with no topic for the summary card).

---

## 🌿 Environment Variables

* **`MANGOFETCH_DATA_DIR`**: Override the data directory (`settings.json`, `recovery.json`, logs, managed `bin/`, `plugins/`). Useful for test isolation.
* **`MANGOFETCH_OFFLINE`**: Set to `1` or `true` to prevent automatic network downloads/updates of `yt-dlp` or `ffmpeg`.
* **`MANGOFETCH_RELAY`**: Override the P2P relay server (`host:port`, default `relay.tonho.wtf:9009`).
* **`TWITCH_CLIENT_ID`**: Optional Twitch GQL client ID for native Twitch clip lookups (otherwise falls back to `yt-dlp`).
