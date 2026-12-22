use feoh_md::{
    ButtonMode, RenderOptions, RenderTheme, Theme, render_document, render_document_with_options,
};
use std::fs;
use std::path::Path;

fn source_path(dir: &Path) -> std::path::PathBuf {
    dir.join("README.md")
}

#[test]
fn renders_representative_markdown_fixtures_as_expected_article_html() {
    let dir = tempfile::tempdir().unwrap();
    for name in [
        "commonmark-blocks",
        "commonmark-inlines",
        "gfm",
        "tagfilter",
        "footnotes",
        "highlighting",
        "mermaid",
    ] {
        let fixture_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let markdown = fs::read_to_string(fixture_dir.join(format!("{name}.md"))).unwrap();
        let expected = fs::read_to_string(fixture_dir.join(format!("{name}.html"))).unwrap();

        for (theme, theme_name) in [(Theme::Light, "light"), (Theme::Dark, "dark")] {
            let page = render_document(&markdown, &source_path(dir.path()), theme).unwrap();
            let article = page
                .html()
                .split_once("<article class=\"markdown-body\">")
                .unwrap()
                .1
                .split_once("</article>")
                .unwrap()
                .0;
            assert!(
                article.contains(expected.trim()),
                "{name} did not render the expected article fragment.\nExpected:\n{expected}\nActual:\n{}",
                article
            );
            assert!(
                page.html()
                    .contains(&format!("data-theme=\"{theme_name}\""))
            );
            assert_eq!(page.has_mermaid(), name == "mermaid");
        }
    }
}

#[test]
fn renders_gfm_tables_task_lists_and_strikethrough() {
    let dir = tempfile::tempdir().unwrap();
    let page = render_document(
        "| Name | State |\n| --- | --- |\n| feoh | ~~raw~~ |\n\n- [x] rust\n- [ ] markdown\n",
        &source_path(dir.path()),
        Theme::Light,
    )
    .unwrap();

    assert!(page.html().contains("<table>"));
    assert!(page.html().contains("<del>raw</del>"));
    assert!(page.html().contains("type=\"checkbox\""));
}

#[test]
fn sanitizes_script_handlers_and_javascript_links() {
    let dir = tempfile::tempdir().unwrap();
    let page = render_document(
        "<script>window.pwned = true</script>\n<img src=\"https://example.test/a.png\" onerror=\"window.pwned = true\">\n<a href=\"javascript:alert(1)\">bad link</a>",
        &source_path(dir.path()),
        Theme::Light,
    )
    .unwrap();
    let html = page.html();

    assert!(html.contains("&lt;script&gt;window.pwned = true&lt;/script&gt;"));
    assert!(!html.contains("<script>"));
    assert!(!html.contains("onerror"));
    assert!(!html.contains("javascript:"));
    assert!(html.contains("bad link"));
}

#[test]
fn leaves_plain_text_less_than_tag_name_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let markdown = "The comparison is 2 <script and less than 3.";
    let raw_html = comrak::markdown_to_html(markdown, &comrak::Options::default());
    assert!(raw_html.contains("2 &lt;script and less than 3."));
    assert!(!raw_html.contains("<script"));

    let page = render_document(markdown, &source_path(dir.path()), Theme::Light).unwrap();

    assert!(page.html().contains("2 &lt;script and less than 3."));
}

#[test]
fn renders_code_with_language_highlighting_and_selected_theme() {
    let dir = tempfile::tempdir().unwrap();
    let page = render_document(
        "```rust\nfn main() { let feoh = \"rust\"; }\n```\n",
        &source_path(dir.path()),
        Theme::Dark,
    )
    .unwrap();
    let html = page.html();

    assert!(html.contains("lang=\"rust\""));
    assert!(html.contains("syntax-highlighting"));
    assert!(html.contains("data-theme=\"dark\""));
}

#[test]
fn uses_mermaid_only_when_a_mermaid_fence_is_present() {
    let dir = tempfile::tempdir().unwrap();
    let plain = render_document("# no diagram\n", &source_path(dir.path()), Theme::Light).unwrap();
    let diagram = render_document(
        "```mermaid\ngraph TD\n  A --> B\n```\n",
        &source_path(dir.path()),
        Theme::Light,
    )
    .unwrap();

    assert!(!plain.has_mermaid());
    assert!(!plain.html().contains("mermaid.initialize"));
    assert!(diagram.has_mermaid());
    assert!(diagram.html().contains("language-mermaid"));
    assert!(diagram.html().contains("securityLevel"));
}

