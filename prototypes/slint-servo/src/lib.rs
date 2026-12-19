// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: MIT

pub mod webview;

#[cfg(any(target_os = "linux", target_os = "android", target_os = "windows"))]
mod gl_bindings {
    #![allow(clippy::all)]
    #![allow(unsafe_op_in_unsafe_fn)]
    include!(concat!(env!("OUT_DIR"), "/gl_bindings.rs"));
}

use std::cell::Cell;
use std::path::Path;

use slint::ComponentHandle;

use crate::webview::WebView;

slint::include_modules!();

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
    let (light_html, light_url) = render_to_temp(markdown_path, &markdown, feoh_md::Theme::Light);
    let (dark_html, dark_url) = render_to_temp(markdown_path, &markdown, feoh_md::Theme::Dark);

    run(
        light_url,
        dark_url,
        markdown_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Markdown preview")
            .to_owned(),
    );
    drop((light_html, dark_html));
}

fn render_to_temp(
    markdown_path: &Path,
    markdown: &str,
    theme: feoh_md::Theme,
) -> (tempfile::NamedTempFile, String) {
    let rendered =
        feoh_md::render_document(markdown, markdown_path, theme).unwrap_or_else(|error| {
            eprintln!("Could not render {}: {error}", markdown_path.display());
            std::process::exit(1);
        });
    // Servo uses the file extension to choose the document MIME type.
    let mut html_file = tempfile::Builder::new()
        .suffix(".html")
        .tempfile()
        .expect("Could not create temporary HTML");
    std::io::Write::write_all(&mut html_file, rendered.html().as_bytes())
        .expect("Could not write temporary HTML");
    let url = url::Url::from_file_path(html_file.path())
        .expect("Temporary HTML path could not be converted into a file URL")
        .to_string();
    (html_file, url)
}

fn run(light_url: String, dark_url: String, document_title: String) {
    setup_slint_with_wgpu();

    let app = MyApp::new().expect("Failed to create Slint application - check UI resources");
    app.set_document_title(document_title.into());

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
                light_url.clone().into(),
                dark_url.clone().into(),
                device.clone(),
                queue.clone(),
            );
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
