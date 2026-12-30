#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod permissions;
mod scripts;
mod state;
mod ui;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Fullscreen, Window, WindowBuilder},
};
use wry::{PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder};

use permissions::PermissionManager;
use scripts::BROWSER_FEATURES_INIT_SCRIPT;
use state::{
    is_internal_url, now_unix, pretty_title_for_internal, resolve_input, url_decode,
    webview_data_dir, Bookmark, HistoryEntry, PersistedData, SearchEngine, SitePermission, TabInfo,
    Theme, BOOKMARKS_URL, HISTORY_URL, NEWTAB_URL, SEARCH_URL_PREFIX, SETTINGS_URL, SHORTCUTS_URL,
};

const TAB_AND_TOOLBAR_HEIGHT: f64 = 82.0;
const BOOKMARKS_BAR_HEIGHT: f64 = 30.0;

#[derive(Debug)]
enum UserEvent {
    Ipc(IpcMessage),
    PageTitleChanged { tab_id: u64, title: String },
    PageLoadChanged { tab_id: u64, finished: bool, url: String },
    OpenInNewTab(String),
    PermissionPrompt {
        tab_id: u64,
        request_id: u64,
        origin: String,
        permission: String,
    },
    SetFullscreen(bool),
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum IpcMessage {
    ChromeReady,
    NewTab,
    NewIncognitoTab,
    CloseTab { id: u64 },
    CloseActiveTab,
    CloseOtherTabs { id: u64 },
    SwitchTab { id: u64 },
    SwitchTabIndex { index: usize },
    NextTab,
    ReopenClosedTab,
    FocusOmnibox,
    Navigate { url: String },
    OpenInNewTab { url: String },
    OpenInIncognito { url: String },
    OpenInternal { page: String },
    DuplicateTab,
    DuplicateTabById { id: u64 },
    TogglePinTab { id: u64 },
    ToggleMuteTab { id: u64 },
    ShowTabMenu { id: u64, x: i32 },
    FindInPage,
    ViewSource,
    OpenDevTools,
    ToggleFullscreen,
    Back,
    Forward,
    Reload,
    Home,
    ToggleBookmark,
    ToggleBookmarksBar,
    ToggleTheme,
    Zoom { action: String },
    DragWindow,
    MinimizeWindow,
    ToggleMaximizeWindow,
    CloseWindow,
    SetAsDefaultBrowser,
    PermissionResponse {
        request_id: u64,
        allow: bool,
        remember: bool,
    },
    DeletePermission {
        origin: String,
        permission: String,
    },
    ClearPermissions,
    ClearHistory,
    AddBookmark { title: String, url: String },
    DeleteBookmark { id: u64 },
    UpdateSettings {
        theme: Theme,
        search_engine: SearchEngine,
        show_bookmarks_bar: bool,
        homepage: String,
    },
}

#[derive(Serialize)]
struct ChromeState<'a> {
    tabs: Vec<TabInfo>,
    active_tab_id: u64,
    theme: &'a Theme,
    show_bookmarks_bar: bool,
    bookmarks: &'a [Bookmark],
    zoom: f64,
}

struct Tab {
    id: u64,
    title: String,
    url: String,
    loading: bool,
    pinned: bool,
    muted: bool,
    incognito: bool,
    webview: WebView,
}

struct Browser {
    window: Window,
    proxy: EventLoopProxy<UserEvent>,
    web_context: WebContext,
    chrome: WebView,
    tabs: Vec<Tab>,
    tab_index_by_id: HashMap<u64, usize>,
    active_tab_id: u64,
    closed_urls: Vec<String>,
    next_tab_id: u64,
    next_bookmark_id: u64,
    zoom: f64,
    fullscreen: bool,
    should_exit: bool,
    permissions: PermissionManager,
    data: PersistedData,
}

