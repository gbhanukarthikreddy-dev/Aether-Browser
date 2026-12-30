use crate::state::{
    escape_html, url_encode, Bookmark, HistoryEntry, SearchEngine, Settings, SitePermission, Theme,
};

fn theme_attr(theme: &Theme) -> &'static str {
    match theme {
        Theme::Dark => "dark",
        Theme::Light => "light",
    }
}

fn shared_css() -> &'static str {
    r#"
  :root {
    --font: "Inter", "Segoe UI", system-ui, -apple-system, sans-serif;
    --ease: cubic-bezier(0.22, 1, 0.36, 1);
    --ease-spring: cubic-bezier(0.34, 1.56, 0.64, 1);
    --bg: #000000;
    --surface: #111111;
    --surface-hover: #1b1b1b;
    --surface-inner: #1a1a1a;
    --text: #f3f3f3;
    --muted: #8e8e8e;
    --subtle: #666666;
    --primary-bg: #f3f3f3;
    --primary-fg: #000000;
    --danger: #e5484d;
  }
  [data-theme="light"] {
    --bg: #ffffff;
    --surface: #f4f4f4;
    --surface-hover: #e9e9e9;
    --surface-inner: #eaeaea;
    --text: #0a0a0a;
    --muted: #606060;
    --subtle: #8a8a8a;
    --primary-bg: #0a0a0a;
    --primary-fg: #ffffff;
    --danger: #dc2626;
  }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  @keyframes aetherFadeUp {
    from {
      opacity: 0;
      transform: translateY(10px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }
  html, body {
    min-height: 100vh;
    font-family: var(--font);
    background: var(--bg);
    color: var(--text);
    -webkit-font-smoothing: antialiased;
    transition: background 0.25s var(--ease), color 0.25s var(--ease);
  }
  a { color: inherit; text-decoration: none; }
  button { font-family: var(--font); cursor: pointer; }
  .container, .wrap {
    animation: aetherFadeUp 0.34s var(--ease) both;
  }
  .container {
    width: 100%;
    max-width: 860px;
    margin: 0 auto;
    padding: 36px 24px 64px;
  }
  .page-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 12px;
    margin-bottom: 20px;
  }
  .page-title {
    font-size: 22px;
    font-weight: 600;
    letter-spacing: -0.02em;
  }
  .btn {
    border: none;
    background: var(--surface);
    color: var(--text);
    padding: 9px 18px;
    border-radius: 9999px;
    font-size: 12.5px;
    font-weight: 500;
    white-space: nowrap;
    flex-shrink: 0;
    transition: background 0.2s var(--ease), opacity 0.2s var(--ease), transform 0.16s var(--ease-spring);
  }
  .btn:hover { background: var(--surface-hover); }
  .btn:active { transform: scale(0.95); }
  .btn.primary {
    background: var(--primary-bg);
    color: var(--primary-fg);
  }
  .btn.primary:hover { opacity: 0.88; }
  .btn.danger { color: var(--danger); }
  .card {
    background: var(--surface);
    border: none;
    border-radius: 18px;
    padding: 18px 20px;
    transition: background 0.2s var(--ease);
  }
  .tile, .row-link, .recent-row {
    transition: background 0.2s var(--ease), transform 0.18s var(--ease);
  }
  .tile:active, .row-link:active, .recent-row:active {
    transform: scale(0.97);
  }
  @media (prefers-reduced-motion: reduce) {
    *, *::before, *::after {
      animation-duration: 0.01ms !important;
      transition-duration: 0.01ms !important;
    }
  }
  .empty {
    text-align: center;
    color: var(--muted);
    padding: 40px 16px;
    font-size: 13.5px;
  }
"#
}

