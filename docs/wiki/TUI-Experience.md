# 🖥️ TUI Experience Guide

MangoFetch includes a full-screen Terminal User Interface (TUI) built with `ratatui`. It provides an interactive dashboard to enqueue, monitor, and configure downloads without leaving the terminal.

## 🚀 Launching the TUI

Run `mangofetch` with no subcommands:
```bash
mangofetch
```

---

## 🧭 Navigation

### Tabs
Switch between the six workspace tabs with:
* **`Tab`**: Move to the next tab (or cycle Queue/History sub-views).
* **`Shift + Tab`**: Move to the previous tab.
* **`1-6`**: Jump directly to a tab (`1`=Home, `2`=Queue, `3`=History, `4`=Settings, `5`=About, `6`=Logs).

| Tab | Icon | Description |
| :--- | :---: | :--- |
| **Home** | 🏠 | Quick actions and workspace overview. |
| **Queue** | ⬇ | Active and queued downloads with real-time progress. |
| **History** | 📜 | Completed and failed downloads. |
| **Settings** | ⚙ | Interactive configuration editor. |
| **About** | ℹ | Application metadata, versions, and roadmap/changelog details. |
| **Logs** | 📋 | Live internal engine log viewer. |

---

## 🖱️ Mouse Support

MangoFetch supports mouse interactions in compatible terminals:
* **Scrolling**: Scroll tables, settings lists, and log panes with the mouse wheel.
* **Clicking**: Click tab headers at the top to switch views directly.

---

## ⌨️ Shortcuts & Controls

### General Navigation
* **`Tab` / `Shift + Tab`**: Next / previous tab.
* **`1-6`**: Direct tab jump.
* **`g` / `G`**: Jump to first / last item (or top / bottom of logs).

### Queue & History Actions
* **`j` / `Down`**: Select next item.
* **`k` / `Up`**: Select previous item.
* **`p`**: Pause selected download.
* **`r`**: Resume selected download.
* **`x`**: Remove selected item (with confirmation).
* **`a` / `n`**: Open the **Add Download** modal.

### Special Actions
* **`q` (press twice quickly)**: Double-q quit.
* **`?`**: Toggle the **Help Modal**.
* **`l`**: Toggle view layout mode.
* **`:` / `/`**: Enter Vim-style command mode.

### Settings Tab
* **`[` / `]`**: Reorder status bar modules.
* **`Enter` / `Left` / `Right`**: Toggle or cycle the selected setting.

---

## 🍓 Built-In Themes (13 Palettes + Custom JSON)

Choose your TUI theme in **Settings** or via `mangofetch config set appearance.tui_theme <name>`:

* **`mango`** (default — warm orange & gold)
* **`pitaya`** (vibrant pink & deep violet)
* **`coconut`** (warm beige & charcoal brown)
* **`guayaba`** (fresh pink & green)
* **`papaya`** (saturated orange & dark seeds)
* **`passionfruit`** (electric yellow & purple)
* **`lychee`** (ivory white & crimson)
* **`starfruit`** (bright yellow & lime edges)
* **`mangosteen`** (deep plum & pure white)
* **`kiwi`** (fuzzy brown & bright green)
* **`tropical`**
* **`frost`**
* **`monochrome`**

*(Custom JSON theme definitions are also supported in settings.)*

---

## 🎬 Animations Toggle

Enable or disable TUI animations for low-latency SSH sessions or static terminals from the **Settings** tab or via CLI:
```bash
mangofetch config set appearance.animations false
```

---

## ⌨️ Command Mode (Vim-Style)

1. Press **`:`** or **`/`** to open the command bar.
2. Enter a command (for example `:d https://...` or `:q`).
3. Press **`Enter`** to execute.

**Available TUI Commands**:
* **`:d <URL> [quality]`** / **`:download <URL>`**: Queue a new download.
* **`:q`**: Quit MangoFetch.
* **`:help`**: Open the help modal.
* **`:clear`**: Clear visible logs (when in the Logs tab).
