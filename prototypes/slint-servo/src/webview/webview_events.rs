// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: MIT

use std::{cell::RefCell, rc::Rc};

use winit::dpi::PhysicalSize;

use euclid::{Scale, Size2D};

use slint::{ComponentHandle, language::ColorScheme};
use url::Url;

use servo::{DevicePixel, DevicePoint, DeviceVector2D, Scroll, Theme};

use crate::{
    CurrentDocument, MyApp, Palette, WebviewLogic, load_document_with_theme, set_toc_headings,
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
        self.app
            .global::<WebviewLogic>()
            .on_theme(move |color_scheme| {
                let Some(app) = app_weak.upgrade() else {
                    return;
                };
                let adapter = upgrade_adapter(&adapter_weak);
                refresh_document(&app, &adapter, &document, &settings, color_scheme);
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
                let choice = settings_for_theme.borrow().theme;
                app.global::<Palette>().set_color_scheme(match choice {
                    ThemeChoice::System => ColorScheme::Unknown,
                    ThemeChoice::GitHubDark
                    | ThemeChoice::GitLabDark
                    | ThemeChoice::VsCodeDark
                    | ThemeChoice::ObsidianDark => ColorScheme::Dark,
                    _ => ColorScheme::Light,
                });
                let color_scheme = app.global::<Palette>().get_color_scheme();
                let adapter = upgrade_adapter(&adapter_weak);
                refresh_document(
                    &app,
                    &adapter,
                    &document_for_theme,
                    &settings_for_theme,
                    color_scheme,
                );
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
                refresh_document(
                    &app,
                    &adapter,
                    &document,
                    &settings,
                    app.global::<Palette>().get_color_scheme(),
                );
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

        let adapter_weak = Rc::downgrade(&self.adapter);
        self.app
            .global::<WebviewLogic>()
            .on_navigate_to_heading(move |id| {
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
        let document_for_open = document.clone();
        let settings_for_open = settings.clone();
        self.app.global::<WebviewLogic>().on_open_file(move || {
            let app_weak = app_weak.clone();
            let adapter_weak = adapter_weak.clone();
            let document = document_for_open.clone();
            let settings = settings_for_open.clone();
            slint::spawn_local(async move {
                let Some(file) = rfd::AsyncFileDialog::new()
                    .set_title("Open Markdown file")
                    .add_filter("Markdown", &["md", "markdown"])
                    .pick_file()
                    .await
                else {
                    return;
                };
                let path = file.path().to_path_buf();
                let markdown = match std::fs::read_to_string(&path) {
                    Ok(markdown) => markdown,
                    Err(error) => {
                        eprintln!("Could not read {}: {error}", path.display());
                        return;
                    }
                };
                let scheme = app_weak
                    .upgrade()
                    .map(|app| app.global::<Palette>().get_color_scheme())
                    .unwrap_or(ColorScheme::Unknown);
                let settings_snapshot = *settings.borrow();
                let render_theme = settings_snapshot
                    .theme
                    .render_theme(scheme == ColorScheme::Dark);
                let rendered = match load_document_with_theme(
                    &path,
                    markdown.clone(),
                    render_theme,
                    settings_snapshot.button_mode,
                ) {
                    Ok(rendered) => rendered,
                    Err(error) => {
                        eprintln!("Could not render {}: {error}", path.display());
                        return;
                    }
                };
                let Some(app) = app_weak.upgrade() else {
                    return;
                };
                let url = rendered.url.clone();
                let theme = if rendered.theme.is_dark() {
                    servo::Theme::Dark
                } else {
                    servo::Theme::Light
                };
                set_toc_headings(&app, &rendered.headings);
                *document.borrow_mut() = rendered;
                let title = path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("Markdown preview");
                app.set_document_title(title.into());
                app.global::<WebviewLogic>()
                    .set_current_url(url.clone().into());
                let adapter = upgrade_adapter(&adapter_weak);
                let webview = adapter.webview();
                webview.load(Url::parse(&url).expect("invalid rendered HTML URL"));
                webview.notify_theme_change(theme);
                app.set_zoom_percent(100);
                webview.set_page_zoom(1.0);
            })
            .expect("Failed to spawn Markdown file picker");
        });

        let app_weak = self.app.as_weak();
        self.app.global::<WebviewLogic>().on_export_html(move || {
            let document = document.clone();
            let settings = settings.clone();
            let scheme = app_weak
                .upgrade()
                .map(|app| app.global::<Palette>().get_color_scheme())
                .unwrap_or(ColorScheme::Unknown);
            let settings_snapshot = *settings.borrow();
            let theme = settings_snapshot
                .theme
                .render_theme(scheme == ColorScheme::Dark);
            slint::spawn_local(async move {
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
                let Some(file) = rfd::AsyncFileDialog::new()
                    .set_title("Export HTML")
                    .add_filter("HTML document", &["html"])
                    .set_file_name(output_name)
                    .save_file()
                    .await
                else {
                    return;
                };
                match feoh_md::render_document_with_options(
                    &markdown,
                    &source_path,
                    feoh_md::RenderOptions {
                        theme,
                        heading_ids: true,
                        copy_controls: true,
                        button_mode: settings_snapshot.button_mode,
                    },
                )
                .and_then(|page| page.export_to(file.path()))
                {
                    Ok(()) => {}
                    Err(error) => eprintln!("Could not export HTML: {error}"),
                }
            })
            .expect("Failed to spawn HTML export dialog");
        });
    }
}

fn save_settings(settings: &Rc<RefCell<Settings>>) {
    if let Err(error) = settings.borrow().save() {
        eprintln!("Could not save viewer settings: {error}");
    }
}

fn refresh_document(
    app: &MyApp,
    adapter: &Rc<SlintServoAdapter>,
    document: &Rc<RefCell<CurrentDocument>>,
    settings: &Rc<RefCell<Settings>>,
    color_scheme: ColorScheme,
) {
    let (theme, button_mode) = {
        let settings = settings.borrow();
        (
            settings
                .theme
                .render_theme(color_scheme == ColorScheme::Dark),
            settings.button_mode,
        )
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
    webview.notify_theme_change(if theme.is_dark() {
        Theme::Dark
    } else {
        Theme::Light
    });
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
    use super::{AppShortcut, app_shortcut};

    #[test]
    fn app_shortcuts_require_control_and_match_case_insensitively() {
        assert_eq!(app_shortcut("o", true), Some(AppShortcut::OpenFile));
        assert_eq!(app_shortcut("O", true), Some(AppShortcut::OpenFile));
        assert_eq!(app_shortcut("x", true), Some(AppShortcut::ShowExportMenu));
        assert_eq!(app_shortcut("x", false), None);
        assert_eq!(app_shortcut("q", true), None);
    }
}