impl Browser {
    fn new(window: Window, proxy: EventLoopProxy<UserEvent>) -> wry::Result<Self> {
        let data = PersistedData::load();
        let permissions = PermissionManager::new(&data.permissions);
        let next_bookmark_id = data.bookmarks.iter().map(|b| b.id).max().unwrap_or(0) + 1;
        let zoom = data.settings.default_zoom.clamp(0.5, 2.5);

        let wv_dir = webview_data_dir();
        let _ = std::fs::create_dir_all(&wv_dir);
        let mut web_context = WebContext::new(Some(wv_dir));

        let chrome_height = Self::chrome_height(data.settings.show_bookmarks_bar);
        let size = window.inner_size().to_logical::<f64>(window.scale_factor());

        let chrome_proxy = proxy.clone();
        let chrome = WebViewBuilder::with_web_context(&mut web_context)
            .with_html(ui::CHROME_HTML)
            .with_bounds(Rect {
                position: LogicalPosition::new(0.0, 0.0).into(),
                size: LogicalSize::new(size.width.max(100.0), chrome_height).into(),
            })
            .with_ipc_handler(move |req| {
                if let Ok(msg) = serde_json::from_str::<IpcMessage>(req.body()) {
                    let _ = chrome_proxy.send_event(UserEvent::Ipc(msg));
                }
            })
            .build_as_child(&window)?;

        let mut browser = Self {
            window,
            proxy,
            web_context,
            chrome,
            tabs: Vec::new(),
            tab_index_by_id: HashMap::new(),
            active_tab_id: 0,
            closed_urls: Vec::new(),
            next_tab_id: 1,
            next_bookmark_id,
            zoom,
            fullscreen: false,
            should_exit: false,
            permissions,
            data,
        };

        let initial_url = std::env::args()
            .skip(1)
            .find(|a| !a.starts_with('-') && !a.trim().is_empty())
            .map(|a| resolve_input(&a, &browser.data.settings.search_engine))
            .unwrap_or_else(|| NEWTAB_URL.to_string());
        browser.create_tab(initial_url, true, false)?;
        Ok(browser)
    }

    fn chrome_height(show_bookmarks_bar: bool) -> f64 {
        if show_bookmarks_bar {
            TAB_AND_TOOLBAR_HEIGHT + BOOKMARKS_BAR_HEIGHT
        } else {
            TAB_AND_TOOLBAR_HEIGHT
        }
    }

    fn layout_webviews(&self) {
        let scale = self.window.scale_factor();
        let size = self.window.inner_size().to_logical::<f64>(scale);
        let w = size.width.max(100.0);
        let h = size.height.max(120.0);
        let ch = if self.fullscreen {
            0.0
        } else {
            Self::chrome_height(self.data.settings.show_bookmarks_bar)
        };

        let _ = self.chrome.set_visible(!self.fullscreen);
        if !self.fullscreen {
            let _ = self.chrome.set_bounds(Rect {
                position: LogicalPosition::new(0.0, 0.0).into(),
                size: LogicalSize::new(w, ch).into(),
            });
        }

        let content_rect = Rect {
            position: LogicalPosition::new(0.0, ch).into(),
            size: LogicalSize::new(w, (h - ch).max(1.0)).into(),
        };

        for tab in &self.tabs {
            let _ = tab.webview.set_bounds(content_rect);
            let _ = tab.webview.set_visible(tab.id == self.active_tab_id);
        }
    }

    fn rebuild_tab_index(&mut self) {
        self.tab_index_by_id.clear();
        for (idx, tab) in self.tabs.iter().enumerate() {
            self.tab_index_by_id.insert(tab.id, idx);
        }
    }

    fn sort_tabs_pinned_first(&mut self) {
        self.tabs.sort_by_key(|t| !t.pinned);
        self.rebuild_tab_index();
    }