pub fn render_newtab(settings: &Settings, bookmarks: &[Bookmark], history: &[HistoryEntry]) -> String {
    let theme = theme_attr(&settings.theme);
    let engine_name = settings.search_engine.display_name();

    let mut tiles_html = String::new();
    for bm in bookmarks.iter().take(8) {
        let initial = bm
            .title
            .chars()
            .next()
            .unwrap_or('A')
            .to_uppercase()
            .to_string();
        tiles_html.push_str(&format!(
            r#"<button class="tile" data-url="{}" onclick="go(this.dataset.url)">
                 <div class="tile-icon">{}</div>
                 <div class="tile-label">{}</div>
               </button>"#,
            escape_html(&bm.url),
            escape_html(&initial),
            escape_html(&bm.title)
        ));
    }
    tiles_html.push_str(
        r#"<button class="tile" data-url="aether://bookmarks" onclick="go(this.dataset.url)">
             <div class="tile-icon">+</div>
             <div class="tile-label">Add Shortcut</div>
           </button>"#,
    );

    let mut recent_html = String::new();
    for entry in history.iter().rev().take(5) {
        recent_html.push_str(&format!(
            r#"<button class="recent-row" data-url="{}" onclick="go(this.dataset.url)">
                 <span class="recent-title">{}</span>
                 <span class="recent-url">{}</span>
               </button>"#,
            escape_html(&entry.url),
            escape_html(&entry.title),
            escape_html(&entry.url)
        ));
    }

    let recent_section = if history.is_empty() {
        String::new()
    } else {
        format!(
            r#"<div class="section">
                 <div class="section-title">Recent</div>
                 <div class="card recent-list">{recent_html}</div>
               </div>"#
        )
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="en" data-theme="{theme}">
<head>
<meta charset="UTF-8" />
<title>New Tab</title>
<style>
{css}
  body {{
    display: flex;
    flex-direction: column;
    align-items: center;
    background: var(--bg);
  }}
  .wrap {{
    width: 100%;
    max-width: 680px;
    padding: 76px 24px 56px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 30px;
  }}
  .header-block {{
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    text-align: center;
  }}
  .clock {{
    font-size: 56px;
    font-weight: 600;
    letter-spacing: -0.04em;
    line-height: 1;
    font-variant-numeric: tabular-nums;
  }}
  .greeting {{
    font-size: 14px;
    color: var(--muted);
  }}
  .search-box {{
    width: 100%;
    display: flex;
    align-items: center;
    gap: 8px;
    background: var(--surface);
    border: none;
    border-radius: 9999px;
    padding: 6px 6px 6px 20px;
    transition: background 0.14s;
  }}
  .search-box:focus-within {{
    background: var(--surface-hover);
  }}
  .search-box input {{
    flex: 1 1 auto;
    min-width: 0;
    border: none;
    outline: none;
    background: transparent;
    color: var(--text);
    font-family: var(--font);
    font-size: 14px;
    padding: 7px 0;
  }}
  .search-box input::placeholder {{ color: var(--subtle); }}
  .engine-chip {{
    font-size: 11px;
    font-weight: 500;
    color: var(--muted);
    background: var(--bg);
    padding: 5px 10px;
    border-radius: 9999px;
    white-space: nowrap;
    flex-shrink: 0;
  }}
  .tiles {{
    width: 100%;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(112px, 1fr));
    gap: 10px;
  }}
  .tile {{
    min-width: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    padding: 18px 10px;
    border-radius: 18px;
    border: none;
    background: var(--surface);
    color: var(--text);
    overflow: hidden;
    transition: background 0.14s;
  }}
  .tile:hover {{
    background: var(--surface-hover);
  }}
  .tile-icon {{
    width: 38px;
    height: 38px;
    border-radius: 9999px;
    display: grid;
    place-items: center;
    font-size: 14px;
    font-weight: 600;
    color: var(--text);
    background: var(--surface-inner);
    flex-shrink: 0;
  }}
  .tile-label {{
    width: 100%;
    text-align: center;
    font-size: 12px;
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }}
  .section {{
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }}
  .section-title {{
    padding-left: 6px;
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--muted);
  }}
  .recent-list {{
    width: 100%;
    padding: 6px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }}
  .recent-row {{
    width: 100%;
    min-width: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    border: none;
    background: transparent;
    color: var(--text);
    padding: 10px 14px;
    border-radius: 9999px;
    text-align: left;
  }}
  .recent-row:hover {{ background: var(--surface-hover); }}
  .recent-title {{
    flex: 1 1 auto;
    min-width: 0;
    font-size: 13px;
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }}
  .recent-url {{
    flex: 0 1 45%;
    min-width: 0;
    font-size: 11.5px;
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    text-align: right;
  }}
  .quick-links {{
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 8px;
  }}
