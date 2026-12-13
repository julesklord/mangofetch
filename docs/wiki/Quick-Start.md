# ⚡ Quick Start Guide

Start downloading media with MangoFetch in less than a minute.

## 1. Verify Dependencies
First, check whether **FFmpeg** and **yt-dlp** are available:
```bash
mangofetch check
```

If needed, update managed external tools with:
```bash
mangofetch update
```

## 2. Your First Download
Download a video from YouTube (or any supported platform):
```bash
mangofetch download "https://www.youtube.com/watch?v=aqz-KE-bpKQ" --yes
```
*Passing `--yes` (`-y`) skips the confirmation prompt for scripts and quick runs. By default, files are saved to your system Downloads directory.*

## 3. Audio-Only & Custom Output Directory
Want MP3/audio only in a specific folder?
```bash
mangofetch download "https://www.youtube.com/watch?v=aqz-KE-bpKQ" --audio-only --output ./Music --yes
```

## 4. Enter Interactive Mode (TUI)
For the full-screen terminal dashboard, run `mangofetch` with no subcommand:
```bash
mangofetch
```

### Basic TUI Navigation
* **`Tab`**: Switch between tabs (or categories in Queue/History).
* **`/`** or **`:`**: Enter Vim-style command mode (type `:q` to exit).
* **`p` / `r`**: Pause / resume the selected download.
* **`q` (press twice quickly)**: Quick quit (double-q).
* **`a` / `n`**: Open the **Add Download** modal.
* **`1-6`**: Jump directly to a tab (`1`=Home, `2`=Queue, `3`=History, `4`=Settings, `5`=About, `6`=Logs).

## 5. Toggle Animations & Themes

Disable TUI animations in **Settings** or via CLI:
```bash
mangofetch config set appearance.animations false
```

Switch the TUI color palette (e.g., to **Passionfruit**):
```bash
mangofetch config set appearance.tui_theme passionfruit
```

For CLI subcommand styling, pass `--theme brutalist`, `--theme zen`, or `--theme auto` (default).

---

**Ready for more?**
* Check the [CLI Reference](CLI-Guide.md) for all flags and subcommands.
* Explore the [TUI Experience](TUI-Experience.md) for all shortcuts and 13 built-in themes.
