// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: MIT

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use winit::dpi::PhysicalSize;

use euclid::{Scale, Size2D};

use slint::ComponentHandle;
#[cfg(not(target_os = "android"))]
use slint::winit_030::WinitWindowAccessor;
use url::Url;

use servo::{DevicePixel, DevicePoint, DeviceVector2D, Scroll, Theme};

use crate::{
    CurrentDocument, MyApp, WebviewLogic, load_document_with_theme, set_recent_files,
    set_toc_headings,
    settings::{Settings, ThemeChoice, TocSide, button_mode_from_index},
    webview::SlintServoAdapter,
};

use super::adapter::upgrade_adapter;
use super::events_utils::{
    convert_input_string_to_servo_url, convert_slint_key_event_to_servo_input_event,
    convert_slint_pointer_event_to_servo_input_event,
};

pub struct WebViewEvents<'a> {
    app: &'a MyApp,
    adapter: Rc<SlintServoAdapter>,
}

impl<'a> WebViewEvents<'a> {
    pub fn install(
        app: &'a MyApp,
        adapter: Rc<SlintServoAdapter>,
        document: Rc<RefCell<CurrentDocument>>,
        settings: Rc<RefCell<Settings>>,
    ) {
        let instance = Self { app, adapter };
        instance.on_url();
        instance.on_theme(document.clone(), settings.clone());
        instance.on_resize();
        instance.on_scroll();
        instance.on_buttons();
        instance.on_pointer();
        instance.on_file_controls(document.clone(), settings.clone());
        instance.on_settings(document, settings);
        instance.on_key_event();
    }

    fn on_url(&self) {
        let adapter_weak = Rc::downgrade(&self.adapter);
        self.app.global::<WebviewLogic>().on_loadUrl(move |url| {
            let adapter = upgrade_adapter(&adapter_weak);
            let webview = adapter.webview();
            let url = convert_input_string_to_servo_url(&url);
            webview.load(url.into_url());
        });
    }

    fn on_theme(&self, document: Rc<RefCell<CurrentDocument>>, settings: Rc<RefCell<Settings>>) {
        let app_weak = self.app.as_weak();
        let adapter_weak = Rc::downgrade(&self.adapter);
        self.app.global::<WebviewLogic>().on_theme(move |_| {
            let Some(app) = app_weak.upgrade() else {
                return;
            };
            let adapter = upgrade_adapter(&adapter_weak);
            refresh_document(&app, &adapter, &document, &settings);
        });
    }