</style>
</head>
<body>
  <div class="wrap">
    <div class="header-block">
      <div class="clock" id="clock">--:--</div>
      <div class="greeting" id="greeting">Aether</div>
    </div>

    <form class="search-box" id="search-form">
      <input id="q" type="text" placeholder="Search or enter URL" autofocus />
      <span class="engine-chip">{engine_name}</span>
      <button class="btn primary" type="submit">Go</button>
    </form>

    <div class="tiles">{tiles_html}</div>

    {recent_section}

    <div class="quick-links">
      <button class="btn" onclick="go('aether://search?q=')">Search All</button>
      <button class="btn" onclick="go('aether://bookmarks')">Bookmarks</button>
      <button class="btn" onclick="go('aether://history')">History</button>
      <button class="btn" onclick="go('aether://shortcuts')">Shortcuts</button>
      <button class="btn" onclick="go('aether://settings')">Settings</button>
    </div>
  </div>

  <script>
    function go(url) {{
      window.ipc.postMessage(JSON.stringify({{ type: "navigate", url }}));
    }}
    document.getElementById("search-form").addEventListener("submit", (e) => {{
      e.preventDefault();
      const q = document.getElementById("q").value.trim();
      if (q) go(q);
    }});
    function updateClock() {{
      const now = new Date();
      const hh = String(now.getHours()).padStart(2, "0");
      const mm = String(now.getMinutes()).padStart(2, "0");
      document.getElementById("clock").textContent = `${{hh}}:${{mm}}`;
      const h = now.getHours();
      const greet = h < 12 ? "Good morning" : h < 18 ? "Good afternoon" : "Good evening";
      document.getElementById("greeting").textContent = greet;
    }}
    updateClock();
    setInterval(updateClock, 15000);
  </script>
</body>
</html>"#,
        css = shared_css()
    )
}

