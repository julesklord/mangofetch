# 🌍 Platform Support Registry

MangoFetch routes URLs through `PlatformRegistry::with_default_platforms()` in `mangofetch-core`: specialized extractors run first, and unsupported or generic domains automatically fall back to **yt-dlp** (`GenericYtdlpDownloader`).

## 🥇 Registered Extractors (`PlatformRegistry`)

`register_default_platforms()` registers the following extractors in priority order:

| Platform | Scope & Notes |
| :--- | :--- |
| **YouTube** | Videos, Shorts, Playlists, and audio extraction (`--audio-only`). |
| **Instagram** | Posts, Reels, Stories, and carousels (hybrid extractor + `yt-dlp` fallback). |
| **Pinterest** | Video pins and media posts (`yt-dlp` fallback surfaces clear errors when native lookup fails). |
| **TikTok** | Video and slideshow URLs via native lookup + `yt-dlp` fallback. |
| **Twitter / X** | Video and GIF posts (`x.com`, `twitter.com`, `vxtwitter.com`, `fixvx.com`). |
| **Twitch** | Twitch clips (`clips.twitch.tv`, `twitch.tv/*/clip/*`); uses native GQL when `TWITCH_CLIENT_ID` is set, otherwise delegates cleanly to `yt-dlp`. |
| **Bluesky** | Embedded video posts (`bsky.app`) with `yt-dlp` fallback. |
| **Reddit** | Hosted video posts (`reddit.com`, `v.redd.it`, `redd.it`). *Note: anonymous access often returns HTTP 403 / requires browser cookies.* |
| **Vimeo** | Direct/embed streams (`vimeo.com`, `player.vimeo.com`). *Note: DRM-protected formats are rejected unless valid unencrypted streams exist.* |
| **Bilibili** | Multi-quality video/audio streams (`bilibili.com`, `bilibili.tv`, `b23.tv`). |
| **Magnet / Torrents** | Native BitTorrent downloads for `magnet:?xt=...` links and `.torrent` URLs via embedded `librqbit`. |
| **P2P Share Codes** | Direct `p2p:<word>-<word>-<word>-<word>` transfers via relay (`MANGOFETCH_RELAY`). |
| **Generic (`yt-dlp`)** | Fallback extractor for **Telegram** (`t.me`), direct media files (`.mp4`, etc.), and **1000+ other sites**. |

### 🎓 Recognized Domains (`Platform::from_url`)
In addition to the extractors above, `Platform::from_url()` classifies **Telegram**, **Udemy**, **Hotmart**, **Kiwify**, **Gumroad**, **Teachable**, **Kajabi**, **Skool**, **Great Courses / Wondrium**, **Thinkific**, **Rocketseat**, **Douyin**, **Kuaishou**, **Xiaohongshu**, **Tencent Video**, **iQIYI**, **MangoTV**, and **Youku** for metadata/organization.

---

## 🧪 Live Platform Smoke Tests

Both `mangofetch` and `mangofetch-cli` ship `scripts/test_urls.json` (containing verified sample URLs per platform) and `scripts/daily_test.py` (which rotates through 5 URLs non-interactively using `--yes`).

When running manual tests, prefer isolating queue state with a temporary `MANGOFETCH_DATA_DIR` and `--output` directory.
