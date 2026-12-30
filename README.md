# Aether Browser

A fast, minimal, borderless **OLED desktop web browser** built in **Rust** with [`tao`](https://crates.io/crates/tao) and [`wry`](https://crates.io/crates/wry) (uses WebView2 on Windows, WebKit on macOS/Linux).

<p align="center">
  <img src="assets/aether-logo.png" alt="Aether Browser Logo" width="112" />
</p>

## Features
- **Frameless, Borderless OLED UI**: Pure `#000000` black (and clean `#ffffff` light mode), rounded pill buttons, zero glow, integrated window controls (`—`, `□`, `×`), and smooth GPU-composited transitions.
- **Multi-Tab Management**: New/close/reopen tabs, pinned tabs, duplicate tab, close other tabs, audio mute/unmute, private (incognito) tabs, middle-click close, drag-to-move & double-click maximize.
- **Search Everything & Bangs**:
  - `? <query>` or `Ctrl+Shift+K` opens `aether://search?q=...` across bookmarks, history, internal pages, and web engines.
  - Omnibox bangs: `!g`, `!d`, `!b`, `!bi`, `!yt`, `!gh`, `!w`, `!r`, `!rs`, `!so`, `!mdn`, `!maps`, `!am`.
- **Chrome-like Right-Click Menus**: Custom rounded OLED context menus for links, images, selected text, inputs, page actions, and tab actions (`Shift+Right-click` opens the native menu).
- **Find in Page (`Ctrl+F`)**, **Print (`Ctrl+P`)**, **View Page Source (`Ctrl+U`)**, **DevTools (`F12` / `Ctrl+Shift+I`)**, and **Fullscreen (`F11`)**.
- **Custom Site Permissions**: Rounded OLED permission prompts for Camera, Microphone, Location, Notifications, Clipboard, and Sensors with per-site management in `aether://settings`.
- **Set as Default Browser (Windows)**: Per-user `HKCU` registration in `aether://settings` + command-line URL launch support.
- **Standard App Data Storage**:
  - Settings, bookmarks, history, and permissions are saved atomically to `%APPDATA%\Aether Browser\aether_data.json`.
  - WebView2 cache, cookies, and logins are stored in `%LOCALAPPDATA%\Aether Browser\WebView2`.

## Built-in Pages
- `aether://newtab` — Live clock, greeting, search bar, shortcut tiles, recent sites
- `aether://search?q=` — Universal Search Everything page
- `aether://bookmarks` — Add/remove bookmarks and New Tab shortcuts
- `aether://history` — Filterable browsing history with one-click clear
- `aether://shortcuts` — Keyboard shortcuts & search bangs guide
- `aether://settings` — Default Browser, theme, search engine, bookmarks bar, homepage, and Site Permissions

## Keyboard Shortcuts
| Shortcut | Action |
|---|---|
| `Ctrl+T` / `Ctrl+Shift+N` | New Tab / New Private Tab |
| `Ctrl+W` / `Ctrl+Shift+T` | Close Tab / Reopen Closed Tab |
| `Ctrl+Tab` / `Ctrl+1..9` | Next Tab / Jump to Tab |
| `Ctrl+L` / `Ctrl+K` | Focus Address Bar |
| `Ctrl+Shift+K` | Open Search Everything |
| `Ctrl+F` | Find in Page |
| `Ctrl+R` | Reload |
| `Alt+Left` / `Alt+Right` | Back / Forward |
| `Ctrl+D` / `Ctrl+Shift+B` | Bookmark Page / Toggle Bookmarks Bar |
| `Ctrl+H` / `Ctrl+/` | History / Shortcuts Guide |
| `Ctrl+P` / `Ctrl+U` | Print / View Page Source |
| `Ctrl++` / `Ctrl+-` / `Ctrl+0` | Zoom In / Out / Reset |
| `F11` / `F12` (`Ctrl+Shift+I`) | Fullscreen / DevTools |

## Build From Source
```bash
cargo build --release
```
No console window opens in release builds (`windows_subsystem = "windows"`), and `assets/aether.ico` is embedded via `build.rs`.

## Windows Installer
Build the Inno Setup 6 installer from [installer/AetherBrowser.iss](installer/AetherBrowser.iss):
```powershell
ISCC.exe installer\AetherBrowser.iss
```
