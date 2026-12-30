/// Injected into every tab webview to provide Chrome-like right-click context
/// menus, a floating Find in Page bar, tab context menus, audio muting, and
/// global keyboard shortcuts. Styled in the borderless rounded OLED UI.
pub const BROWSER_FEATURES_INIT_SCRIPT: &str = r##"
(function() {
  if (window.__aetherFeaturesInstalled) return;
  window.__aetherFeaturesInstalled = true;

  function post(payload) {
    if (window.ipc && typeof window.ipc.postMessage === "function") {
      window.ipc.postMessage(JSON.stringify(payload));
    }
  }

  function ensureStyles() {
    if (document.getElementById("__aether-injected-style")) return;
    const style = document.createElement("style");
    style.id = "__aether-injected-style";
    style.textContent = `
      .__aether-menu {
        position: fixed;
        z-index: 2147483647;
        min-width: 224px;
        max-width: 290px;
        padding: 6px;
        border-radius: 16px;
        background: #0d0d0d;
        color: #f3f3f3;
        font-family: "Inter", "Segoe UI", system-ui, -apple-system, sans-serif;
        font-size: 12.5px;
        line-height: 1.3;
        user-select: none;
        box-sizing: border-box;
        border: 1px solid #1f1f1f;
        opacity: 0;
        transform: translateY(-4px) scale(0.96);
        transform-origin: top left;
        will-change: transform, opacity;
        transition: opacity 0.16s cubic-bezier(0.22, 1, 0.36, 1), transform 0.18s cubic-bezier(0.22, 1, 0.36, 1);
      }
      .__aether-menu.open {
        opacity: 1;
        transform: translateY(0) scale(1);
      }
      .__aether-menu * { box-sizing: border-box; }
      .__aether-menu-item {
        width: 100%;
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 14px;
        padding: 8px 12px;
        border: none;
        border-radius: 9999px;
        background: transparent;
        color: #f3f3f3;
        font-family: inherit;
        font-size: 12.5px;
        text-align: left;
        cursor: pointer;
        transition: background 0.14s cubic-bezier(0.22, 1, 0.36, 1), transform 0.12s cubic-bezier(0.22, 1, 0.36, 1);
      }
      .__aether-menu-item:hover {
        background: #1f1f1f;
      }
      .__aether-menu-item:active {
        transform: scale(0.97);
      }
      .__aether-menu-item.danger {
        color: #e5484d;
      }
      .__aether-menu-item:disabled {
        opacity: 0.4;
        cursor: default;
      }
      .__aether-menu-item:disabled:hover {
        background: transparent;
      }
      .__aether-menu-label {
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
      }
      .__aether-menu-key {
        font-size: 11px;
        color: #777777;
        flex-shrink: 0;
      }
      .__aether-menu-sep {
        height: 1px;
        margin: 5px 10px;
        background: #1c1c1c;
      }
      .__aether-find {
        position: fixed;
        top: 12px;
        right: 16px;
        z-index: 2147483647;
        display: flex;
        align-items: center;
        gap: 4px;
        padding: 5px 6px 5px 14px;
        border-radius: 9999px;
        background: #0d0d0d;
        border: 1px solid #1f1f1f;
        color: #f3f3f3;
        font-family: "Inter", "Segoe UI", system-ui, -apple-system, sans-serif;
        font-size: 12.5px;
        opacity: 0;
        transform: translateY(-10px) scale(0.96);
        will-change: transform, opacity;
        transition: opacity 0.18s cubic-bezier(0.22, 1, 0.36, 1), transform 0.22s cubic-bezier(0.22, 1, 0.36, 1);
      }
      .__aether-find.open {
        opacity: 1;
        transform: translateY(0) scale(1);
      }
      .__aether-find input {
        width: 190px;
        border: none;
        outline: none;
        background: transparent;
        color: #f3f3f3;
        font-family: inherit;
        font-size: 12.5px;
      }
      .__aether-find input::placeholder { color: #666666; }
      .__aether-find-btn {
        width: 24px;
        height: 24px;
        border: none;
        border-radius: 9999px;
        background: transparent;
        color: #b0b0b0;
        display: grid;
        place-items: center;
        cursor: pointer;
        font-size: 12px;
      }
      .__aether-find-btn:hover {
        background: #1f1f1f;
        color: #f3f3f3;
      }
      .__aether-perm {
        position: fixed;
        top: 14px;
        left: 16px;
        z-index: 2147483647;
        width: 320px;
        max-width: calc(100vw - 32px);
        padding: 16px;
        border-radius: 18px;
        background: #0d0d0d;
        color: #f3f3f3;
        border: 1px solid #1f1f1f;
        font-family: "Inter", "Segoe UI", system-ui, -apple-system, sans-serif;
        font-size: 13px;
        line-height: 1.4;
        opacity: 0;
        transform: translateY(-8px) scale(0.96);
        will-change: transform, opacity;
        transition: opacity 0.2s cubic-bezier(0.22, 1, 0.36, 1), transform 0.22s cubic-bezier(0.22, 1, 0.36, 1);
      }
      .__aether-perm.open {
        opacity: 1;
        transform: translateY(0) scale(1);
      }
      .__aether-perm * { box-sizing: border-box; }
      .__aether-perm-title {
        font-size: 12px;
        font-weight: 600;
        text-transform: uppercase;
        letter-spacing: 0.06em;
        color: #8e8e8e;
        margin-bottom: 6px;
      }
      .__aether-perm-body {
        font-size: 13.5px;
        color: #f3f3f3;
        margin-bottom: 12px;
        word-break: break-word;
      }
      .__aether-perm-origin {
        font-weight: 600;
      }
      .__aether-perm-check {
        display: flex;
        align-items: center;
        gap: 8px;
        font-size: 12px;
        color: #a0a0a0;
        margin-bottom: 14px;
        cursor: pointer;
        user-select: none;
      }
      .__aether-perm-check input {
        width: 14px;
        height: 14px;
        accent-color: #f3f3f3;
        cursor: pointer;
      }
      .__aether-perm-actions {
        display: flex;
        justify-content: flex-end;
        gap: 8px;
      }
      .__aether-perm-btn {
        border: none;
        border-radius: 9999px;
        padding: 7px 16px;
        font-family: inherit;
        font-size: 12.5px;
        font-weight: 500;
        cursor: pointer;
        background: #1c1c1c;
        color: #f3f3f3;
        transition: background 0.14s, transform 0.12s;
      }
      .__aether-perm-btn:hover { background: #292929; }
      .__aether-perm-btn:active { transform: scale(0.95); }
      .__aether-perm-btn.allow {
        background: #f3f3f3;
        color: #000000;
      }
      .__aether-perm-btn.allow:hover { opacity: 0.88; }
    `;
    (document.head || document.documentElement).appendChild(style);
  }

  let activeMenu = null;
  function closeMenu() {
    if (activeMenu) {
      activeMenu.remove();
      activeMenu = null;
    }
  }

  function addItem(menu, label, key, onClick, opts) {
    opts = opts || {};
    const btn = document.createElement("button");
    btn.className = "__aether-menu-item" + (opts.danger ? " danger" : "");
    btn.type = "button";
    if (opts.disabled) btn.disabled = true;

    const lbl = document.createElement("span");
    lbl.className = "__aether-menu-label";
    lbl.textContent = label;
    btn.appendChild(lbl);

    if (key) {
      const k = document.createElement("span");
      k.className = "__aether-menu-key";
      k.textContent = key;
      btn.appendChild(k);
    }

    btn.addEventListener("click", function(ev) {
      ev.stopPropagation();
      closeMenu();
      onClick();
    });
    menu.appendChild(btn);
  }

  function addSep(menu) {
    const sep = document.createElement("div");
    sep.className = "__aether-menu-sep";
    menu.appendChild(sep);
  }

  function mountMenu(menu, x, y) {
    closeMenu();
    menu.style.left = "0px";
    menu.style.top = "0px";
    document.documentElement.appendChild(menu);
    const rect = menu.getBoundingClientRect();
    const maxX = Math.max(8, window.innerWidth - rect.width - 8);
    const maxY = Math.max(8, window.innerHeight - rect.height - 8);
    menu.style.left = Math.min(Math.max(8, x), maxX) + "px";
    menu.style.top = Math.min(Math.max(8, y), maxY) + "px";
    activeMenu = menu;
    requestAnimationFrame(function() {
      requestAnimationFrame(function() {
        menu.classList.add("open");
      });
    });
  }

  function copyText(text) {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).catch(function() { fallbackCopy(text); });
    } else {
      fallbackCopy(text);
    }
  }

  function fallbackCopy(text) {
    const ta = document.createElement("textarea");
    ta.value = text;
    ta.style.position = "fixed";
    ta.style.opacity = "0";
    document.body.appendChild(ta);
    ta.select();
    try { document.execCommand("copy"); } catch (_) {}
    ta.remove();
  }

  // ── Page Right-Click Context Menu ───────────────────────────────────────
  document.addEventListener("contextmenu", function(e) {
    // Allow native menu when Shift is held
    if (e.shiftKey) return;
    e.preventDefault();
    ensureStyles();

    const menu = document.createElement("div");
    menu.className = "__aether-menu";

    const link = e.target && e.target.closest ? e.target.closest("a[href]") : null;
    const img = e.target && e.target.closest ? e.target.closest("img[src]") : null;
    const selection = (window.getSelection ? window.getSelection().toString() : "").trim();
    const isInput = e.target && (
      e.target.tagName === "INPUT" ||
      e.target.tagName === "TEXTAREA" ||
      e.target.isContentEditable
    );

    if (link && link.href) {
      const href = link.href;
      addItem(menu, "Open link in new tab", "", function() {
        post({ type: "open_in_new_tab", url: href });
      });
      addItem(menu, "Open in private tab", "", function() {
        post({ type: "open_in_incognito", url: href });
      });
      addItem(menu, "Copy link address", "", function() {
        copyText(href);
      });
      addSep(menu);
    }

    if (img && img.src) {
      const src = img.src;
      addItem(menu, "Open image in new tab", "", function() {
        post({ type: "open_in_new_tab", url: src });
      });
      addItem(menu, "Copy image address", "", function() {
        copyText(src);
      });
      addSep(menu);
    }

    if (selection) {
      const preview = selection.length > 18 ? selection.slice(0, 18) + "..." : selection;
      addItem(menu, "Copy", "Ctrl+C", function() {
        copyText(selection);
      });
      addItem(menu, 'Search "' + preview + '"', "", function() {
        post({ type: "open_in_new_tab", url: selection });
      });
      addItem(menu, "Search Everything", "", function() {
        post({ type: "open_in_new_tab", url: "? " + selection });
      });
      addSep(menu);
    } else if (isInput) {
      addItem(menu, "Cut", "Ctrl+X", function() { try { document.execCommand("cut"); } catch (_) {} });
      addItem(menu, "Copy", "Ctrl+C", function() { try { document.execCommand("copy"); } catch (_) {} });
      addItem(menu, "Paste", "Ctrl+V", function() {
        if (navigator.clipboard && navigator.clipboard.readText) {
          navigator.clipboard.readText().then(function(txt) {
            try { document.execCommand("insertText", false, txt); } catch (_) {}
          }).catch(function() {});
        } else {
          try { document.execCommand("paste"); } catch (_) {}
        }
      });
      addItem(menu, "Select all", "Ctrl+A", function() {
        if (typeof e.target.select === "function") e.target.select();
      });
      addSep(menu);
    }

    addItem(menu, "Back", "Alt+←", function() { post({ type: "back" }); });
    addItem(menu, "Forward", "Alt+→", function() { post({ type: "forward" }); });
    addItem(menu, "Reload", "Ctrl+R", function() { post({ type: "reload" }); });
    addSep(menu);

    addItem(menu, "Bookmark page", "Ctrl+D", function() { post({ type: "toggle_bookmark" }); });
    addItem(menu, "Duplicate tab", "", function() { post({ type: "duplicate_tab" }); });
    addItem(menu, "Find in page", "Ctrl+F", function() { window.__aetherToggleFind(); });
    addItem(menu, "Copy page URL", "", function() { copyText(location.href); });
    addSep(menu);

    addItem(menu, "Print...", "Ctrl+P", function() { window.print(); });
    addItem(menu, "View page source", "Ctrl+U", function() { post({ type: "view_source" }); });
    addItem(menu, "Inspect", "F12", function() { post({ type: "open_dev_tools" }); });

    mountMenu(menu, e.clientX, e.clientY);
  }, true);

  document.addEventListener("mousedown", function(e) {
    if (activeMenu && !activeMenu.contains(e.target)) closeMenu();
  }, true);
  window.addEventListener("scroll", closeMenu, true);
  window.addEventListener("blur", closeMenu);

  // ── Tab Right-Click Menu (rendered inside active content webview) ───────
  window.__aetherShowTabMenu = function(tabId, x, pinned, muted, incognito) {
    ensureStyles();
    const menu = document.createElement("div");
    menu.className = "__aether-menu";

    addItem(menu, "New tab", "Ctrl+T", function() { post({ type: "new_tab" }); });
    addItem(menu, "New private tab", "Ctrl+Shift+N", function() { post({ type: "new_incognito_tab" }); });
    addSep(menu);
    addItem(menu, "Duplicate tab", "", function() { post({ type: "duplicate_tab_by_id", id: tabId }); });
    addItem(menu, pinned ? "Unpin tab" : "Pin tab", "", function() { post({ type: "toggle_pin_tab", id: tabId }); });
    addItem(menu, muted ? "Unmute tab" : "Mute tab", "", function() { post({ type: "toggle_mute_tab", id: tabId }); });
    addItem(menu, "Reload tab", "Ctrl+R", function() { post({ type: "reload" }); });
    addSep(menu);
    addItem(menu, "Close other tabs", "", function() { post({ type: "close_other_tabs", id: tabId }); });
    addItem(menu, "Close tab", "Ctrl+W", function() { post({ type: "close_tab", id: tabId }); }, { danger: true });

    mountMenu(menu, x, 6);
  };

  // ── Audio Mute Helper ───────────────────────────────────────────────────
  window.__aetherSetMuted = function(muted) {
    window.__aetherMuted = !!muted;
    document.querySelectorAll("audio, video").forEach(function(el) {
      el.muted = !!muted;
    });
  };

  // ── Site Permission Prompt ──────────────────────────────────────────────
  let permCard = null;
  window.__aetherShowPermission = function(requestId, origin, permission) {
    ensureStyles();
    if (permCard) {
      permCard.remove();
      permCard = null;
    }

    const card = document.createElement("div");
    card.className = "__aether-perm";

    const title = document.createElement("div");
    title.className = "__aether-perm-title";
    title.textContent = "Permission Request";

    const body = document.createElement("div");
    body.className = "__aether-perm-body";
    const originSpan = document.createElement("span");
    originSpan.className = "__aether-perm-origin";
    originSpan.textContent = origin;
    body.appendChild(originSpan);
    body.appendChild(document.createTextNode(" wants to use " + permission + "."));

    const checkLabel = document.createElement("label");
    checkLabel.className = "__aether-perm-check";
    const checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.checked = true;
    checkLabel.appendChild(checkbox);
    checkLabel.appendChild(document.createTextNode("Remember for this site"));

    const actions = document.createElement("div");
    actions.className = "__aether-perm-actions";

    function respond(allow) {
      const remember = !!checkbox.checked;
      card.classList.remove("open");
      setTimeout(function() { card.remove(); }, 180);
      if (permCard === card) permCard = null;
      post({
        type: "permission_response",
        request_id: requestId,
        allow: !!allow,
        remember: remember
      });
    }

    const blockBtn = document.createElement("button");
    blockBtn.className = "__aether-perm-btn";
    blockBtn.type = "button";
    blockBtn.textContent = "Block";
    blockBtn.onclick = function() { respond(false); };

    const allowBtn = document.createElement("button");
    allowBtn.className = "__aether-perm-btn allow";
    allowBtn.type = "button";
    allowBtn.textContent = "Allow";
    allowBtn.onclick = function() { respond(true); };

    actions.appendChild(blockBtn);
    actions.appendChild(allowBtn);

    card.appendChild(title);
    card.appendChild(body);
    card.appendChild(checkLabel);
    card.appendChild(actions);

    document.documentElement.appendChild(card);
    permCard = card;
    requestAnimationFrame(function() {
      requestAnimationFrame(function() {
        card.classList.add("open");
      });
    });
  };

  // ── Find in Page Floating Pill ──────────────────────────────────────────
  let findBar = null;
  window.__aetherToggleFind = function() {
    ensureStyles();
    if (findBar) {
      const input = findBar.querySelector("input");
      if (input) { input.focus(); input.select(); }
      return;
    }
    findBar = document.createElement("div");
    findBar.className = "__aether-find";

    const input = document.createElement("input");
    input.type = "text";
    input.placeholder = "Find in page...";

    const prev = document.createElement("button");
    prev.className = "__aether-find-btn";
    prev.title = "Previous (Shift+Enter)";
    prev.textContent = "↑";

    const next = document.createElement("button");
    next.className = "__aether-find-btn";
    next.title = "Next (Enter)";
    next.textContent = "↓";

    const close = document.createElement("button");
    close.className = "__aether-find-btn";
    close.title = "Close (Esc)";
    close.textContent = "×";

    function runFind(backwards) {
      const q = input.value;
      if (!q) return;
      if (typeof window.find === "function") {
        window.find(q, false, !!backwards, true, false, false, false);
      }
    }

    input.addEventListener("input", function() { runFind(false); });
    input.addEventListener("keydown", function(e) {
      if (e.key === "Enter") {
        e.preventDefault();
        runFind(e.shiftKey);
      } else if (e.key === "Escape") {
        e.preventDefault();
        if (findBar) { findBar.remove(); findBar = null; }
      }
    });
    prev.onclick = function() { runFind(true); };
    next.onclick = function() { runFind(false); };
    close.onclick = function() { if (findBar) { findBar.remove(); findBar = null; } };

    findBar.appendChild(input);
    findBar.appendChild(prev);
    findBar.appendChild(next);
    findBar.appendChild(close);
    document.documentElement.appendChild(findBar);
    requestAnimationFrame(function() {
      requestAnimationFrame(function() {
        if (findBar) findBar.classList.add("open");
      });
    });
    input.focus();
  };

  // ── Global Keyboard Shortcuts ───────────────────────────────────────────
  window.addEventListener("keydown", function(e) {
    if (e.key === "Escape") {
      closeMenu();
      if (findBar && !findBar.contains(document.activeElement)) {
        findBar.remove();
        findBar = null;
      }
    }
    const ctrl = e.ctrlKey || e.metaKey;
    const key = (e.key || "").toLowerCase();
    if (ctrl && key === "t" && !e.shiftKey) {
      e.preventDefault(); post({ type: "new_tab" });
    } else if (ctrl && e.shiftKey && key === "n") {
      e.preventDefault(); post({ type: "new_incognito_tab" });
    } else if (ctrl && key === "w") {
      e.preventDefault(); post({ type: "close_active_tab" });
    } else if (ctrl && e.shiftKey && key === "t") {
      e.preventDefault(); post({ type: "reopen_closed_tab" });
    } else if (ctrl && (key === "l" || (key === "k" && !e.shiftKey))) {
      e.preventDefault(); post({ type: "focus_omnibox" });
    } else if (ctrl && e.shiftKey && key === "k") {
      e.preventDefault(); post({ type: "open_internal", page: "aether://search?q=" });
    } else if (ctrl && key === "/") {
      e.preventDefault(); post({ type: "open_internal", page: "aether://shortcuts" });
    } else if (ctrl && key === "f") {
      e.preventDefault(); window.__aetherToggleFind();
    } else if (ctrl && key === "p") {
      e.preventDefault(); window.print();
    } else if (ctrl && key === "u") {
      e.preventDefault(); post({ type: "view_source" });
    } else if (ctrl && key === "r") {
      e.preventDefault(); post({ type: "reload" });
    } else if (ctrl && key === "d") {
      e.preventDefault(); post({ type: "toggle_bookmark" });
    } else if (ctrl && key === "h") {
      e.preventDefault(); post({ type: "open_internal", page: "aether://history" });
    } else if (ctrl && e.shiftKey && key === "b") {
      e.preventDefault(); post({ type: "toggle_bookmarks_bar" });
    } else if (ctrl && e.key === "Tab") {
      e.preventDefault(); post({ type: "next_tab" });
    } else if (ctrl && e.key >= "1" && e.key <= "9") {
      e.preventDefault(); post({ type: "switch_tab_index", index: Number(e.key) - 1 });
    } else if (ctrl && (e.key === "=" || e.key === "+")) {
      e.preventDefault(); post({ type: "zoom", action: "in" });
    } else if (ctrl && e.key === "-") {
      e.preventDefault(); post({ type: "zoom", action: "out" });
    } else if (ctrl && e.key === "0") {
      e.preventDefault(); post({ type: "zoom", action: "reset" });
    } else if (e.altKey && e.key === "ArrowLeft") {
      e.preventDefault(); post({ type: "back" });
    } else if (e.altKey && e.key === "ArrowRight") {
      e.preventDefault(); post({ type: "forward" });
    } else if (e.key === "F11") {
      e.preventDefault(); post({ type: "toggle_fullscreen" });
    } else if (e.key === "F12" || (ctrl && e.shiftKey && key === "i")) {
      e.preventDefault(); post({ type: "open_dev_tools" });
    }
  }, true);
})();
"##;