#[test]
fn servo_render_options_add_heading_ids_copy_controls_and_theme_presets() {
    let dir = tempfile::tempdir().unwrap();
    let page = render_document_with_options(
        "# Setup\n\n## Setup\n\n```rust\nfn main() {}\n```\n\n```mermaid\ngraph TD; A-->B\n```",
        &source_path(dir.path()),
        RenderOptions {
            theme: RenderTheme::ObsidianDark,
            heading_ids: true,
            copy_controls: true,
            button_mode: ButtonMode::IconsAndText,
        },
    )
    .unwrap();

    assert!(page.html().contains("data-theme=\"obsidian-dark\""));
    assert!(page.html().contains("id=\"setup\""));
    assert!(page.html().contains("id=\"setup-1\""));
    assert_eq!(page.headings().len(), 2);
    assert_eq!(page.headings()[0].level, 1);
    assert_eq!(page.headings()[1].level, 2);
    assert_eq!(page.html().matches("class=\"feoh-copy-code\"").count(), 2);
    assert!(page.html().contains("navigator.clipboard.writeText"));
    assert!(page.html().contains("dataset.source"));
    assert!(page.html().contains("data-button-mode=\"icons-text\""));
    assert!(page.html().contains("primaryColor:'#282828'"));
    assert!(page.html().contains("lineColor:'#a88bea'"));
}

#[test]
fn system_theme_uses_os_color_preference_and_code_blocks_stay_visible() {
    let dir = tempfile::tempdir().unwrap();
    for theme in [
        RenderTheme::System,
        RenderTheme::GitHubLight,
        RenderTheme::GitHubDark,
        RenderTheme::GitLabLight,
        RenderTheme::GitLabDark,
        RenderTheme::VsCodeLight,
        RenderTheme::VsCodeDark,
        RenderTheme::ObsidianLight,
        RenderTheme::ObsidianDark,
    ] {
        let page = render_document_with_options(
            "```rust\nfn visible_code() { println!(\"hello\"); }\n```\n\n```\nplain_code\n```",
            &source_path(dir.path()),
            RenderOptions {
                theme,
                heading_ids: true,
                copy_controls: true,
                button_mode: ButtonMode::IconsAndText,
            },
        )
        .unwrap();
        let html = page.html();

        assert!(
            html.contains("visible_code"),
            "{theme:?} lost highlighted code"
        );
        assert!(html.contains("plain_code"), "{theme:?} lost plain code");
        assert!(
            html.contains(".feoh-code-block pre"),
            "{theme:?} has no explicit code-block surface"
        );
        assert!(
            html.contains("display:block"),
            "{theme:?} can hide code blocks"
        );
        if theme == RenderTheme::System {
            assert!(html.contains("data-theme=\"system\""));
            assert!(html.contains("prefers-color-scheme: dark"));
        }
    }
}

#[test]
fn code_copy_controls_match_the_reviewed_design() {
    let dir = tempfile::tempdir().unwrap();
    let page = render_document_with_options(
        "```text\ncopy me\n```",
        &source_path(dir.path()),
        RenderOptions {
            theme: RenderTheme::GitHubLight,
            heading_ids: false,
            copy_controls: true,
            button_mode: ButtonMode::IconsAndText,
        },
    )
    .unwrap();
    let html = page.html();

    assert!(html.contains("class=\"feoh-code-block\""));
    assert!(html.contains("aria-label=\"Copy code\""));
    assert!(html.contains("class=\"feoh-button-icon feoh-copy-icon\""));
    assert!(html.contains("width:88px; height:29px"));
    assert!(html.contains("justify-content:center"));
    assert!(html.contains("--feoh-copy-active-bg:#e8f1fd"));
    assert!(html.contains("--feoh-copy-active-fg:#1e5fa7"));
    assert!(html.contains(".feoh-copy-icon::before,.feoh-copy-icon::after"));
    assert!(html.contains(".feoh-copy-code:hover"));
    assert!(html.contains("background:#3775b5"));
    assert!(html.contains("cursor:pointer"));
    assert!(html.contains(".feoh-copy-code[data-copied=true] .feoh-copy-icon::before"));
    assert!(!html.contains("⧉"));
}

#[test]
fn copied_state_uses_selected_dark_theme_palette() {
    let dir = tempfile::tempdir().unwrap();
    let page = render_document_with_options(
        "```text\ncopy me\n```",
        &source_path(dir.path()),
        RenderOptions {
            theme: RenderTheme::GitHubDark,
            heading_ids: false,
            copy_controls: true,
            button_mode: ButtonMode::IconsAndText,
        },
    )
    .unwrap();

    assert!(page.html().contains("--feoh-copy-active-bg:#203c5b"));
    assert!(page.html().contains("--feoh-copy-active-fg:#a9d0ff"));
}

#[test]
fn default_renderer_keeps_legacy_heading_and_copy_output_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let page = render_document(
        "# Setup\n\n```rust\nfn main() {}\n```",
        &source_path(dir.path()),
        Theme::Light,
    )
    .unwrap();

    assert!(page.html().contains("data-theme=\"light\""));
    assert!(!page.html().contains("data-button-mode"));
    assert!(!page.html().contains("feoh-copy-code"));
    assert!(!page.html().contains("id=\"setup\""));
}