    fn build_tab_webview(&mut self, tab_id: u64, url: &str) -> wry::Result<WebView> {
        let scale = self.window.scale_factor();
        let size = self.window.inner_size().to_logical::<f64>(scale);
        let ch = if self.fullscreen {
            0.0
        } else {
            Self::chrome_height(self.data.settings.show_bookmarks_bar)
        };
        let bounds = Rect {
            position: LogicalPosition::new(0.0, ch).into(),
            size: LogicalSize::new(size.width.max(100.0), (size.height - ch).max(1.0)).into(),
        };

        let ipc_proxy = self.proxy.clone();
        let title_proxy = self.proxy.clone();
        let load_proxy = self.proxy.clone();
        let new_win_proxy = self.proxy.clone();

        let internal_html = if is_internal_url(url) {
            Some(self.render_internal_page(url))
        } else {
            None
        };

        let builder = WebViewBuilder::with_web_context(&mut self.web_context)
            .with_bounds(bounds)
            .with_initialization_script(BROWSER_FEATURES_INIT_SCRIPT)
            .with_ipc_handler(move |req| {
                if let Ok(msg) = serde_json::from_str::<IpcMessage>(req.body()) {
                    let _ = ipc_proxy.send_event(UserEvent::Ipc(msg));
                }
            })
            .with_document_title_changed_handler(move |title| {
                let _ = title_proxy.send_event(UserEvent::PageTitleChanged { tab_id, title });
            })
            .with_on_page_load_handler(move |event, url| {
                let finished = matches!(event, PageLoadEvent::Finished);
                let _ = load_proxy.send_event(UserEvent::PageLoadChanged {
                    tab_id,
                    finished,
                    url,
                });
            })
            .with_new_window_req_handler(move |url| {
                let _ = new_win_proxy.send_event(UserEvent::OpenInNewTab(url));
                false
            });

        let webview = if let Some(html) = internal_html {
            builder.with_html(html).build_as_child(&self.window)?
        } else {
            builder.with_url(url).build_as_child(&self.window)?
        };

        self.permissions.attach(&webview, tab_id, self.proxy.clone());
        let _ = webview.zoom(self.zoom);
        Ok(webview)
    }

    fn render_internal_page(&self, url: &str) -> String {
        if let Some(raw_q) = url.strip_prefix(SEARCH_URL_PREFIX) {
            let query = url_decode(raw_q);
            return ui::pages::render_search_everything(
                &self.data.settings,
                &query,
                &self.data.bookmarks,
                &self.data.history,
            );
        }
        match url {
            HISTORY_URL => ui::pages::render_history(&self.data.settings, &self.data.history),
            BOOKMARKS_URL => ui::pages::render_bookmarks(&self.data.settings, &self.data.bookmarks),
            SETTINGS_URL => ui::pages::render_settings(&self.data.settings, &self.data.permissions),
            SHORTCUTS_URL => ui::pages::render_shortcuts(&self.data.settings),
            _ => ui::pages::render_newtab(
                &self.data.settings,
                &self.data.bookmarks,
                &self.data.history,
            ),
        }
    }

    fn create_tab(&mut self, url: String, make_active: bool, incognito: bool) -> wry::Result<()> {
        let id = self.next_tab_id;
        self.next_tab_id += 1;

        let webview = self.build_tab_webview(id, &url)?;
        let title = if is_internal_url(&url) {
            pretty_title_for_internal(&url).to_string()
        } else {
            url.clone()
        };

        let tab = Tab {
            id,
            title,
            url,
            loading: false,
            pinned: false,
            muted: false,
            incognito,
            webview,
        };

        self.tabs.push(tab);
        self.sort_tabs_pinned_first();

        if make_active {
            self.active_tab_id = id;
        }
        self.layout_webviews();
        self.sync_chrome();
        Ok(())
    }

    fn close_tab(&mut self, id: u64) {
        if let Some(&idx) = self.tab_index_by_id.get(&id) {
            let removed = self.tabs.remove(idx);
            if !removed.incognito && !removed.url.is_empty() && removed.url != NEWTAB_URL {
                self.closed_urls.push(removed.url);
                if self.closed_urls.len() > 20 {
                    self.closed_urls.remove(0);
                }
            }
            drop(removed.webview);
            self.rebuild_tab_index();

            if self.tabs.is_empty() {
                let _ = self.create_tab(NEWTAB_URL.to_string(), true, false);
                return;
            }

            if self.active_tab_id == id {
                let next_idx = idx.min(self.tabs.len() - 1);
                self.active_tab_id = self.tabs[next_idx].id;
            }
            self.layout_webviews();
            self.sync_chrome();
        }
    }

    fn close_other_tabs(&mut self, keep_id: u64) {
        let to_close: Vec<u64> = self
            .tabs
            .iter()
            .filter(|t| t.id != keep_id && !t.pinned)
            .map(|t| t.id)
            .collect();
        for id in to_close {
            self.close_tab(id);
        }
        self.switch_tab(keep_id);
    }

