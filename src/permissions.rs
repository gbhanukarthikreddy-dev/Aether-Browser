use crate::state::{extract_origin, SitePermission};
use crate::UserEvent;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use tao::event_loop::EventLoopProxy;
use wry::WebView;

#[cfg(target_os = "windows")]
struct PendingPermission {
    origin: String,
    permission: String,
    args: webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2PermissionRequestedEventArgs,
    deferral: webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Deferral,
}

#[derive(Default)]
struct Inner {
    next_id: u64,
    saved: HashMap<(String, String), bool>,
    #[cfg(target_os = "windows")]
    pending: HashMap<u64, PendingPermission>,
}

#[derive(Clone, Default)]
pub struct PermissionManager {
    inner: Rc<RefCell<Inner>>,
}

impl PermissionManager {
    pub fn new(initial: &[SitePermission]) -> Self {
        let mgr = Self::default();
        mgr.sync_saved(initial);
        mgr
    }

    pub fn sync_saved(&self, perms: &[SitePermission]) {
        let mut inner = self.inner.borrow_mut();
        inner.saved.clear();
        for p in perms {
            inner
                .saved
                .insert((p.origin.clone(), p.permission.clone()), p.allow);
        }
    }

    pub fn attach(&self, webview: &WebView, tab_id: u64, proxy: EventLoopProxy<UserEvent>) {
        #[cfg(target_os = "windows")]
        {
            use webview2_com::{
                take_pwstr,
                Microsoft::Web::WebView2::Win32::{
                    COREWEBVIEW2_PERMISSION_KIND, COREWEBVIEW2_PERMISSION_KIND_CAMERA,
                    COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ,
                    COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION,
                    COREWEBVIEW2_PERMISSION_KIND_MICROPHONE,
                    COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS,
                    COREWEBVIEW2_PERMISSION_KIND_OTHER_SENSORS,
                    COREWEBVIEW2_PERMISSION_STATE_ALLOW, COREWEBVIEW2_PERMISSION_STATE_DENY,
                },
                PermissionRequestedEventHandler,
                ContainsFullScreenElementChangedEventHandler,
            };
            use windows::core::PWSTR;
            use windows::Win32::Foundation::BOOL;
            use wry::WebViewExtWindows;

            let controller = webview.controller();
            let Ok(core) = (unsafe { controller.CoreWebView2() }) else {
                return;
            };

            let fs_proxy = proxy.clone();
            let mut fs_token = Default::default();
            let fs_handler = ContainsFullScreenElementChangedEventHandler::create(Box::new(
                move |sender, _args| {
                    if let Some(core) = sender {
                        let mut is_fs = BOOL::default();
                        if unsafe { core.ContainsFullScreenElement(&mut is_fs) }.is_ok() {
                            let _ = fs_proxy.send_event(UserEvent::SetFullscreen(is_fs.as_bool()));
                        }
                    }
                    Ok(())
                },
            ));
            unsafe {
                let _ = core.add_ContainsFullScreenElementChanged(&fs_handler, &mut fs_token);
            }

            let inner_rc = self.inner.clone();
            let mut token = Default::default();
            let handler = PermissionRequestedEventHandler::create(Box::new(move |_sender, args| {
                let Some(args) = args else {
                    return Ok(());
                };

                let mut uri_ptr = PWSTR::null();
                unsafe {
                    args.Uri(&mut uri_ptr)?;
                }
                let uri = take_pwstr(uri_ptr);
                let origin = extract_origin(&uri);

                let mut kind = COREWEBVIEW2_PERMISSION_KIND::default();
                unsafe {
                    args.PermissionKind(&mut kind)?;
                }
                let permission = match kind {
                    k if k == COREWEBVIEW2_PERMISSION_KIND_CAMERA => "Camera",
                    k if k == COREWEBVIEW2_PERMISSION_KIND_MICROPHONE => "Microphone",
                    k if k == COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION => "Location",
                    k if k == COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS => "Notifications",
                    k if k == COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ => "Clipboard",
                    k if k == COREWEBVIEW2_PERMISSION_KIND_OTHER_SENSORS => "Sensors",
                    _ => "Device Access",
                }
                .to_string();

                let existing = {
                    let inner = inner_rc.borrow();
                    inner.saved.get(&(origin.clone(), permission.clone())).copied()
                };

                if let Some(allow) = existing {
                    let state = if allow {
                        COREWEBVIEW2_PERMISSION_STATE_ALLOW
                    } else {
                        COREWEBVIEW2_PERMISSION_STATE_DENY
                    };
                    unsafe {
                        let _ = args.SetState(state);
                    }
                    return Ok(());
                }

                let deferral = unsafe { args.GetDeferral()? };
                let request_id = {
                    let mut inner = inner_rc.borrow_mut();
                    inner.next_id += 1;
                    let id = inner.next_id;
                    inner.pending.insert(
                        id,
                        PendingPermission {
                            origin: origin.clone(),
                            permission: permission.clone(),
                            args: args.clone(),
                            deferral,
                        },
                    );
                    id
                };

                let _ = proxy.send_event(UserEvent::PermissionPrompt {
                    tab_id,
                    request_id,
                    origin,
                    permission,
                });

                Ok(())
            }));

            unsafe {
                let _ = core.add_PermissionRequested(&handler, &mut token);
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (webview, tab_id, proxy);
        }
    }

    pub fn resolve(&self, request_id: u64, allow: bool) -> Option<(String, String)> {
        #[cfg(target_os = "windows")]
        {
            use webview2_com::Microsoft::Web::WebView2::Win32::{
                COREWEBVIEW2_PERMISSION_STATE_ALLOW, COREWEBVIEW2_PERMISSION_STATE_DENY,
            };

            let pending = self.inner.borrow_mut().pending.remove(&request_id)?;
            let state = if allow {
                COREWEBVIEW2_PERMISSION_STATE_ALLOW
            } else {
                COREWEBVIEW2_PERMISSION_STATE_DENY
            };
            unsafe {
                let _ = pending.args.SetState(state);
                let _ = pending.deferral.Complete();
            }
            Some((pending.origin, pending.permission))
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (request_id, allow);
            None
        }
    }
}