pub fn render_history(settings: &Settings, history: &[HistoryEntry]) -> String {
    let theme = theme_attr(&settings.theme);
    let body_html = if history.is_empty() {
        r#"<div class="card empty">No browsing history yet.</div>"#.to_string()
    } else {
        let mut rows = String::new();
        for entry in history.iter().rev().take(200) {
            rows.push_str(&format!(
                r#"<div class="row">
                     <button class="row-link" data-url="{}" onclick="go(this.dataset.url)">
                       <span class="row-title">{}</span>
                       <span class="row-url">{}</span>
                     </button>
                   </div>"#,
                escape_html(&entry.url),
                escape_html(&entry.title),
                escape_html(&entry.url)
            ));
        }
        format!(r#"<div class="card list">{rows}</div>"#)
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="en" data-theme="{theme}">
<head>
<meta charset="UTF-8" />
<title>History</title>
<style>
{css}
  .filter-input {{
    width: 100%;
    border: none;
    background: var(--surface);
    color: var(--text);
    padding: 10px 18px;
    border-radius: 9999px;
    font-family: var(--font);
    font-size: 13.5px;
    outline: none;
    margin-bottom: 14px;
  }}
  .filter-input::placeholder {{ color: var(--subtle); }}
  .list {{ padding: 6px; display: flex; flex-direction: column; gap: 2px; }}
  .row {{ display: flex; align-items: center; min-width: 0; }}
  .row-link {{
    width: 100%;
    min-width: 0;
    border: none;
    background: transparent;
    color: var(--text);
    padding: 10px 14px;
    border-radius: 9999px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    text-align: left;
  }}
  .row-link:hover {{ background: var(--surface-hover); }}
  .row-title {{
    flex: 1 1 auto;
    min-width: 0;
    font-size: 13.5px;
    font-weight: 500;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }}
  .row-url {{
    flex: 0 1 45%;
    min-width: 0;
    font-size: 12px;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    text-align: right;
  }}
</style>
</head>
<body>
  <div class="container">
    <div class="page-header">
      <h1 class="page-title">History</h1>
      <button class="btn danger" onclick="clearHistory()">Clear History</button>
    </div>
    <input id="filter" class="filter-input" type="text" placeholder="Filter history..." />
    {body_html}
  </div>
  <script>
    function go(url) {{
      window.ipc.postMessage(JSON.stringify({{ type: "navigate", url }}));
    }}
    function clearHistory() {{
      window.ipc.postMessage(JSON.stringify({{ type: "clear_history" }}));
    }}
    const filterEl = document.getElementById("filter");
    if (filterEl) {{
      filterEl.addEventListener("input", () => {{
        const q = filterEl.value.toLowerCase();
        document.querySelectorAll(".row").forEach((row) => {{
          row.style.display = row.textContent.toLowerCase().includes(q) ? "" : "none";
        }});
      }});
    }}
  </script>
</body>
</html>"#,
        css = shared_css()
    )
}

pub fn render_bookmarks(settings: &Settings, bookmarks: &[Bookmark]) -> String {
    let theme = theme_attr(&settings.theme);
    let body_html = if bookmarks.is_empty() {
        r#"<div class="card empty">No bookmarks yet. Click the star icon in the address bar to save a page.</div>"#.to_string()
    } else {
        let mut rows = String::new();
        for bm in bookmarks {
            rows.push_str(&format!(
                r#"<div class="row">
                     <button class="row-link" data-url="{}" onclick="go(this.dataset.url)">
                       <span class="row-title">{}</span>
                       <span class="row-url">{}</span>
                     </button>
                     <button class="btn danger small" onclick="del({})">Remove</button>
                   </div>"#,
                escape_html(&bm.url),
                escape_html(&bm.title),
                escape_html(&bm.url),
                bm.id
            ));
        }
        format!(r#"<div class="card list">{rows}</div>"#)
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="en" data-theme="{theme}">
<head>
<meta charset="UTF-8" />
<title>Bookmarks</title>
<style>
{css}
  .add-form {{
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-bottom: 16px;
    padding: 12px;
  }}
  .add-form input {{
    flex: 1 1 180px;
    min-width: 0;
    border: none;
    background: var(--bg);
    color: var(--text);
    padding: 9px 16px;
    border-radius: 9999px;
    font-family: var(--font);
    font-size: 13px;
    outline: none;
  }}
  .add-form input::placeholder {{ color: var(--subtle); }}
  .list {{ padding: 6px; display: flex; flex-direction: column; gap: 2px; }}
  .row {{ display: flex; align-items: center; gap: 8px; min-width: 0; padding-right: 6px; }}
  .row-link {{
    flex: 1 1 auto;
    min-width: 0;
    border: none;
    background: transparent;
    color: var(--text);
    padding: 10px 14px;
    border-radius: 9999px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    text-align: left;
  }}
  .row-link:hover {{ background: var(--surface-hover); }}
  .row-title {{
    flex: 1 1 auto;
    min-width: 0;
    font-size: 13.5px;
    font-weight: 500;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }}
  .row-url {{
    flex: 0 1 45%;
    min-width: 0;
    font-size: 12px;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    text-align: right;
  }}
  .small {{ padding: 6px 12px; font-size: 12px; background: var(--surface-inner); }}
</style>
</head>
<body>
  <div class="container">
    <div class="page-header">
      <h1 class="page-title">Bookmarks</h1>
    </div>
    <form class="card add-form" id="add-form">
      <input id="title" type="text" placeholder="Title (e.g. Rust Lang)" required />
      <input id="url" type="text" placeholder="https://www.rust-lang.org" required />
      <button class="btn primary" type="submit">Add</button>
    </form>
    {body_html}
  </div>
  <script>
    function go(url) {{
      window.ipc.postMessage(JSON.stringify({{ type: "navigate", url }}));
    }}
    function del(id) {{
      window.ipc.postMessage(JSON.stringify({{ type: "delete_bookmark", id }}));
    }}
    document.getElementById("add-form").addEventListener("submit", (e) => {{
      e.preventDefault();
      const title = document.getElementById("title").value.trim();
      const url = document.getElementById("url").value.trim();
      if (title && url) {{
        window.ipc.postMessage(JSON.stringify({{ type: "add_bookmark", title, url }}));
      }}
    }});
  </script>
</body>
</html>"#,
        css = shared_css()
    )
}

pub fn render_settings(settings: &Settings, permissions: &[SitePermission]) -> String {
    let theme = theme_attr(&settings.theme);
    let sel_ddg = if settings.search_engine == SearchEngine::DuckDuckGo { "selected" } else { "" };
    let sel_google = if settings.search_engine == SearchEngine::Google { "selected" } else { "" };
    let sel_brave = if settings.search_engine == SearchEngine::Brave { "selected" } else { "" };
    let sel_bing = if settings.search_engine == SearchEngine::Bing { "selected" } else { "" };
    let bm_checked = if settings.show_bookmarks_bar { "checked" } else { "" };
    let dark_selected = if settings.theme == Theme::Dark { "selected" } else { "" };
    let light_selected = if settings.theme == Theme::Light { "selected" } else { "" };

    let perms_html = if permissions.is_empty() {
        r#"<div class="card empty" style="padding: 20px;">No saved site permissions yet. Websites will ask before using Camera, Mic, Location, or Notifications.</div>"#.to_string()
    } else {
        let mut rows = String::new();
        for p in permissions {
            let status = if p.allow { "Allowed" } else { "Blocked" };
            rows.push_str(&format!(
                r#"<div class="perm-row">
                     <div class="perm-meta">
                       <span class="perm-origin">{}</span>
                       <span class="perm-kind">{}</span>
                     </div>
                     <div class="perm-right">
                       <span class="perm-status">{status}</span>
                       <button class="btn danger small" data-origin="{}" data-perm="{}" onclick="removePerm(this.dataset.origin, this.dataset.perm)">Reset</button>
                     </div>
                   </div>"#,
                escape_html(&p.origin),
                escape_html(&p.permission),
                escape_html(&p.origin),
                escape_html(&p.permission)
            ));
        }
        format!(
            r#"<div class="card perm-list">{rows}</div>
               <div style="margin-top: 10px;">
                 <button class="btn danger" onclick="clearPerms()">Clear All Permissions</button>
               </div>"#
        )
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="en" data-theme="{theme}">
<head>
<meta charset="UTF-8" />
<title>Settings</title>
<style>
{css}
  .settings-grid {{ display: flex; flex-direction: column; gap: 10px; }}
  .setting-row {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 16px;
  }}
  .setting-meta {{ flex: 1 1 220px; min-width: 0; }}
  .setting-label {{ font-size: 14px; font-weight: 500; }}
  .setting-desc {{ font-size: 12.5px; color: var(--muted); margin-top: 2px; }}
  select, input[type="text"] {{
    width: 220px;
    max-width: 100%;
    border: none;
    background: var(--bg);
    color: var(--text);
    padding: 9px 16px;
    border-radius: 9999px;
    font-family: var(--font);
    font-size: 13px;
    outline: none;
    flex-shrink: 0;
  }}
  input[type="checkbox"] {{
    width: 18px;
    height: 18px;
    accent-color: var(--primary-bg);
    cursor: pointer;
    flex-shrink: 0;
  }}
  .actions {{
    margin-top: 18px;
    display: flex;
    align-items: center;
    gap: 12px;
  }}
  .saved {{
    font-size: 12.5px;
    color: var(--muted);
    opacity: 0;
    transition: opacity 0.2s;
  }}
  .saved.show {{ opacity: 1; }}
  .section-head {{
    margin-top: 32px;
    margin-bottom: 12px;
    font-size: 16px;
    font-weight: 600;
  }}
  .perm-list {{
    padding: 6px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }}
  .perm-row {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 12px;
    padding: 10px 14px;
    border-radius: 9999px;
  }}
  .perm-row:hover {{ background: var(--surface-hover); }}
  .perm-meta {{
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }}
  .perm-origin {{
    font-size: 13.5px;
    font-weight: 500;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }}
  .perm-kind {{
    font-size: 11.5px;
    color: var(--muted);
    background: var(--bg);
    padding: 3px 9px;
    border-radius: 9999px;
    flex-shrink: 0;
  }}
  .perm-right {{
    display: flex;
    align-items: center;
    gap: 10px;
    flex-shrink: 0;
  }}
  .perm-status {{
    font-size: 12px;
    color: var(--muted);
  }}
  .small {{ padding: 6px 12px; font-size: 12px; background: var(--surface-inner); }}
</style>
</head>
<body>
  <div class="container">
    <div class="page-header">
      <h1 class="page-title">Settings</h1>
    </div>

    <div class="settings-grid">
      <div class="card setting-row">
        <div class="setting-meta">
          <div class="setting-label">Default Browser</div>
          <div class="setting-desc">Register Aether on this PC and open Windows Default Apps to confirm.</div>
        </div>
        <button class="btn primary" id="default-browser-btn" type="button">Set as Default</button>
      </div>
      <div class="saved" id="default-msg" style="margin-top: -2px; padding-left: 6px;">Registered. Select Aether Browser in Windows Default Apps.</div>

      <div class="card setting-row">
        <div class="setting-meta">
          <div class="setting-label">Appearance</div>
          <div class="setting-desc">Pure OLED black or clean light surface.</div>
        </div>
        <select id="theme">
          <option value="dark" {dark_selected}>OLED Dark</option>
          <option value="light" {light_selected}>Light</option>
        </select>
      </div>

      <div class="card setting-row">
        <div class="setting-meta">
          <div class="setting-label">Search Engine</div>
          <div class="setting-desc">Default engine for address bar queries.</div>
        </div>
        <select id="engine">
          <option value="duckduckgo" {sel_ddg}>DuckDuckGo</option>
          <option value="google" {sel_google}>Google</option>
          <option value="brave" {sel_brave}>Brave Search</option>
          <option value="bing" {sel_bing}>Bing</option>
        </select>
      </div>

      <div class="card setting-row">
        <div class="setting-meta">
          <div class="setting-label">Show Bookmarks Bar</div>
          <div class="setting-desc">Pin favorite sites below the address bar.</div>
        </div>
        <input id="show_bm" type="checkbox" {bm_checked} />
      </div>

      <div class="card setting-row">
        <div class="setting-meta">
          <div class="setting-label">Homepage</div>
          <div class="setting-desc">Opened when clicking the Home button.</div>
        </div>
        <input id="homepage" type="text" value="{homepage}" />
      </div>
    </div>

    <div class="actions">
      <button class="btn primary" id="save-btn">Save Settings</button>
      <div class="saved" id="saved-msg">Saved.</div>
    </div>

    <h2 class="section-head">Site Permissions</h2>
    {perms_html}
  </div>

  <script>
    function removePerm(origin, permission) {{
      window.ipc.postMessage(JSON.stringify({{ type: "delete_permission", origin, permission }}));
    }}
    function clearPerms() {{
      window.ipc.postMessage(JSON.stringify({{ type: "clear_permissions" }}));
    }}

    document.getElementById("default-browser-btn").addEventListener("click", () => {{
      window.ipc.postMessage(JSON.stringify({{ type: "set_as_default_browser" }}));
      const msg = document.getElementById("default-msg");
      msg.classList.add("show");
      setTimeout(() => msg.classList.remove("show"), 4000);
    }});

    document.getElementById("save-btn").addEventListener("click", () => {{
      const payload = {{
        type: "update_settings",
        theme: document.getElementById("theme").value,
        search_engine: document.getElementById("engine").value,
        show_bookmarks_bar: document.getElementById("show_bm").checked,
        homepage: document.getElementById("homepage").value.trim() || "aether://newtab",
      }};
      window.ipc.postMessage(JSON.stringify(payload));
      const msg = document.getElementById("saved-msg");
      msg.classList.add("show");
      setTimeout(() => msg.classList.remove("show"), 1800);
    }});
  </script>
</body>
</html>"#,
        css = shared_css(),
        homepage = escape_html(&settings.homepage)
    )
}