    fn switch_tab(&mut self, id: u64) {
        if self.tab_index_by_id.contains_key(&id) {
            self.active_tab_id = id;
            self.layout_webviews();
            self.sync_chrome();
        }
    }

    fn next_tab(&mut self) {
        if self.tabs.len() <= 1 {
            return;
        }
        if let Some(&idx) = self.tab_index_by_id.get(&self.active_tab_id) {
            let next = (idx + 1) % self.tabs.len();
            self.active_tab_id = self.tabs[next].id;
            self.layout_webviews();
            self.sync_chrome();
        }
    }

    fn navigate_active(&mut self, raw_input: &str) {
        let target = resolve_input(raw_input, &self.data.settings.search_engine);
        if let Some(&idx) = self.tab_index_by_id.get(&self.active_tab_id) {
            if is_internal_url(&target) {
                let html = self.render_internal_page(&target);
                let tab = &mut self.tabs[idx];
                tab.url = target.clone();
                tab.title = pretty_title_for_internal(&target).to_string();
                tab.loading = false;
                let _ = tab.webview.load_html(&html);
            } else {
                let tab = &mut self.tabs[idx];
                tab.url = target.clone();
                tab.loading = true;
                let _ = tab.webview.load_url(&target);
            }
            self.sync_chrome();
        }
    }

    fn refresh_open_internal_pages(&mut self) {
        let urls: Vec<(usize, String)> = self
            .tabs
            .iter()
            .enumerate()
            .filter(|(_, t)| is_internal_url(&t.url))
            .map(|(i, t)| (i, t.url.clone()))
            .collect();

        for (idx, url) in urls {
            let html = self.render_internal_page(&url);
            let _ = self.tabs[idx].webview.load_html(&html);
        }
    }

    fn is_bookmarked(&self, url: &str) -> bool {
        self.data.bookmarks.iter().any(|b| b.url == url)
    }

    fn toggle_bookmark_for_active(&mut self) {
        let Some(&idx) = self.tab_index_by_id.get(&self.active_tab_id) else {
            return;
        };
        let url = self.tabs[idx].url.clone();
        let title = self.tabs[idx].title.clone();
        if is_internal_url(&url) {
            return;
        }

        if let Some(pos) = self.data.bookmarks.iter().position(|b| b.url == url) {
            self.data.bookmarks.remove(pos);
        } else {
            let id = self.next_bookmark_id;
            self.next_bookmark_id += 1;
            self.data.bookmarks.push(Bookmark {
                id,
                title: if title.is_empty() { url.clone() } else { title },
                url,
            });
        }
        self.data.save();
        self.refresh_open_internal_pages();
        self.sync_chrome();
    }

    fn record_history(&mut self, title: String, url: String) {
        if url.is_empty() || is_internal_url(&url) || url == "about:blank" || url.starts_with("view-source:") {
            return;
        }
        let display_title = if title.is_empty() { url.clone() } else { title };
        if let Some(last) = self.data.history.last() {
            if last.url == url {
                return;
            }
        }
        self.data.history.push(HistoryEntry {
            title: display_title,
            url,
            visited_at: now_unix(),
        });
        if self.data.history.len() > 500 {
            let drain = self.data.history.len() - 500;
            self.data.history.drain(0..drain);
        }
        self.data.save();
    }

    fn apply_zoom(&mut self, action: &str) {
        match action {
            "in" => self.zoom = (self.zoom + 0.1).min(2.5),
            "out" => self.zoom = (self.zoom - 0.1).max(0.5),
            _ => self.zoom = 1.0,
        }
        for tab in &self.tabs {
            let _ = tab.webview.zoom(self.zoom);
        }
        self.sync_chrome();
    }

    fn duplicate_tab(&mut self, id: u64) {
        if let Some(&idx) = self.tab_index_by_id.get(&id) {
            let url = self.tabs[idx].url.clone();
            let incognito = self.tabs[idx].incognito;
            let _ = self.create_tab(url, true, incognito);
        }
    }

    fn set_fullscreen(&mut self, enable: bool) {
        if self.fullscreen == enable {
            return;
        }
        self.fullscreen = enable;
        if self.fullscreen {
            self.window
                .set_fullscreen(Some(Fullscreen::Borderless(None)));
        } else {
            self.window.set_fullscreen(None);
        }
        self.layout_webviews();
    }

