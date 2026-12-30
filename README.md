# Aether Browser

A fast, modern desktop web browser built in **Rust** using [`tao`](https://crates.io/crates/tao) and [`wry`](https://crates.io/crates/wry) (uses your OS native web engine — WebView2 on Windows, WebKit on macOS/Linux — so modern websites render cleanly).

## Features
- **Sleek Multi-Tab UI**: Rounded pill tabs, loading spinner, progress bar, dark & light themes
- **Smart Omnibox**: Detects URLs vs search queries, SSL/internal indicator, inline zoom pill, bookmark star
- **Bookmarks Bar & Manager**: Pin/unpin favorites and manage them at `aether://bookmarks`
- **Built-in Pages**:
  - `aether://newtab` — Live clock, greeting, search bar, quick-access tiles, recent sites
  - `aether://history` — Browsing history with one-click clear
  - `aether://bookmarks` — Add/remove bookmarks
  - `aether://settings` — Theme, default search engine (DuckDuckGo, Google, Brave, Bing), bookmarks bar toggle, homepage
- **Persistent Storage**: Saves settings, bookmarks, and history to `aether_data.json`

## Prerequisites
1. Install Rust via [rustup.rs](https://rustup.rs/).
2. On Windows 10/11, WebView2 Runtime is already pre-installed. (On Linux, install `webkit2gtk` dev packages.)

## Build & Run
```bash
cargo run --release
```

## Keyboard Shortcuts
| Shortcut | Action |
|---|---|
| `Ctrl+T` | New Tab |
| `Ctrl+W` | Close Tab |
| `Ctrl+Shift+T` | Reopen Closed Tab |
| `Ctrl+Tab` | Next Tab |
| `Ctrl+L` | Focus Address Bar |
| `Ctrl+R` | Reload |
| `Alt+Left` / `Alt+Right` | Back / Forward |
| `Ctrl+D` | Bookmark Current Page |
| `Ctrl+Shift+B` | Toggle Bookmarks Bar |
| `Ctrl+H` | Open History |
| `Ctrl++` / `Ctrl+-` / `Ctrl+0` | Zoom In / Out / Reset |
