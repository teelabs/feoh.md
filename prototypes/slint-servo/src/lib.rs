// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: MIT

mod mermaid;
mod settings;
pub mod webview;

#[cfg(any(target_os = "linux", target_os = "android", target_os = "windows"))]
mod gl_bindings {
    #![allow(clippy::all)]
    #![allow(unsafe_op_in_unsafe_fn)]
    include!(concat!(env!("OUT_DIR"), "/gl_bindings.rs"));
}

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use slint::ComponentHandle;

use crate::settings::{Settings, TocSide};
use crate::webview::WebView;
use feoh_md::ButtonMode;

slint::include_modules!();

const SERVO_ORDERED_LIST_MARKERS: &str = r#"<style>
ol.feoh-ordered-list { list-style: none; padding-inline-start: 2.5em; }
ol.feoh-ordered-list > li { position: relative; list-style: none; }
ol.feoh-ordered-list > li[data-feoh-marker]::before {
    content: attr(data-feoh-marker);
    position: absolute;
    inset-inline-start: -2.5em;
    width: 2em;
    text-align: end;
}
</style>
<script>
document.querySelectorAll("ol").forEach(function (list) {
    list.classList.add("feoh-ordered-list");
    let ordinal = Number.parseInt(list.getAttribute("start") || "1", 10);
    for (const item of list.children) {
        if (item.localName !== "li") continue;
        if (item.hasAttribute("value")) {
            ordinal = Number.parseInt(item.getAttribute("value"), 10);
        }
        item.setAttribute("data-feoh-marker", ordinal + ".");
        ordinal += 1;
    }
});
document.addEventListener("mousemove", function (event) {
    const target = event.target.closest("pre, table");
    if (target && target.scrollWidth > target.clientWidth) window.__feohHorizontalScroller = target;
});
document.addEventListener("mousedown", function (event) {
    if (!event.target.closest("pre, table, a, button")) {
        window.__feohHorizontalScroller = document.scrollingElement || document.documentElement;
    }
});
document.addEventListener("toggle", function () { window.__feohHeadings = null; }, true);
</script>"#;

fn add_servo_ordered_list_markers(html: &str) -> String {
    match html.rsplit_once("</body>") {
        Some((body, tail)) => format!("{body}{SERVO_ORDERED_LIST_MARKERS}</body>{tail}"),
        None => html.to_owned(),
    }
}

pub fn main() {
    let mut args = std::env::args_os().skip(1);
    let Some(markdown_path) = args.next() else {
        eprintln!("Usage: feoh-slint-servo <markdown-file>");
        std::process::exit(2);
    };
    if args.next().is_some() {
        eprintln!("Usage: feoh-slint-servo <markdown-file>");
        std::process::exit(2);
    }
    let markdown_path = Path::new(&markdown_path);
    let markdown = std::fs::read_to_string(markdown_path).unwrap_or_else(|error| {
        eprintln!("Could not read {}: {error}", markdown_path.display());
        std::process::exit(1);
    });
    let mut settings = Settings::load();
    let theme = settings.theme.render_theme();
    let document = load_document_with_theme(markdown_path, markdown, theme, settings.button_mode)
        .unwrap_or_else(|error| {
            eprintln!("Could not render {}: {error}", markdown_path.display());
            std::process::exit(1);
        });
    settings.record_recent_file(markdown_path);
    if let Err(error) = settings.save() {
        eprintln!("Could not save viewer settings: {error}");
    }
    run(document, settings);
}

pub struct CurrentDocument {
    pub path: PathBuf,
    pub markdown: String,
    pub url: String,
    pub headings: Vec<feoh_md::RenderHeading>,
    pub theme: feoh_md::RenderTheme,
    pub button_mode: ButtonMode,
    _html: tempfile::NamedTempFile,
}

impl CurrentDocument {
    pub fn rerender(
        &mut self,
        theme: feoh_md::RenderTheme,
        button_mode: ButtonMode,
    ) -> Result<(), String> {
        if self.theme == theme && self.button_mode == button_mode {
            return Ok(());
        }
        let (html, url, headings) = render_to_temp(&self.path, &self.markdown, theme, button_mode)?;
        self.url = url;
        self.headings = headings;
        self.theme = theme;
        self.button_mode = button_mode;
        self._html = html;
        Ok(())
    }
}

pub fn load_document(path: &Path, markdown: String) -> Result<CurrentDocument, String> {
    load_document_with_theme(
        path,
        markdown,
        feoh_md::RenderTheme::GitHubLight,
        ButtonMode::IconsAndText,
    )
}

pub fn load_document_with_theme(
    path: &Path,
    markdown: String,
    theme: feoh_md::RenderTheme,
    button_mode: ButtonMode,
) -> Result<CurrentDocument, String> {
    let (html, url, headings) = render_to_temp(path, &markdown, theme, button_mode)?;
    Ok(CurrentDocument {
        path: path.to_path_buf(),
        markdown,
        url,
        headings,
        theme,
        button_mode,
        _html: html,
    })
}