    fn sync_chrome(&self) {
        let tabs: Vec<TabInfo> = self
            .tabs
            .iter()
            .map(|t| TabInfo {
                id: t.id,
                title: t.title.clone(),
                url: t.url.clone(),
                loading: t.loading,
                is_bookmarked: self.is_bookmarked(&t.url),
                pinned: t.pinned,
                muted: t.muted,
                incognito: t.incognito,
            })
            .collect();

        let state = ChromeState {
            tabs,
            active_tab_id: self.active_tab_id,
            theme: &self.data.settings.theme,
            show_bookmarks_bar: self.data.settings.show_bookmarks_bar,
            bookmarks: &self.data.bookmarks,
            zoom: self.zoom,
        };

        if let Ok(json) = serde_json::to_string(&state) {
            let script = format!("window.renderState && window.renderState({json});");
            let _ = self.chrome.evaluate_script(&script);
        }

        if let Some(&idx) = self.tab_index_by_id.get(&self.active_tab_id) {
            let tab = &self.tabs[idx];
            let suffix = if tab.incognito { " [Private] — Aether" } else { " — Aether" };
            self.window.set_title(&format!("{}{suffix}", tab.title));
        }
    }

    fn handle_ipc(&mut self, msg: IpcMessage) {
        match msg {
            IpcMessage::ChromeReady => self.sync_chrome(),
            IpcMessage::NewTab => {
                let _ = self.create_tab(NEWTAB_URL.to_string(), true, false);
                let _ = self.chrome.focus();
                let _ = self
                    .chrome
                    .evaluate_script("window.focusAddressBar && window.focusAddressBar();");
            }
            IpcMessage::NewIncognitoTab => {
                let _ = self.create_tab(NEWTAB_URL.to_string(), true, true);
                let _ = self.chrome.focus();
                let _ = self
                    .chrome
                    .evaluate_script("window.focusAddressBar && window.focusAddressBar();");
            }
            IpcMessage::CloseTab { id } => self.close_tab(id),
            IpcMessage::CloseActiveTab => self.close_tab(self.active_tab_id),
            IpcMessage::CloseOtherTabs { id } => self.close_other_tabs(id),
            IpcMessage::SwitchTab { id } => self.switch_tab(id),
            IpcMessage::SwitchTabIndex { index } => {
                if let Some(tab) = self.tabs.get(index) {
                    let id = tab.id;
                    self.switch_tab(id);
                }
            }
            IpcMessage::NextTab => self.next_tab(),
            IpcMessage::FocusOmnibox => {
                let _ = self.chrome.focus();
                let _ = self
                    .chrome
                    .evaluate_script("window.focusAddressBar && window.focusAddressBar();");
            }
            IpcMessage::ReopenClosedTab => {
                if let Some(url) = self.closed_urls.pop() {
                    let _ = self.create_tab(url, true, false);
                }
            }
            IpcMessage::Navigate { url } => self.navigate_active(&url),
            IpcMessage::OpenInNewTab { url } => {
                let resolved = resolve_input(&url, &self.data.settings.search_engine);
                let incognito = self
                    .tab_index_by_id
                    .get(&self.active_tab_id)
                    .map(|&i| self.tabs[i].incognito)
                    .unwrap_or(false);
                let _ = self.create_tab(resolved, true, incognito);
            }
            IpcMessage::OpenInIncognito { url } => {
                let resolved = resolve_input(&url, &self.data.settings.search_engine);
                let _ = self.create_tab(resolved, true, true);
            }
            IpcMessage::OpenInternal { page } => self.navigate_active(&page),
            IpcMessage::DuplicateTab => self.duplicate_tab(self.active_tab_id),
            IpcMessage::DuplicateTabById { id } => self.duplicate_tab(id),
            IpcMessage::TogglePinTab { id } => {
                if let Some(&idx) = self.tab_index_by_id.get(&id) {
                    self.tabs[idx].pinned = !self.tabs[idx].pinned;
                    self.sort_tabs_pinned_first();
                    self.sync_chrome();
                }
            }
            IpcMessage::ToggleMuteTab { id } => {
                if let Some(&idx) = self.tab_index_by_id.get(&id) {
                    let muted = !self.tabs[idx].muted;
                    self.tabs[idx].muted = muted;
                    let js = format!("window.__aetherSetMuted && window.__aetherSetMuted({muted});");
                    let _ = self.tabs[idx].webview.evaluate_script(&js);
                    self.sync_chrome();
                }
            }
            IpcMessage::ShowTabMenu { id, x } => {
                if let (Some(&target_idx), Some(&active_idx)) = (
                    self.tab_index_by_id.get(&id),
                    self.tab_index_by_id.get(&self.active_tab_id),
                ) {
                    let pinned = self.tabs[target_idx].pinned;
                    let muted = self.tabs[target_idx].muted;
                    let incognito = self.tabs[target_idx].incognito;
                    let js = format!(
                        "window.__aetherShowTabMenu && window.__aetherShowTabMenu({id}, {x}, {pinned}, {muted}, {incognito});"
                    );
                    let _ = self.tabs[active_idx].webview.focus();
                    let _ = self.tabs[active_idx].webview.evaluate_script(&js);
                }
            }
            IpcMessage::FindInPage => {
                if let Some(&idx) = self.tab_index_by_id.get(&self.active_tab_id) {
                    let _ = self.tabs[idx].webview.focus();
                    let _ = self.tabs[idx]
                        .webview
                        .evaluate_script("window.__aetherToggleFind && window.__aetherToggleFind();");
                }
            }
            IpcMessage::ViewSource => {
                if let Some(&idx) = self.tab_index_by_id.get(&self.active_tab_id) {
                    let url = self.tabs[idx].url.clone();
                    if !is_internal_url(&url) && !url.starts_with("view-source:") {
                        let _ = self.create_tab(format!("view-source:{url}"), true, false);
                    }
                }
            }
            IpcMessage::OpenDevTools => {
                if let Some(&idx) = self.tab_index_by_id.get(&self.active_tab_id) {
                    self.tabs[idx].webview.open_devtools();
                }
            }
            IpcMessage::ToggleFullscreen => {
                self.set_fullscreen(!self.fullscreen);
            }
            IpcMessage::Back => {
                if let Some(&idx) = self.tab_index_by_id.get(&self.active_tab_id) {
                    let _ = self.tabs[idx].webview.evaluate_script("history.back();");
                }
            }
            IpcMessage::Forward => {
                if let Some(&idx) = self.tab_index_by_id.get(&self.active_tab_id) {
                    let _ = self.tabs[idx].webview.evaluate_script("history.forward();");
                }
            }
            IpcMessage::Reload => {
                if let Some(&idx) = self.tab_index_by_id.get(&self.active_tab_id) {
                    let url = self.tabs[idx].url.clone();
                    if is_internal_url(&url) {
                        let html = self.render_internal_page(&url);
                        let _ = self.tabs[idx].webview.load_html(&html);
                    } else {
                        let _ = self.tabs[idx].webview.evaluate_script("location.reload();");
                    }
                }
            }
            IpcMessage::Home => {
                let home = self.data.settings.homepage.clone();
                self.navigate_active(&home);
            }
            IpcMessage::ToggleBookmark => self.toggle_bookmark_for_active(),
            IpcMessage::ToggleBookmarksBar => {
                self.data.settings.show_bookmarks_bar = !self.data.settings.show_bookmarks_bar;
                self.data.save();
                self.layout_webviews();
                self.sync_chrome();
            }
            IpcMessage::ToggleTheme => {
                self.data.settings.theme = match self.data.settings.theme {
                    Theme::Dark => Theme::Light,
                    Theme::Light => Theme::Dark,
                };
                self.data.save();
                self.refresh_open_internal_pages();
                self.sync_chrome();
            }
            IpcMessage::Zoom { action } => self.apply_zoom(&action),
            IpcMessage::DragWindow => {
                let _ = self.window.drag_window();
            }
            IpcMessage::MinimizeWindow => {
                self.window.set_minimized(true);
            }
            IpcMessage::ToggleMaximizeWindow => {
                self.window.set_maximized(!self.window.is_maximized());
            }
            IpcMessage::CloseWindow => {
                self.data.save();
                self.should_exit = true;
            }
            IpcMessage::SetAsDefaultBrowser => {
                register_as_default_browser();
            }
            IpcMessage::PermissionResponse {
                request_id,
                allow,
                remember,
            } => {
                if let Some((origin, permission)) = self.permissions.resolve(request_id, allow) {
                    if remember {
                        self.data
                            .permissions
                            .retain(|p| !(p.origin == origin && p.permission == permission));
                        self.data.permissions.push(SitePermission {
                            origin,
                            permission,
                            allow,
                        });
                        self.data.save();
                        self.permissions.sync_saved(&self.data.permissions);
                        self.refresh_open_internal_pages();
                    }
                }
            }
            IpcMessage::DeletePermission { origin, permission } => {
                self.data
                    .permissions
                    .retain(|p| !(p.origin == origin && p.permission == permission));
                self.data.save();
                self.permissions.sync_saved(&self.data.permissions);
                self.refresh_open_internal_pages();
            }
            IpcMessage::ClearPermissions => {
                self.data.permissions.clear();
                self.data.save();
                self.permissions.sync_saved(&self.data.permissions);
                self.refresh_open_internal_pages();
            }
            IpcMessage::ClearHistory => {
                self.data.history.clear();
                self.data.save();
                self.refresh_open_internal_pages();
            }
            IpcMessage::AddBookmark { title, url } => {
                let resolved = resolve_input(&url, &self.data.settings.search_engine);
                let id = self.next_bookmark_id;
                self.next_bookmark_id += 1;
                self.data.bookmarks.push(Bookmark {
                    id,
                    title,
                    url: resolved,
                });
                self.data.save();
                self.refresh_open_internal_pages();
                self.sync_chrome();
            }
            IpcMessage::DeleteBookmark { id } => {
                self.data.bookmarks.retain(|b| b.id != id);
                self.data.save();
                self.refresh_open_internal_pages();
                self.sync_chrome();
            }
            IpcMessage::UpdateSettings {
                theme,
                search_engine,
                show_bookmarks_bar,
                homepage,
            } => {
                self.data.settings.theme = theme;
                self.data.settings.search_engine = search_engine;
                self.data.settings.show_bookmarks_bar = show_bookmarks_bar;
                self.data.settings.homepage = homepage;
                self.data.save();
                self.layout_webviews();
                self.refresh_open_internal_pages();
                self.sync_chrome();
            }
        }
    }
}

