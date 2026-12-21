// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: MIT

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

use crate::webview::WebView;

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
</script>"#;

fn add_servo_ordered_list_markers(html: &str) -> String {
    html.replacen(
        "</body>",
        &format!("{SERVO_ORDERED_LIST_MARKERS}</body>"),
        1,
    )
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
    let document = load_document(markdown_path, markdown).unwrap_or_else(|error| {
        eprintln!("Could not render {}: {error}", markdown_path.display());
        std::process::exit(1);
    });
    run(document);
}

pub struct CurrentDocument {
    pub path: PathBuf,
    pub markdown: String,
    pub light_url: String,
    pub dark_url: String,
    _light_html: tempfile::NamedTempFile,
    _dark_html: tempfile::NamedTempFile,
}

pub fn load_document(path: &Path, markdown: String) -> Result<CurrentDocument, String> {
    let (light_html, light_url) = render_to_temp(path, &markdown, feoh_md::Theme::Light)?;
    let (dark_html, dark_url) = render_to_temp(path, &markdown, feoh_md::Theme::Dark)?;
    Ok(CurrentDocument {
        path: path.to_path_buf(),
        markdown,
        light_url,
        dark_url,
        _light_html: light_html,
        _dark_html: dark_html,
    })
}

fn render_to_temp(
    markdown_path: &Path,
    markdown: &str,
    theme: feoh_md::Theme,
) -> Result<(tempfile::NamedTempFile, String), String> {
    let rendered = feoh_md::render_document(markdown, markdown_path, theme)
        .map_err(|error| error.to_string())?;
    // Servo uses the file extension to choose the document MIME type.
    let mut html_file = tempfile::Builder::new()
        .suffix(".html")
        .tempfile()
        .map_err(|error| format!("could not create temporary HTML: {error}"))?;
    let html = add_servo_ordered_list_markers(rendered.html());
    std::io::Write::write_all(&mut html_file, html.as_bytes())
        .map_err(|error| format!("could not write temporary HTML: {error}"))?;
    let url = url::Url::from_file_path(html_file.path())
        .map_err(|()| "temporary HTML path could not be converted into a file URL".to_owned())?
        .to_string();
    Ok((html_file, url))
}

fn run(document: CurrentDocument) {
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

    let document = Rc::new(RefCell::new(document));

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
            WebView::initialize(app, document.clone(), device.clone(), queue.clone());
            initialized.set(true);
        })
        .expect("Failed to install rendering notifier");

    app.run()
        .expect("Application failed to run - check for runtime errors");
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
    fn adds_ordered_list_marker_fallback_to_servo_document() {
        let html = add_servo_ordered_list_markers("<body><ol><li>item</li></ol></body>");

        assert!(html.contains("data-feoh-marker"));
        assert!(html.contains("getAttribute(\"start\")"));
        assert!(html.ends_with("</script></body>"));
    }
}