    fn on_settings(&self, document: Rc<RefCell<CurrentDocument>>, settings: Rc<RefCell<Settings>>) {
        let app_weak = self.app.as_weak();
        let adapter_weak = Rc::downgrade(&self.adapter);
        let settings_for_theme = settings.clone();
        let document_for_theme = document.clone();
        self.app
            .global::<WebviewLogic>()
            .on_theme_choice(move |theme_index| {
                let Some(app) = app_weak.upgrade() else {
                    return;
                };
                settings_for_theme.borrow_mut().theme = ThemeChoice::from_index(theme_index);
                save_settings(&settings_for_theme);
                let adapter = upgrade_adapter(&adapter_weak);
                refresh_document(&app, &adapter, &document_for_theme, &settings_for_theme);
            });

        let app_weak = self.app.as_weak();
        let adapter_weak = Rc::downgrade(&self.adapter);
        self.app
            .global::<WebviewLogic>()
            .on_settings_changed(move |visible, side, button_mode| {
                let Some(app) = app_weak.upgrade() else {
                    return;
                };
                {
                    let mut settings = settings.borrow_mut();
                    settings.toc_visible = visible;
                    settings.toc_side = if side == 1 {
                        TocSide::Right
                    } else {
                        TocSide::Left
                    };
                    settings.button_mode = button_mode_from_index(button_mode);
                }
                save_settings(&settings);
                let adapter = upgrade_adapter(&adapter_weak);
                refresh_document(&app, &adapter, &document, &settings);
            });

        let adapter_weak = Rc::downgrade(&self.adapter);
        self.app
            .global::<WebviewLogic>()
            .on_zoom_changed(move |zoom_percent| {
                let adapter = upgrade_adapter(&adapter_weak);
                adapter
                    .webview()
                    .set_page_zoom((zoom_percent as f32 / 100.0).clamp(0.5, 2.0));
            });

        let app_weak = self.app.as_weak();
        let adapter_weak = Rc::downgrade(&self.adapter);
        self.app
            .global::<WebviewLogic>()
            .on_navigate_to_heading(move |id| {
                if let Some(app) = app_weak.upgrade() {
                    app.global::<WebviewLogic>()
                        .set_active_heading_id(id.clone());
                }
                let adapter = upgrade_adapter(&adapter_weak);
                let escaped = id.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "\\r");
                adapter.webview().evaluate_javascript(
                    format!("document.getElementById(\"{escaped}\")?.scrollIntoView({{block:'start',behavior:'smooth'}});"),
                    |_| {},
                );
            });
    }

    fn on_resize(&self) {
        let app_weak = self.app.as_weak();
        let adapter_weak = Rc::downgrade(&self.adapter);
        self.app
            .global::<WebviewLogic>()
            .on_resize(move |width, height| {
                let adapter = upgrade_adapter(&adapter_weak);
                let webview = adapter.webview();

                let scale_factor = app_weak
                    .upgrade()
                    .expect("Failed to upgrade app")
                    .window()
                    .scale_factor();
                let scale = Scale::new(scale_factor);

                webview.set_hidpi_scale_factor(scale);

                let size: Size2D<f32, DevicePixel> = Size2D::new(width, height);
                let physical_size = PhysicalSize::new(size.width as u32, size.height as u32);

                webview.resize(physical_size);
            });
    }

    fn on_scroll(&self) {
        let adapter_weak = Rc::downgrade(&self.adapter);
        self.app.global::<WebviewLogic>().on_scroll(
            move |initial_x, initial_y, delta_x, delta_y| {
                let adapter = upgrade_adapter(&adapter_weak);
                let webview = adapter.webview();

                let point = DevicePoint::new(initial_x, initial_y);
                let moved_by = DeviceVector2D::new(delta_x, delta_y);
                // Invert delta to match Servo's coordinate system
                let servo_delta = -moved_by;

                webview.notify_scroll_event(Scroll::Delta(servo_delta.into()), point.into());
            },
        );
        let adapter_weak = Rc::downgrade(&self.adapter);
        self.app.global::<WebviewLogic>().on_scroll_to(move |horizontal, fraction| {
            let adapter = upgrade_adapter(&adapter_weak);
            let fraction = fraction.clamp(0.0, 1.0);
            let script = if horizontal {
                format!("(()=>{{const e=window.__feohHorizontalScroller||document.documentElement;if(e===document.documentElement)window.scrollTo((e.scrollWidth-innerWidth)*{fraction},window.scrollY);else e.scrollLeft=(e.scrollWidth-e.clientWidth)*{fraction}}})()")
            } else {
                format!("window.scrollTo(window.scrollX,(document.documentElement.scrollHeight-innerHeight)*{fraction})")
            };
            adapter.webview().evaluate_javascript(script, |_| {});
        });
    }

    fn on_buttons(&self) {
        let adapter_weak = Rc::downgrade(&self.adapter);
        self.app.global::<WebviewLogic>().on_back(move || {
            let adapter = upgrade_adapter(&adapter_weak);
            let webview = adapter.webview();
            webview.go_back(1);
        });

        let adapter_weak = Rc::downgrade(&self.adapter);
        self.app.global::<WebviewLogic>().on_forward(move || {
            let adapter = upgrade_adapter(&adapter_weak);
            let webview = adapter.webview();
            webview.go_forward(1);
        });

        let adapter_weak = Rc::downgrade(&self.adapter);
        self.app.global::<WebviewLogic>().on_reload(move || {
            let adapter = upgrade_adapter(&adapter_weak);
            let webview = adapter.webview();
            webview.reload();
        });
    }

    fn on_pointer(&self) {
        let adapter_weak = Rc::downgrade(&self.adapter);
        self.app
            .global::<WebviewLogic>()
            .on_pointer(move |pointer_event, x, y| {
                let adapter = upgrade_adapter(&adapter_weak);
                let webview = adapter.webview();
                let point = DevicePoint::new(x, y);
                let input_event =
                    convert_slint_pointer_event_to_servo_input_event(&pointer_event, point.into());
                webview.notify_input_event(input_event);
            });
    }

    fn on_key_event(&self) {
        let adapter_weak = Rc::downgrade(&self.adapter);
        let app_weak = self.app.as_weak();
        self.app
            .global::<WebviewLogic>()
            .on_key_event(move |event, is_pressed| {
                if let Some(shortcut) = app_shortcut(event.text.as_str(), event.modifiers.control) {
                    if is_pressed && let Some(app) = app_weak.upgrade() {
                        let global = app.global::<WebviewLogic>();
                        match shortcut {
                            AppShortcut::OpenFile => global.invoke_open_file(),
                            AppShortcut::ShowExportMenu => global.set_export_menu_request(
                                global.get_export_menu_request().wrapping_add(1),
                            ),
                        }
                    }
                    return;
                }
                let adapter = upgrade_adapter(&adapter_weak);
                let webview = adapter.webview();
                let input_event = convert_slint_key_event_to_servo_input_event(&event, is_pressed);
                webview.notify_input_event(input_event);
            });
    }

    fn on_file_controls(
        &self,
        document: Rc<RefCell<CurrentDocument>>,
        settings: Rc<RefCell<Settings>>,
    ) {
        let app_weak = self.app.as_weak();
        let adapter_weak = Rc::downgrade(&self.adapter);
        let picker_active = Rc::new(Cell::new(false));
        let picker_active_for_open = picker_active.clone();
        let document_for_open = document.clone();
        let settings_for_open = settings.clone();
        self.app.global::<WebviewLogic>().on_open_file(move || {
            if picker_active_for_open.replace(true) {
                return;
            }
            let app_weak_for_task = app_weak.clone();
            let adapter_weak = adapter_weak.clone();
            let document = document_for_open.clone();
            let settings = settings_for_open.clone();
            let picker_active_for_task = picker_active_for_open.clone();
            let spawn_result = slint::spawn_local(async move {
                let Some(app) = app_weak_for_task.upgrade() else {
                    picker_active_for_task.set(false);
                    return;
                };
                let directory = document_directory(&document.borrow().path);
                let mut dialog = rfd::AsyncFileDialog::new()
                    .set_title("Open Markdown file")
                    .add_filter("Markdown", &["md", "markdown"]);
                if let Some(directory) = directory {
                    dialog = dialog.set_directory(directory);
                }
                let Some(file) = parent_dialog(dialog, &app).pick_file().await else {
                    picker_active_for_task.set(false);
                    return;
                };
                picker_active_for_task.set(false);
                let path = file.path().to_path_buf();
                let Some(app) = app_weak_for_task.upgrade() else {
                    return;
                };
                let adapter = upgrade_adapter(&adapter_weak);
                if let Err(error) = open_document_path(&path, &app, &adapter, &document, &settings)
                {
                    eprintln!("Could not open {}: {error}", path.display());
                }
            });
            if let Err(error) = spawn_result {
                picker_active_for_open.set(false);
                eprintln!("Could not start Markdown file picker: {error}");
            }
        });

        let app_weak = self.app.as_weak();
        let adapter_weak = Rc::downgrade(&self.adapter);
        let document_for_recent = document.clone();
        let settings_for_recent = settings.clone();
        self.app
            .global::<WebviewLogic>()
            .on_open_recent_file(move |file_url| {
                let Ok(url) = Url::parse(file_url.as_str()) else {
                    return;
                };
                let Ok(path) = url.to_file_path() else {
                    return;
                };
                let Some(app) = app_weak.upgrade() else {
                    return;
                };
                let adapter = upgrade_adapter(&adapter_weak);
                if let Err(error) = open_document_path(
                    &path,
                    &app,
                    &adapter,
                    &document_for_recent,
                    &settings_for_recent,
                ) {
                    eprintln!("Could not open recent file {}: {error}", path.display());
                }
            });

        let export_busy = Rc::new(Cell::new(false));
        let app_weak = self.app.as_weak();
        self.app.global::<WebviewLogic>().on_export_html(move || {
            if export_busy.replace(true) {
                return;
            }
            let app_weak_for_task = app_weak.clone();
            let document = document.clone();
            let settings = settings.clone();
            let export_busy_for_task = export_busy.clone();
            let spawn_result = slint::spawn_local(async move {
                let Some(app) = app_weak_for_task.upgrade() else {
                    export_busy_for_task.set(false);
                    return;
                };
                let global = app.global::<WebviewLogic>();
                global.set_export_busy(true);
                global.set_export_status("Choose export location…".into());
                let (source_path, markdown) = {
                    let document = document.borrow();
                    (document.path.clone(), document.markdown.clone())
                };
                let output_name = source_path
                    .file_stem()
                    .and_then(|name| name.to_str())
                    .unwrap_or("markdown")
                    .to_owned()
                    + ".html";
                let dialog = rfd::AsyncFileDialog::new()
                    .set_title("Export HTML")
                    .add_filter("HTML document", &["html"])
                    .set_file_name(output_name);
                let Some(file) = parent_dialog(dialog, &app).save_file().await else {
                    export_busy_for_task.set(false);
                    global.set_export_busy(false);
                    global.set_export_status("".into());
                    return;
                };
                let output_path = file.path().to_path_buf();
                let settings_snapshot = settings.borrow().clone();
                let theme = settings_snapshot.theme.render_theme();
                global.set_export_status("Exporting HTML…".into());
                let result = smol::unblock(move || {
                    feoh_md::render_document_with_options(
                        &markdown,
                        &source_path,
                        feoh_md::RenderOptions {
                            theme,
                            heading_ids: true,
                            copy_controls: true,
                            button_mode: settings_snapshot.button_mode,
                        },
                    )
                    .map_err(|error| error.to_string())?
                    .export_to(&output_path)
                    .map_err(|error| error.to_string())
                })
                .await;
                let status = match result {
                    Ok(()) => "Export complete",
                    Err(error) => {
                        eprintln!("Could not export HTML: {error}");
                        "Export failed"
                    }
                };
                global.set_export_busy(false);
                global.set_export_status(status.into());
                export_busy_for_task.set(false);
                let app_weak = app.as_weak();
                let status = status.to_owned();
                slint::Timer::single_shot(Duration::from_secs(4), move || {
                    if let Some(app) = app_weak.upgrade() {
                        let global = app.global::<WebviewLogic>();
                        if global.get_export_status().as_str() == status {
                            global.set_export_status("".into());
                        }
                    }
                });
            });
            if let Err(error) = spawn_result {
                export_busy.set(false);
                eprintln!("Could not start HTML export dialog: {error}");
                if let Some(app) = app_weak.upgrade() {
                    app.global::<WebviewLogic>().set_export_busy(false);
                    app.global::<WebviewLogic>()
                        .set_export_status("Export could not start".into());
                }
            }
        });
    }
}