fn render_to_temp(
    markdown_path: &Path,
    markdown: &str,
    theme: feoh_md::RenderTheme,
    button_mode: ButtonMode,
) -> Result<(tempfile::NamedTempFile, String, Vec<feoh_md::RenderHeading>), String> {
    let rendered = feoh_md::render_document_with_options(
        markdown,
        markdown_path,
        feoh_md::RenderOptions {
            theme,
            heading_ids: true,
            copy_controls: true,
            button_mode,
        },
    )
    .map_err(|error| error.to_string())?;
    let headings = rendered.headings();
    // Servo uses the file extension to choose the document MIME type.
    let mut html_file = tempfile::Builder::new()
        .suffix(".html")
        .tempfile()
        .map_err(|error| format!("could not create temporary HTML: {error}"))?;
    let html = mermaid::add_diagrams(rendered.html(), markdown, theme);
    let html = add_servo_ordered_list_markers(&html);
    std::io::Write::write_all(&mut html_file, html.as_bytes())
        .map_err(|error| format!("could not write temporary HTML: {error}"))?;
    let url = url::Url::from_file_path(html_file.path())
        .map_err(|()| "temporary HTML path could not be converted into a file URL".to_owned())?
        .to_string();
    Ok((html_file, url, headings))
}

fn run(document: CurrentDocument, settings: Settings) {
    setup_slint_with_wgpu();

    let app = MyApp::new().expect("Failed to create Slint application - check UI resources");
    app.set_document_title(
        document
            .path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Markdown preview")
            .into(),
    );
    app.set_theme_index(settings.theme.index());
    app.set_button_mode(match settings.button_mode {
        ButtonMode::IconsAndText => 0,
        ButtonMode::IconsOnly => 1,
        ButtonMode::TextOnly => 2,
    });
    app.set_toc_visible(settings.toc_visible);
    app.set_toc_side(match settings.toc_side {
        TocSide::Left => 0,
        TocSide::Right => 1,
    });
    app.set_zoom_percent(100);
    set_toc_headings(&app, &document.headings);
    set_recent_files(&app, &settings.recent_files);

    let document = Rc::new(RefCell::new(document));
    let settings = Rc::new(RefCell::new(settings));

    let initialized = Cell::new(false);
    let app_weak = app.as_weak();

    app.window()
        .set_rendering_notifier(move |state, graphics_api| {
            if !matches!(state, slint::RenderingState::RenderingSetup) || initialized.get() {
                return;
            }
            let slint::GraphicsAPI::WGPU30 { device, queue, .. } = graphics_api else {
                panic!(
                    "Slint did not select a wgpu-30 renderer; \
                     enable a wgpu-capable renderer feature"
                );
            };
            let app = app_weak
                .upgrade()
                .expect("App dropped before rendering setup");
            WebView::initialize(
                app,
                document.clone(),
                settings.clone(),
                device.clone(),
                queue.clone(),
            );
            initialized.set(true);
        })
        .expect("Failed to install rendering notifier");

    app.run()
        .expect("Application failed to run - check for runtime errors");
}

pub(crate) fn set_toc_headings(app: &MyApp, headings: &[feoh_md::RenderHeading]) {
    app.global::<WebviewLogic>().set_active_heading_index(0);
    let model = headings
        .iter()
        .map(|heading| Heading {
            level: i32::from(heading.level),
            title: heading.title.clone().into(),
            id: heading.id.clone().into(),
        })
        .collect::<Vec<_>>();
    app.global::<WebviewLogic>()
        .set_headings(slint::ModelRc::new(slint::VecModel::from(model)));
    app.global::<WebviewLogic>().set_active_heading_id(
        headings
            .first()
            .map(|heading| heading.id.as_str())
            .unwrap_or_default()
            .into(),
    );
}

pub(crate) fn set_recent_files(app: &MyApp, recent_files: &[String]) {
    let model = recent_files
        .iter()
        .filter_map(|url| {
            let path = url::Url::parse(url).ok()?.to_file_path().ok()?;
            let label = path.file_name()?.to_string_lossy().into_owned();
            Some(RecentFile {
                url: url.clone().into(),
                label: label.into(),
            })
        })
        .collect::<Vec<_>>();
    app.global::<WebviewLogic>()
        .set_recent_files(slint::ModelRc::new(slint::VecModel::from(model)));
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(android_app: slint::android::AndroidApp) {
    slint::android::init(android_app).unwrap();
    main();
}

fn setup_slint_with_wgpu() {
    use slint::wgpu_30::{WGPUConfiguration, WGPUSettings};

    #[allow(unused_mut)]
    let mut wgpu_settings = WGPUSettings::default();

    #[cfg(target_os = "windows")]
    {
        // Must be DX12 on Windows to support texture sharing from ANGLE's D3D11 via NT handles.
        wgpu_settings.backends = slint::wgpu_30::wgpu::Backends::DX12;
    }

    slint::BackendSelector::new()
        .require_wgpu_30(WGPUConfiguration::Automatic(wgpu_settings))
        .select()
        .expect(
            "Failed to create Slint backend with WGPU based renderer - \
             ensure your system supports WGPU",
        );
}

#[cfg(test)]
mod tests {
    use super::add_servo_ordered_list_markers;

    #[test]
    fn preserves_body_closing_text_inside_existing_script() {
        let html = r#"<html><body><script>let template = "</body>";</script></body></html>"#;
        let result = add_servo_ordered_list_markers(html);

        assert!(result.contains(r#"<script>let template = "</body>";</script>"#));
        assert!(result.ends_with("</script></body></html>"));
        assert!(result.find("data-feoh-marker").unwrap() > result.find("let template").unwrap());
    }

    #[test]
    fn adds_ordered_list_marker_fallback_to_servo_document() {
        let html = add_servo_ordered_list_markers("<body><ol><li>item</li></ol></body>");

        assert!(html.contains("data-feoh-marker"));
        assert!(html.contains("getAttribute(\"start\")"));
        assert!(html.ends_with("</script></body>"));
    }
}
