use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub const NEWTAB_URL: &str = "aether://newtab";
pub const HISTORY_URL: &str = "aether://history";
pub const BOOKMARKS_URL: &str = "aether://bookmarks";
pub const SETTINGS_URL: &str = "aether://settings";
pub const SHORTCUTS_URL: &str = "aether://shortcuts";
pub const SEARCH_URL_PREFIX: &str = "aether://search?q=";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Dark,
    Light,
}

impl Default for Theme {
    fn default() -> Self {
        Self::Dark
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SearchEngine {
    DuckDuckGo,
    Google,
    Brave,
    Bing,
}

impl Default for SearchEngine {
    fn default() -> Self {
        Self::DuckDuckGo
    }
}

impl SearchEngine {
    pub fn search_url(&self, query: &str) -> String {
        let encoded = url_encode(query);
        match self {
            SearchEngine::DuckDuckGo => format!("https://duckduckgo.com/?q={encoded}"),
            SearchEngine::Google => format!("https://www.google.com/search?q={encoded}"),
            SearchEngine::Brave => format!("https://search.brave.com/search?q={encoded}"),
            SearchEngine::Bing => format!("https://www.bing.com/search?q={encoded}"),
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            SearchEngine::DuckDuckGo => "DuckDuckGo",
            SearchEngine::Google => "Google",
            SearchEngine::Brave => "Brave",
            SearchEngine::Bing => "Bing",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub theme: Theme,
    pub search_engine: SearchEngine,
    pub show_bookmarks_bar: bool,
    pub homepage: String,
    pub default_zoom: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::Dark,
            search_engine: SearchEngine::DuckDuckGo,
            show_bookmarks_bar: true,
            homepage: NEWTAB_URL.to_string(),
            default_zoom: 1.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: u64,
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub title: String,
    pub url: String,
    pub visited_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SitePermission {
    pub origin: String,
    pub permission: String,
    pub allow: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct TabInfo {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub loading: bool,
    pub is_bookmarked: bool,
    pub pinned: bool,
    pub muted: bool,
    pub incognito: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedData {
    pub settings: Settings,
    pub bookmarks: Vec<Bookmark>,
    pub history: Vec<HistoryEntry>,
    #[serde(default)]
    pub permissions: Vec<SitePermission>,
}

impl Default for PersistedData {
    fn default() -> Self {
        Self {
            settings: Settings::default(),
            bookmarks: vec![
                Bookmark {
                    id: 1,
                    title: "GitHub".to_string(),
                    url: "https://github.com".to_string(),
                },
                Bookmark {
                    id: 2,
                    title: "Rust Docs".to_string(),
                    url: "https://doc.rust-lang.org/book/".to_string(),
                },
                Bookmark {
                    id: 3,
                    title: "Hacker News".to_string(),
                    url: "https://news.ycombinator.com".to_string(),
                },
                Bookmark {
                    id: 4,
                    title: "Wikipedia".to_string(),
                    url: "https://www.wikipedia.org".to_string(),
                },
                Bookmark {
                    id: 5,
                    title: "MDN".to_string(),
                    url: "https://developer.mozilla.org".to_string(),
                },
            ],
            history: Vec::new(),
            permissions: Vec::new(),
        }
    }
}

pub fn extract_origin(url: &str) -> String {
    if let Some(scheme_end) = url.find("://") {
        let after_scheme = &url[scheme_end + 3..];
        let host_end = after_scheme.find('/').unwrap_or(after_scheme.len());
        return url[..scheme_end + 3 + host_end].to_string();
    }
    url.to_string()
}

pub fn app_config_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            return PathBuf::from(appdata).join("Aether Browser");
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(".config").join("aether-browser");
        }
    }
    PathBuf::from(".")
}

pub fn webview_data_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            return PathBuf::from(local).join("Aether Browser").join("WebView2");
        }
    }
    app_config_dir().join("WebView2")
}

impl PersistedData {
    fn storage_path() -> PathBuf {
        app_config_dir().join("aether_data.json")
    }