fn parent_dialog(dialog: rfd::AsyncFileDialog, app: &MyApp) -> rfd::AsyncFileDialog {
    #[cfg(not(target_os = "android"))]
    {
        app.window()
            .with_winit_window(|window| dialog.clone().set_parent(window))
            .unwrap_or(dialog)
    }
    #[cfg(target_os = "android")]
    {
        let _ = app;
        dialog
    }
}

fn document_directory(path: &std::path::Path) -> Option<std::path::PathBuf> {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| std::path::Path::new("."))
        .canonicalize()
        .ok()
}

fn save_settings(settings: &Rc<RefCell<Settings>>) {
    if let Err(error) = settings.borrow().save() {
        eprintln!("Could not save viewer settings: {error}");
    }
}

fn open_document_path(
    path: &std::path::Path,
    app: &MyApp,
    adapter: &Rc<SlintServoAdapter>,
    document: &Rc<RefCell<CurrentDocument>>,
    settings: &Rc<RefCell<Settings>>,
) -> Result<(), String> {
    let markdown = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
    let settings_snapshot = settings.borrow().clone();
    let rendered = load_document_with_theme(
        path,
        markdown,
        settings_snapshot.theme.render_theme(),
        settings_snapshot.button_mode,
    )?;

    let url = rendered.url.clone();
    let theme = rendered.theme;
    set_toc_headings(app, &rendered.headings);
    *document.borrow_mut() = rendered;

    let title = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("Markdown preview");
    app.set_document_title(title.into());
    app.global::<WebviewLogic>()
        .set_current_url(url.clone().into());
    let webview = adapter.webview();
    webview.load(Url::parse(&url).map_err(|error| error.to_string())?);
    if theme != feoh_md::RenderTheme::System {
        webview.notify_theme_change(if theme.is_dark() {
            Theme::Dark
        } else {
            Theme::Light
        });
    }
    app.set_zoom_percent(100);
    webview.set_page_zoom(1.0);

    settings.borrow_mut().record_recent_file(path);
    save_settings(settings);
    set_recent_files(app, &settings.borrow().recent_files);
    Ok(())
}