pub fn render_search_everything(
    settings: &Settings,
    query: &str,
    bookmarks: &[Bookmark],
    history: &[HistoryEntry],
) -> String {
    let theme = theme_attr(&settings.theme);
    let q = query.trim();
    let q_lower = q.to_lowercase();
    let encoded = url_encode(q);

    let web_targets = [
        ("DuckDuckGo", format!("https://duckduckgo.com/?q={encoded}")),
        ("Google", format!("https://www.google.com/search?q={encoded}")),
        ("Brave", format!("https://search.brave.com/search?q={encoded}")),
        ("Bing", format!("https://www.bing.com/search?q={encoded}")),
        ("YouTube", format!("https://www.youtube.com/results?search_query={encoded}")),
        ("GitHub", format!("https://github.com/search?q={encoded}")),
        ("Wikipedia", format!("https://en.wikipedia.org/wiki/Special:Search?search={encoded}")),
        ("Reddit", format!("https://www.reddit.com/search/?q={encoded}")),
        ("crates.io", format!("https://crates.io/search?q={encoded}")),
        ("Stack Overflow", format!("https://stackoverflow.com/search?q={encoded}")),
        ("MDN", format!("https://developer.mozilla.org/en-US/search?q={encoded}")),
        ("Maps", format!("https://www.google.com/maps/search/{encoded}")),
    ];

    let mut web_btns = String::new();
    for (name, url) in &web_targets {
        let target = if q.is_empty() {
            url.split('?').next().unwrap_or(url).to_string()
        } else {
            url.clone()
        };
        web_btns.push_str(&format!(
            r#"<button class="btn" data-url="{}" onclick="go(this.dataset.url)">{}</button>"#,
            escape_html(&target),
            escape_html(name)
        ));
    }

    let bm_matches: Vec<&Bookmark> = bookmarks
        .iter()
        .filter(|b| {
            q_lower.is_empty()
                || b.title.to_lowercase().contains(&q_lower)
                || b.url.to_lowercase().contains(&q_lower)
        })
        .take(20)
        .collect();

    let bm_section = if bm_matches.is_empty() {
        String::new()
    } else {
        let mut rows = String::new();
        for bm in bm_matches {
            rows.push_str(&format!(
                r#"<button class="row-link" data-url="{}" onclick="go(this.dataset.url)">
                     <span class="row-title">{}</span>
                     <span class="row-url">{}</span>
                   </button>"#,
                escape_html(&bm.url),
                escape_html(&bm.title),
                escape_html(&bm.url)
            ));
        }
        format!(
            r#"<div class="section">
                 <div class="section-title">Bookmarks</div>
                 <div class="card list">{rows}</div>
               </div>"#
        )
    };

    let hist_matches: Vec<&HistoryEntry> = history
        .iter()
        .rev()
        .filter(|h| {
            q_lower.is_empty()
                || h.title.to_lowercase().contains(&q_lower)
                || h.url.to_lowercase().contains(&q_lower)
        })
        .take(20)
        .collect();

    let hist_section = if hist_matches.is_empty() {
        String::new()
    } else {
        let mut rows = String::new();
        for h in hist_matches {
            rows.push_str(&format!(
                r#"<button class="row-link" data-url="{}" onclick="go(this.dataset.url)">
                     <span class="row-title">{}</span>
                     <span class="row-url">{}</span>
                   </button>"#,
                escape_html(&h.url),
                escape_html(&h.title),
                escape_html(&h.url)
            ));
        }
        format!(
            r#"<div class="section">
                 <div class="section-title">History</div>
                 <div class="card list">{rows}</div>
               </div>"#
        )
    };

    let actions = [
        ("New Tab", "aether://newtab"),
        ("Bookmarks", "aether://bookmarks"),
        ("History", "aether://history"),
        ("Shortcuts", "aether://shortcuts"),
        ("Settings", "aether://settings"),
    ];
    let mut action_btns = String::new();
    for (label, url) in actions {
        if q_lower.is_empty() || label.to_lowercase().contains(&q_lower) {
            action_btns.push_str(&format!(
                r#"<button class="btn" data-url="{url}" onclick="go(this.dataset.url)">{label}</button>"#
            ));
        }
    }
    let actions_section = if action_btns.is_empty() {
        String::new()
    } else {
        format!(
            r#"<div class="section">
                 <div class="section-title">Pages</div>
                 <div class="chips">{action_btns}</div>
               </div>"#
        )
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="en" data-theme="{theme}">
<head>
<meta charset="UTF-8" />
<title>Search Everything</title>
<style>
{css}
  .search-form {{
    display: flex;
    gap: 8px;
    background: var(--surface);
    border-radius: 9999px;
    padding: 6px 6px 6px 20px;
    margin-bottom: 24px;
  }}
  .search-form input {{
    flex: 1 1 auto;
    min-width: 0;
    border: none;
    outline: none;
    background: transparent;
    color: var(--text);
    font-family: var(--font);
    font-size: 14px;
    padding: 7px 0;
  }}
  .search-form input::placeholder {{ color: var(--subtle); }}
  .section {{ margin-bottom: 22px; display: flex; flex-direction: column; gap: 10px; }}
  .section-title {{
    padding-left: 6px;
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--muted);
  }}
  .chips {{ display: flex; flex-wrap: wrap; gap: 8px; }}
  .list {{ padding: 6px; display: flex; flex-direction: column; gap: 2px; }}
  .row-link {{
    width: 100%;
    min-width: 0;
    border: none;
    background: transparent;
    color: var(--text);
    padding: 10px 14px;
    border-radius: 9999px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    text-align: left;
  }}
  .row-link:hover {{ background: var(--surface-hover); }}
  .row-title {{
    flex: 1 1 auto;
    min-width: 0;
    font-size: 13.5px;
    font-weight: 500;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }}
  .row-url {{
    flex: 0 1 45%;
    min-width: 0;
    font-size: 12px;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    text-align: right;
  }}
</style>
</head>
<body>
  <div class="container">
    <div class="page-header">
      <h1 class="page-title">Search Everything</h1>
    </div>
    <form class="search-form" id="search-form">
      <input id="q" type="text" value="{q_esc}" placeholder="Search bookmarks, history, pages, or the web..." autofocus />
      <button class="btn primary" type="submit">Search</button>
    </form>

    <div class="section">
      <div class="section-title">Search Web</div>
      <div class="chips">{web_btns}</div>
    </div>

    {actions_section}
    {bm_section}
    {hist_section}
  </div>
  <script>
    function go(url) {{
      window.ipc.postMessage(JSON.stringify({{ type: "navigate", url }}));
    }}
    document.getElementById("search-form").addEventListener("submit", (e) => {{
      e.preventDefault();
      const q = document.getElementById("q").value.trim();
      go("aether://search?q=" + encodeURIComponent(q));
    }});
  </script>
</body>
</html>"#,
        css = shared_css(),
        q_esc = escape_html(q)
    )
}