    pub fn load() -> Self {
        let path = Self::storage_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(data) = serde_json::from_str::<PersistedData>(&raw) {
                return data;
            }
        }
        // One-time migration from legacy ./aether_data.json in working directory
        let legacy = PathBuf::from("aether_data.json");
        if legacy != path {
            if let Ok(raw) = fs::read_to_string(&legacy) {
                if let Ok(data) = serde_json::from_str::<PersistedData>(&raw) {
                    data.save();
                    return data;
                }
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        let path = Self::storage_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let tmp_path = path.with_extension("json.tmp");
            if fs::write(&tmp_path, &json).is_ok() {
                if fs::rename(&tmp_path, &path).is_err() {
                    let _ = fs::write(&path, &json);
                    let _ = fs::remove_file(&tmp_path);
                }
            }
        }
    }
}

pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn is_internal_url(url: &str) -> bool {
    url.starts_with("aether://")
}

/// Converts omnibox user input into a navigable URL.
pub fn resolve_input(input: &str, engine: &SearchEngine) -> String {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return NEWTAB_URL.to_string();
    }

    let lower = trimmed.to_lowercase();
    if lower.starts_with("aether://")
        || lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("file://")
    {
        return trimmed.to_string();
    }

    // Internal keyword aliases
    match lower.as_str() {
        "newtab" | "home" => return NEWTAB_URL.to_string(),
        "history" => return HISTORY_URL.to_string(),
        "bookmarks" => return BOOKMARKS_URL.to_string(),
        "settings" => return SETTINGS_URL.to_string(),
        "shortcuts" => return SHORTCUTS_URL.to_string(),
        _ => {}
    }

    // Universal Search Everything prefix: "? <query>" or "all <query>"
    if let Some(q) = trimmed.strip_prefix('?') {
        let q = q.trim();
        return format!("{SEARCH_URL_PREFIX}{}", url_encode(q));
    }

    // Search bangs: "!yt rust", "!gh wry", "!g weather", etc.
    if trimmed.starts_with('!') {
        let mut parts = trimmed.splitn(2, char::is_whitespace);
        let bang = parts.next().unwrap_or("").to_lowercase();
        let query = parts.next().unwrap_or("").trim();
        if !query.is_empty() {
            let encoded = url_encode(query);
            let bang_url = match bang.as_str() {
                "!g" | "!google" => Some(format!("https://www.google.com/search?q={encoded}")),
                "!d" | "!ddg" => Some(format!("https://duckduckgo.com/?q={encoded}")),
                "!b" | "!brave" => Some(format!("https://search.brave.com/search?q={encoded}")),
                "!bi" | "!bing" => Some(format!("https://www.bing.com/search?q={encoded}")),
                "!yt" | "!youtube" => {
                    Some(format!("https://www.youtube.com/results?search_query={encoded}"))
                }
                "!gh" | "!github" => Some(format!("https://github.com/search?q={encoded}")),
                "!w" | "!wiki" => {
                    Some(format!("https://en.wikipedia.org/wiki/Special:Search?search={encoded}"))
                }
                "!r" | "!reddit" => Some(format!("https://www.reddit.com/search/?q={encoded}")),
                "!rs" | "!crates" => Some(format!("https://crates.io/search?q={encoded}")),
                "!so" | "!stack" => {
                    Some(format!("https://stackoverflow.com/search?q={encoded}"))
                }
                "!mdn" => Some(format!("https://developer.mozilla.org/en-US/search?q={encoded}")),
                "!maps" => Some(format!("https://www.google.com/maps/search/{encoded}")),
                "!am" | "!amazon" => Some(format!("https://www.amazon.com/s?k={encoded}")),
                "!all" => Some(format!("{SEARCH_URL_PREFIX}{encoded}")),
                _ => None,
            };
            if let Some(url) = bang_url {
                return url;
            }
        }
    }

    if lower == "localhost" || lower.starts_with("localhost:") {
        return format!("http://{trimmed}");
    }

    // Heuristic: treat as URL if it contains no spaces and looks like a domain or IP.
    let looks_like_host = !trimmed.contains(' ')
        && trimmed.contains('.')
        && !trimmed.starts_with('.')
        && !trimmed.ends_with('.');

    if looks_like_host {
        format!("https://{trimmed}")
    } else {
        engine.search_url(trimmed)
    }
}

pub fn pretty_title_for_internal(url: &str) -> &'static str {
    if url.starts_with(SEARCH_URL_PREFIX) {
        return "Search Everything";
    }
    match url {
        NEWTAB_URL => "New Tab",
        HISTORY_URL => "History",
        BOOKMARKS_URL => "Bookmarks",
        SETTINGS_URL => "Settings",
        SHORTCUTS_URL => "Shortcuts",
        _ => "Aether",
    }
}

pub fn url_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                    out.push((h << 4) | l);
                    i += 3;
                } else {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

pub fn escape_html(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