fn refresh_document(
    app: &MyApp,
    adapter: &Rc<SlintServoAdapter>,
    document: &Rc<RefCell<CurrentDocument>>,
    settings: &Rc<RefCell<Settings>>,
) {
    let (theme, button_mode) = {
        let settings = settings.borrow();
        (settings.theme.render_theme(), settings.button_mode)
    };
    let (url, headings) = {
        let mut document = document.borrow_mut();
        if let Err(error) = document.rerender(theme, button_mode) {
            eprintln!("Could not update Markdown rendering: {error}");
            return;
        }
        (document.url.clone(), document.headings.clone())
    };
    set_toc_headings(app, &headings);
    app.global::<WebviewLogic>()
        .set_current_url(url.clone().into());
    let webview = adapter.webview();
    webview.load(Url::parse(&url).expect("invalid rendered HTML URL"));
    if theme != feoh_md::RenderTheme::System {
        webview.notify_theme_change(if theme.is_dark() {
            Theme::Dark
        } else {
            Theme::Light
        });
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AppShortcut {
    OpenFile,
    ShowExportMenu,
}

fn app_shortcut(text: &str, control: bool) -> Option<AppShortcut> {
    if !control {
        return None;
    }
    if text.eq_ignore_ascii_case("o") {
        Some(AppShortcut::OpenFile)
    } else if text.eq_ignore_ascii_case("x") {
        Some(AppShortcut::ShowExportMenu)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{AppShortcut, app_shortcut, document_directory};

    #[test]
    fn app_shortcuts_require_control_and_match_case_insensitively() {
        assert_eq!(app_shortcut("o", true), Some(AppShortcut::OpenFile));
        assert_eq!(app_shortcut("O", true), Some(AppShortcut::OpenFile));
        assert_eq!(app_shortcut("x", true), Some(AppShortcut::ShowExportMenu));
        assert_eq!(app_shortcut("x", false), None);
        assert_eq!(app_shortcut("q", true), None);
    }

    #[test]
    fn picker_directory_uses_parent_even_if_document_was_removed() {
        let directory = tempfile::tempdir().unwrap();
        let document = directory.path().join("removed.md");
        assert_eq!(
            document_directory(&document),
            Some(directory.path().canonicalize().unwrap())
        );
        assert_eq!(
            document_directory(std::path::Path::new("relative.md")),
            std::env::current_dir()
                .ok()
                .and_then(|p| p.canonicalize().ok())
        );
    }
}