pub fn render_shortcuts(settings: &Settings) -> String {
    let theme = theme_attr(&settings.theme);
    let keys = [
        ("Ctrl + T", "Open new tab"),
        ("Ctrl + Shift + N", "Open private (incognito) tab"),
        ("Ctrl + W", "Close current tab"),
        ("Ctrl + Shift + T", "Reopen last closed tab"),
        ("Ctrl + Tab", "Switch to next tab"),
        ("Ctrl + 1 .. 9", "Jump to tab by number"),
        ("Ctrl + L / Ctrl + K", "Focus address bar"),
        ("Ctrl + Shift + K", "Open Search Everything"),
        ("Ctrl + F", "Find in page"),
        ("Ctrl + P", "Print page"),
        ("Ctrl + U", "View page source"),
        ("Ctrl + R", "Reload current page"),
        ("Alt + Left / Right", "Back / Forward"),
        ("Ctrl + D", "Bookmark current page"),
        ("Ctrl + Shift + B", "Toggle bookmarks bar"),
        ("Ctrl + H", "Open history"),
        ("Ctrl + + / - / 0", "Zoom in / out / reset"),
        ("F11", "Toggle fullscreen"),
        ("F12 / Ctrl + Shift + I", "Open DevTools / Inspect"),
        ("Right-click", "Context menu (Shift+Right-click for native)"),
        ("Ctrl + /", "Open shortcuts guide"),
    ];
    let mut key_rows = String::new();
    for (k, desc) in keys {
        key_rows.push_str(&format!(
            r#"<div class="row"><span class="desc">{desc}</span><kbd class="kbd">{k}</kbd></div>"#
        ));
    }

    let bangs = [
        ("? query", "Search Everything (bookmarks, history, web)"),
        ("!g query", "Search Google"),
        ("!d query", "Search DuckDuckGo"),
        ("!b query", "Search Brave"),
        ("!bi query", "Search Bing"),
        ("!yt query", "Search YouTube"),
        ("!gh query", "Search GitHub"),
        ("!w query", "Search Wikipedia"),
        ("!r query", "Search Reddit"),
        ("!rs query", "Search crates.io"),
        ("!so query", "Search Stack Overflow"),
        ("!mdn query", "Search MDN Web Docs"),
        ("!maps query", "Search Google Maps"),
        ("!am query", "Search Amazon"),
    ];
    let mut bang_rows = String::new();
    for (b, desc) in bangs {
        bang_rows.push_str(&format!(
            r#"<div class="row"><span class="desc">{desc}</span><kbd class="kbd">{b}</kbd></div>"#
        ));
    }

    format!(
        r#"<!DOCTYPE html>
<html lang="en" data-theme="{theme}">
<head>
<meta charset="UTF-8" />
<title>Shortcuts</title>
<style>
{css}
  .section {{ margin-bottom: 24px; display: flex; flex-direction: column; gap: 10px; }}
  .section-title {{
    padding-left: 6px;
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--muted);
  }}
  .list {{ padding: 6px; display: flex; flex-direction: column; gap: 2px; }}
  .row {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 10px 14px;
    border-radius: 9999px;
  }}
  .row:hover {{ background: var(--surface-hover); }}
  .desc {{ font-size: 13.5px; color: var(--text); }}
  .kbd {{
    font-family: var(--font);
    font-size: 11.5px;
    font-weight: 600;
    padding: 4px 10px;
    border-radius: 9999px;
    background: var(--bg);
    color: var(--muted);
    white-space: nowrap;
    flex-shrink: 0;
  }}
</style>
</head>
<body>
  <div class="container">
    <div class="page-header">
      <h1 class="page-title">Shortcuts &amp; Search Bangs</h1>
      <button class="btn" onclick="go('aether://newtab')">New Tab</button>
    </div>

    <div class="section">
      <div class="section-title">Keyboard Shortcuts</div>
      <div class="card list">{key_rows}</div>
    </div>

    <div class="section">
      <div class="section-title">Omnibox Search Shortcuts</div>
      <div class="card list">{bang_rows}</div>
    </div>
  </div>
  <script>
    function go(url) {{
      window.ipc.postMessage(JSON.stringify({{ type: "navigate", url }}));
    }}
  </script>
</body>
</html>"#,
        css = shared_css()
    )
}