#[test]
fn export_copies_relative_local_images_and_keeps_remote_images_remote() {
    let dir = tempfile::tempdir().unwrap();
    let markdown_dir = dir.path().join("docs");
    let assets_dir = dir.path().join("assets");
    fs::create_dir_all(&markdown_dir).unwrap();
    fs::create_dir_all(&assets_dir).unwrap();
    let image = b"\x89PNG\r\n\x1a\nimage bytes";
    fs::write(assets_dir.join("sample.png"), image).unwrap();
    let source = markdown_dir.join("README.md");
    let page = render_document(
        "![local](../assets/sample.png)\n\n![remote](https://example.test/remote.png)",
        &source,
        Theme::Light,
    )
    .unwrap();
    let output_dir = dir.path().join("out");
    fs::create_dir_all(&output_dir).unwrap();
    let output = output_dir.join("export.html");

    page.export_to(&output).unwrap();

    let html = fs::read_to_string(&output).unwrap();
    let copied_image = output_dir.join("export_assets/image-0001.png");
    assert_eq!(fs::read(copied_image).unwrap(), image);
    let export_base = url::Url::from_directory_path(output_dir.canonicalize().unwrap()).unwrap();
    assert!(html.contains(&format!("<base href=\"{export_base}\">")));
    assert!(html.contains("export_assets/image-0001.png"));
    assert!(html.contains("https://example.test/remote.png"));
}

#[test]
fn export_does_not_overwrite_existing_assets_or_copy_non_images() {
    let dir = tempfile::tempdir().unwrap();
    let markdown_dir = dir.path().join("docs");
    let source_assets = dir.path().join("source-assets");
    let output_dir = dir.path().join("out");
    let existing_assets = output_dir.join("export_assets");
    fs::create_dir_all(&markdown_dir).unwrap();
    fs::create_dir_all(&source_assets).unwrap();
    fs::create_dir_all(&existing_assets).unwrap();
    fs::write(
        source_assets.join("real.png"),
        b"\x89PNG\r\n\x1a\nactual image",
    )
    .unwrap();
    fs::write(source_assets.join("notes.txt"), b"private text").unwrap();
    fs::write(existing_assets.join("image-0001.png"), b"keep this file").unwrap();
    let source = markdown_dir.join("README.md");
    let page = render_document(
        "![real](../source-assets/real.png)\n\n![text](../source-assets/notes.txt)\n\n![missing](../source-assets/missing.png)",
        &source,
        Theme::Light,
    )
    .unwrap();
    let output = output_dir.join("export.html");

    page.export_to(&output).unwrap();

    assert_eq!(
        fs::read(existing_assets.join("image-0001.png")).unwrap(),
        b"keep this file"
    );
    assert_eq!(
        fs::read(existing_assets.join("image-0001-1.png")).unwrap(),
        b"\x89PNG\r\n\x1a\nactual image"
    );
    let html = fs::read_to_string(output).unwrap();
    assert!(html.contains("export_assets/image-0001-1.png"));
    assert_eq!(html.matches("data-feoh-missing-image=\"true\"").count(), 2);
    assert!(!existing_assets.join("image-0002.txt").exists());
}

#[test]
fn duplicate_image_references_share_one_export_asset() {
    let dir = tempfile::tempdir().unwrap();
    let markdown_dir = dir.path().join("docs");
    let assets_dir = dir.path().join("assets");
    fs::create_dir_all(&markdown_dir).unwrap();
    fs::create_dir_all(&assets_dir).unwrap();
    fs::write(assets_dir.join("sample.png"), b"\x89PNG\r\n\x1a\nsample").unwrap();
    let source = markdown_dir.join("README.md");
    let page = render_document(
        "![first](../assets/sample.png)\n\n![second](../assets/sample.png)",
        &source,
        Theme::Light,
    )
    .unwrap();
    let output = dir.path().join("export.html");

    page.export_to(&output).unwrap();

    let exported_assets = dir.path().join("export_assets");
    assert_eq!(fs::read_dir(exported_assets).unwrap().count(), 1);
    let html = fs::read_to_string(output).unwrap();
    assert_eq!(html.matches("export_assets/image-0001.png").count(), 2);
}

#[test]
fn export_copies_mermaid_runtime_only_for_documents_that_need_it() {
    let dir = tempfile::tempdir().unwrap();
    let source = source_path(dir.path());
    let output = dir.path().join("diagram.html");
    let page = render_document("```mermaid\ngraph TD; A-->B\n```", &source, Theme::Dark).unwrap();

    page.export_to(&output).unwrap();

    let html = fs::read_to_string(output).unwrap();
    assert!(html.contains("diagram_assets/mermaid.tiny.min.js"));
    assert!(!html.contains(include_str!("../assets/mermaid.tiny.min.js")));
    assert!(
        dir.path()
            .join("diagram_assets/mermaid.tiny.min.js")
            .is_file()
    );
}
