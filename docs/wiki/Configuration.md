# ⚙️ Configuration Guide

MangoFetch stores persistent settings in `settings.json` inside the application data directory (`app_data_dir()`).

## 📂 Locating `settings.json`

By default (`dirs::data_dir()/mangofetch`):
* **Linux**: `~/.local/share/mangofetch/settings.json` (or `$XDG_DATA_HOME/mangofetch/settings.json`)
* **macOS**: `~/Library/Application Support/mangofetch/settings.json`
* **Windows**: `%APPDATA%\mangofetch\settings.json`

Set `MANGOFETCH_DATA_DIR` to point to a custom directory (which also isolates `recovery.json`, logs, managed binaries, and plugins).

---

## 🎨 Appearance Settings

| Option | Description | Values |
| :--- | :--- | :--- |
| **TUI Theme** | Color palette used in interactive mode. | `mango`, `pitaya`, `coconut`, `guayaba`, `papaya`, `passionfruit`, `lychee`, `starfruit`, `mangosteen`, `kiwi`, `tropical`, `frost`, `monochrome` |
| **Nerd Fonts** | Enables Nerd Font icons in the TUI. | `ON` / `OFF` |
| **Animations** | Enable/disable TUI progress & UI animations. | `ON` / `OFF` |
| **Language** | Engine/UI language code. | `en`, `es`, etc. |

---

## ⬇️ Download Settings

| Option | Description | Values / Default |
| :--- | :--- | :--- |
| **Default Quality** | Preferred video resolution. | `best`, `1080p`, `720p`, `480p`, `360p` |
| **Organize Platforms** | Save files in subfolders named after each platform. | `OFF` |
| **Skip Existing** | Skip downloading if the target filename exists. | `ON` |
| **Embed Metadata** | Embed title, author, and metadata tags. | `ON` |
| **Embed Thumbnail** | Embed video thumbnail as cover art. | `ON` |
| **Download Subtitles** | Fetch and embed available subtitles. | `OFF` |
| **YouTube SponsorBlock** | Skip sponsored segments in YouTube videos. | `OFF` |

---

## ⚡ Advanced Engine Settings

| Option | Description | Typical Value |
| :--- | :--- | :--- |
| **Max Downloads** | Maximum concurrent queue items. | `2` – `5` |
| **Max Segments** | Parallel HTTP segments for direct downloads. | `8` – `32` |
| **Concurrent Fragments** | Fragments for HLS/DASH streams. | `4` – `16` |
| **Stagger Delay** | Delay (ms) between staggered segment connections. | `150ms` |
| **Retry Count** | Automatic retry attempts on transient failure. | `3` |

---

## 🌐 Proxy Configuration

Route HTTP and extractor traffic through a proxy:
* **Enabled**: `ON` / `OFF`
* **Type**: `http`, `socks5`, `socks5h`
* **Host / Port**: Proxy address and port.

---

## 🛠️ Managing Settings via CLI

Inspect or update values without editing JSON manually:

```bash
# List all settings as JSON
mangofetch config list

# Read one key
mangofetch config get download.video_quality

# Update a setting
mangofetch config set advanced.max_concurrent_downloads 4
```

---

## 🌿 Runtime Environment Variables

| Variable | Effect |
| :--- | :--- |
| `MANGOFETCH_DATA_DIR` | Override the root data directory containing `settings.json`, `recovery.json`, `logs/`, `bin/`, and `plugins/`. |
| `MANGOFETCH_OFFLINE` | Set `1` or `true` to block automatic network downloads/updates of `yt-dlp` and `ffmpeg`. |
| `MANGOFETCH_RELAY` | Override the P2P relay endpoint (`host:port`, default `relay.tonho.wtf:9009`). |
| `TWITCH_CLIENT_ID` | Optional Twitch GQL Client-ID for native Twitch clip API requests; when unset, Twitch skips native GQL and uses `yt-dlp`. |