fn register_as_default_browser() {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;

        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let Ok(exe_path) = std::env::current_exe() else {
            return;
        };
        let exe = exe_path.to_string_lossy().to_string();
        let open_cmd = format!("\"{exe}\" \"%1\"");
        let icon_val = format!("\"{exe}\",0");

        let reg_entries: [(&str, Option<&str>, &str); 13] = [
            (
                r"HKCU\Software\Classes\AetherHTML",
                None,
                "Aether Browser HTML Document",
            ),
            (
                r"HKCU\Software\Classes\AetherHTML\DefaultIcon",
                None,
                &icon_val,
            ),
            (
                r"HKCU\Software\Classes\AetherHTML\shell\open\command",
                None,
                &open_cmd,
            ),
            (
                r"HKCU\Software\Clients\StartMenuInternet\AetherBrowser",
                None,
                "Aether Browser",
            ),
            (
                r"HKCU\Software\Clients\StartMenuInternet\AetherBrowser\Capabilities",
                Some("ApplicationName"),
                "Aether Browser",
            ),
            (
                r"HKCU\Software\Clients\StartMenuInternet\AetherBrowser\Capabilities",
                Some("ApplicationDescription"),
                "A fast, clean OLED web browser built in Rust.",
            ),
            (
                r"HKCU\Software\Clients\StartMenuInternet\AetherBrowser\Capabilities\URLAssociations",
                Some("http"),
                "AetherHTML",
            ),
            (
                r"HKCU\Software\Clients\StartMenuInternet\AetherBrowser\Capabilities\URLAssociations",
                Some("https"),
                "AetherHTML",
            ),
            (
                r"HKCU\Software\Clients\StartMenuInternet\AetherBrowser\Capabilities\FileAssociations",
                Some(".htm"),
                "AetherHTML",
            ),
            (
                r"HKCU\Software\Clients\StartMenuInternet\AetherBrowser\Capabilities\FileAssociations",
                Some(".html"),
                "AetherHTML",
            ),
            (
                r"HKCU\Software\Clients\StartMenuInternet\AetherBrowser\DefaultIcon",
                None,
                &icon_val,
            ),
            (
                r"HKCU\Software\Clients\StartMenuInternet\AetherBrowser\shell\open\command",
                None,
                &open_cmd,
            ),
            (
                r"HKCU\Software\RegisteredApplications",
                Some("AetherBrowser"),
                r"Software\Clients\StartMenuInternet\AetherBrowser\Capabilities",
            ),
        ];

        for (key, value_name, data) in reg_entries {
            let mut cmd = Command::new("reg");
            cmd.creation_flags(CREATE_NO_WINDOW).args(["add", key]);
            match value_name {
                Some(name) => {
                    cmd.args(["/v", name]);
                }
                None => {
                    cmd.arg("/ve");
                }
            }
            cmd.args(["/t", "REG_SZ", "/d", data, "/f"]);
            let _ = cmd.status();
        }

        let _ = Command::new("cmd")
            .creation_flags(CREATE_NO_WINDOW)
            .args(["/C", "start", "ms-settings:defaultapps"])
            .spawn();
    }
}

