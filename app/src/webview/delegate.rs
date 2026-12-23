// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: MIT

#[cfg(not(target_os = "android"))]
use slint::winit_030::WinitWindowAccessor;
use slint::{ComponentHandle, Model};
use std::{cell::Cell, rc::Rc};

use crate::{MyApp, WebviewLogic, webview::SlintServoAdapter};
use servo::{NavigationRequest, WebView, WebViewDelegate};

/// Servo delegate for handling browser engine callbacks.
///
/// `AppDelegate` implements Servo's `WebViewDelegate` trait to receive notifications
/// about rendering events. It acts as a bridge, forwarding Servo's frame updates to
/// the Slint UI for display.
///
/// # Responsibilities
///
/// - Receives frame-ready notifications from Servo
/// - Triggers frame painting in Servo
/// - Updates the Slint UI with the latest rendered content
///
/// # Lifecycle
///
/// The delegate holds a weak reference to the Slint app to avoid circular references.
/// If the app is dropped, frame updates are silently ignored.
pub struct AppDelegate {
    /// Weak reference to the Slint application
    app: slint::Weak<MyApp>,
    /// Reference to the Slint-Servo adapter for state access
    adapter: Rc<SlintServoAdapter>,
    metrics_pending: Rc<Cell<bool>>,
}

impl AppDelegate {
    /// Creates a new delegate instance.
    ///
    /// # Arguments
    ///
    /// * `app` - Weak reference to the Slint application
    /// * `adapter` - Reference to the Slint-Servo adapter
    pub fn new(app: &MyApp, adapter: Rc<SlintServoAdapter>) -> Self {
        Self {
            app: app.as_weak(),
            adapter,
            metrics_pending: Rc::new(Cell::new(false)),
        }
    }
}

impl WebViewDelegate for AppDelegate {
    /// Called by Servo when a new frame is ready to be displayed.
    /// Triggers painting and updates the Slint UI with the new frame.
    fn notify_new_frame_ready(&self, webview: WebView) {
        webview.paint();
        if let Some(app) = self.app.upgrade() {
            self.adapter.update_web_content_with_latest_frame(&app);
        }
        if self.metrics_pending.replace(true) {
            return;
        }
        let pending = self.metrics_pending.clone();
        let app = self.app.clone();
        webview.evaluate_javascript(
            "(()=>{const e=document.scrollingElement||document.documentElement;if(!e)return '';const h=window.__feohHeadings||[...document.querySelectorAll('h1[id],h2[id],h3[id],h4[id],h5[id],h6[id]')].filter(x=>x.textContent.trim()&&x.getClientRects().length);if(document.readyState==='complete')window.__feohHeadings=h;let lo=0,hi=h.length;while(lo<hi){const mid=(lo+hi)>>1;if(h[mid].getBoundingClientRect().top<=24)lo=mid+1;else hi=mid}let i=Math.max(0,lo-1);if(h.length&&e.scrollHeight>innerHeight+1&&window.scrollY+innerHeight>=e.scrollHeight-2)i=h.length-1;let horizontal=window.__feohHorizontalScroller||e;if(horizontal!==e){const r=horizontal.getBoundingClientRect();if(!horizontal.isConnected||r.bottom<=0||r.top>=innerHeight||horizontal.scrollWidth<=horizontal.clientWidth)horizontal=e}if(horizontal===e&&e.scrollWidth<=innerWidth){horizontal=[...document.querySelectorAll('pre,table')].find(x=>{const r=x.getBoundingClientRect();return r.bottom>0&&r.top<innerHeight&&x.scrollWidth>x.clientWidth})||e}window.__feohHorizontalScroller=horizontal;return JSON.stringify({x:horizontal===e?window.scrollX:horizontal.scrollLeft,y:window.scrollY,width:horizontal.scrollWidth,height:e.scrollHeight,pageWidth:horizontal===e?window.innerWidth:horizontal.clientWidth,pageHeight:window.innerHeight,id:h.length?h[i].id:''})})()",
            move |result| {
                pending.set(false);
                let (Some(app), Ok(servo::JSValue::String(value))) = (app.upgrade(), result) else { return; };
                let Ok(data) = serde_json::from_str::<serde_json::Value>(&value) else { return; };
                let ui = app.global::<WebviewLogic>();
                let number = |key: &str| data[key].as_f64().unwrap_or(0.0) as f32;
                ui.set_scroll_x(number("x"));
                ui.set_scroll_y(number("y"));
                ui.set_scroll_width(number("width").max(1.0));
                ui.set_scroll_height(number("height").max(1.0));
                ui.set_page_width(number("pageWidth").max(1.0));
                ui.set_page_height(number("pageHeight").max(1.0));
                let id = data["id"].as_str().unwrap_or("");
                if ui.get_active_heading_id().as_str() != id {
                    let headings = ui.get_headings();
                    if let Some(index) = (0..headings.row_count()).find(|&index| {
                        headings.row_data(index).is_some_and(|heading| heading.id.as_str() == id)
                    }) {
                        ui.set_active_heading_id(id.into());
                        ui.set_active_heading_index(index as i32);
                    }
                }
            },
        );
    }

    fn notify_cursor_changed(&self, _webview: WebView, cursor: servo::Cursor) {
        if let Some(app) = self.app.upgrade() {
            app.global::<WebviewLogic>().set_cursor_kind(match cursor {
                servo::Cursor::Pointer => 1,
                servo::Cursor::Text | servo::Cursor::VerticalText => 2,
                _ => 0,
            });
            // Servo reports this asynchronously, after Slint handled the
            // pointer event. Update the native cursor immediately as well.
            #[cfg(not(target_os = "android"))]
            if app.global::<WebviewLogic>().get_webview_hover() {
                let _ = app.window().with_winit_window(|window| {
                    window.set_cursor(match cursor {
                        servo::Cursor::Pointer => winit::window::CursorIcon::Pointer,
                        servo::Cursor::Text | servo::Cursor::VerticalText => {
                            winit::window::CursorIcon::Text
                        }
                        _ => winit::window::CursorIcon::Default,
                    });
                });
            }
        }
    }

    fn notify_url_changed(&self, _webview: WebView, url: url::Url) {
        if let Some(app) = self.app.upgrade() {
            app.global::<WebviewLogic>()
                .set_current_url(url.to_string().into());
        }
    }

    fn request_navigation(&self, _webview: WebView, request: NavigationRequest) {
        if request.url.scheme() == "file" {
            request.allow();
        } else {
            let _ = open::that(request.url.as_str());
            request.deny();
        }
    }
}