fn main() -> wry::Result<()> {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("Aether")
        .with_decorations(false)
        .with_inner_size(LogicalSize::new(1280.0, 820.0))
        .with_min_inner_size(LogicalSize::new(640.0, 420.0))
        .build(&event_loop)
        .expect("Failed to create window");

    let mut browser = Browser::new(window, proxy)?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                browser.data.save();
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. },
                ..
            } => {
                browser.layout_webviews();
            }
            Event::UserEvent(user_event) => match user_event {
                UserEvent::Ipc(msg) => {
                    browser.handle_ipc(msg);
                    if browser.should_exit {
                        *control_flow = ControlFlow::Exit;
                    }
                }
                UserEvent::PageTitleChanged { tab_id, title } => {
                    if let Some(&idx) = browser.tab_index_by_id.get(&tab_id) {
                        if !is_internal_url(&browser.tabs[idx].url) && !title.is_empty() {
                            browser.tabs[idx].title = title;
                            browser.sync_chrome();
                        }
                    }
                }
                UserEvent::PageLoadChanged {
                    tab_id,
                    finished,
                    url,
                } => {
                    if let Some(&idx) = browser.tab_index_by_id.get(&tab_id) {
                        let tab_url = browser.tabs[idx].url.clone();
                        let muted = browser.tabs[idx].muted;
                        let incognito = browser.tabs[idx].incognito;
                        if !is_internal_url(&tab_url) {
                            browser.tabs[idx].loading = !finished;
                            if !url.is_empty() && !url.starts_with("data:") && url != "about:blank" {
                                browser.tabs[idx].url = url.clone();
                                if finished {
                                    if muted {
                                        let _ = browser.tabs[idx].webview.evaluate_script(
                                            "window.__aetherSetMuted && window.__aetherSetMuted(true);",
                                        );
                                    }
                                    if !incognito {
                                        let title = browser.tabs[idx].title.clone();
                                        browser.record_history(title, url);
                                    }
                                }
                            }
                            browser.sync_chrome();
                        }
                    }
                }
                UserEvent::OpenInNewTab(url) => {
                    let _ = browser.create_tab(url, true, false);
                }
                UserEvent::SetFullscreen(enable) => {
                    browser.set_fullscreen(enable);
                }
                UserEvent::PermissionPrompt {
                    tab_id,
                    request_id,
                    origin,
                    permission,
                } => {
                    if let Some(&idx) = browser.tab_index_by_id.get(&tab_id) {
                        if let (Ok(origin_json), Ok(perm_json)) = (
                            serde_json::to_string(&origin),
                            serde_json::to_string(&permission),
                        ) {
                            let js = format!(
                                "window.__aetherShowPermission && window.__aetherShowPermission({request_id}, {origin_json}, {perm_json});"
                            );
                            let _ = browser.tabs[idx].webview.evaluate_script(&js);
                        }
                    }
                }
            },
            _ => {}
        }
    });
}
