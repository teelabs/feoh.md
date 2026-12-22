use base64::{Engine, engine::general_purpose::STANDARD};
use comrak::{Arena, Options, nodes::NodeValue, parse_document};
use resvg::{tiny_skia, usvg};
use std::collections::HashMap;

// Mermaid runs SVG layout APIs which are not available in Servo 0.7. Rasterize
// locally for the preview; exported HTML continues to use the Mermaid runtime.
pub(crate) fn add_diagrams(html: &str, markdown: &str, theme: feoh_md::RenderTheme) -> String {
    if !html.contains("<!--FEOH_MERMAID_START-->") {
        return html.to_owned();
    }
    let arena = Arena::new();
    let root = parse_document(&arena, markdown, &Options::default());
    let mut images = HashMap::new();
    for node in root.descendants() {
        if let NodeValue::CodeBlock(block) = &node.data.borrow().value {
            if block.info.split_whitespace().next() != Some("mermaid")
                || block.literal.len() > 65_536
            {
                continue;
            }
            if let Some(image) = safe_render(&block.literal, theme) {
                let dark = if theme == feoh_md::RenderTheme::System {
                    safe_render(&block.literal, feoh_md::RenderTheme::GitHubDark)
                } else {
                    None
                };
                images.insert(block.literal.clone(), (image, dark));
            }
        }
    }
    if images.is_empty() {
        return html.to_owned();
    }
    let data = serde_json::to_string(&images)
        .expect("diagram map is serializable")
        .replace('<', "\\u003c");
    let script = format!(
        r#"<script>(()=>{{const images={data},media=window.matchMedia?matchMedia('(prefers-color-scheme: dark)'):{{matches:false}};document.querySelectorAll('pre[lang=mermaid] > code,pre > code.language-mermaid').forEach(c=>{{const source=c.textContent;const image=Object.prototype.hasOwnProperty.call(images,source)?images[source]:null;if(!image)return;const pre=c.parentElement,block=pre.parentElement,copy=block.querySelector('.feoh-copy-code'),img=document.createElement('img');const update=()=>img.src='data:image/png;base64,'+(image[media.matches?1:0]||image[0]);update();if(media.addEventListener)media.addEventListener('change',update);img.alt='Mermaid diagram';if(copy){{copy.dataset.copySource=source;block.className='feoh-code-block feoh-diagram';block.append(copy,img);pre.remove()}}else pre.replaceWith(img)}})}})();</script>"#
    );
    html.replacen(
        "<!--FEOH_MERMAID_START-->",
        &format!("{script}<!--FEOH_MERMAID_START-->"),
        1,
    )
}

fn safe_render(source: &str, theme: feoh_md::RenderTheme) -> Option<String> {
    std::panic::catch_unwind(|| render(source, theme))
        .ok()
        .flatten()
}

fn render(source: &str, theme: feoh_md::RenderTheme) -> Option<String> {
    // Bound input before parsing as well as graph size before layout.
    if source.len() > 65_536 || source.lines().count() > 500 || source.matches(';').count() > 500 {
        return None;
    }
    let diagram = mermaid_svg::parse(source).ok()?;
    let edges = match &diagram {
        mermaid_svg::Diagram::Flowchart(d) => {
            if d.nodes.len() > 500 || d.subgraphs.len() > 500 {
                return None;
            }
            d.edges.len()
        }
        mermaid_svg::Diagram::State(d) => d.transitions.len(),
        mermaid_svg::Diagram::Class(d) => d.relations.len(),
        mermaid_svg::Diagram::Er(d) => d.relations.len(),
        mermaid_svg::Diagram::Sankey(d) => d.links.len(),
        mermaid_svg::Diagram::Requirement(d) => d.relations.len(),
        mermaid_svg::Diagram::C4(d) => d.relations.len(),
        mermaid_svg::Diagram::Architecture(d) => d.edges.len(),
        _ => 0,
    };
    if edges > 500 {
        return None;
    }
    let mut palette = if theme.is_dark() {
        mermaid_svg::Theme::dark()
    } else {
        mermaid_svg::Theme::default_theme()
    };
    let (background, foreground, muted, link, code) = theme.palette();
    palette.bg = background.into();
    palette.fg = foreground.into();
    palette.fg_muted = muted.into();
    palette.actor_fill = code.into();
    palette.actor_stroke = muted.into();
    palette.arrow_stroke = link.into();
    palette.flow_node_fill = code.into();
    palette.flow_node_stroke = muted.into();
    palette.flow_edge_stroke = link.into();
    palette.flow_label_bg = background.into();
    palette.flow_cluster_fill = code.into();
    palette.flow_cluster_stroke = muted.into();
    let svg = mermaid_svg::render_with(source, &palette).ok()?;
    let mut options = usvg::Options::default();
    options.image_href_resolver.resolve_string = Box::new(|_, _| None);
    options.image_href_resolver.resolve_data = Box::new(|_, _, _| None);
    options.fontdb_mut().load_system_fonts();
    let tree = usvg::Tree::from_str(&svg, &options).ok()?;
    let size = tree.size().to_int_size();
    if size.width() > 4096 || size.height() > 4096 {
        return None;
    }
    let mut pixmap = tiny_skia::Pixmap::new(size.width(), size.height())?;
    resvg::render(&tree, tiny_skia::Transform::default(), &mut pixmap.as_mut());
    Some(STANDARD.encode(pixmap.encode_png().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_a_flowchart_to_a_png() {
        let encoded = render(
            "graph TD\n  A[Start] --> B[End]\n",
            feoh_md::RenderTheme::GitHubLight,
        )
        .expect("flowchart should render");
        let png = STANDARD.decode(encoded).unwrap();
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    }

    #[test]
    fn inserts_preview_script_without_removing_fallback_or_source() {
        let markdown = "```mermaid\ngraph TD\n  A --> B\n```\n";
        let html = "<pre lang=mermaid><code>graph TD\n  A --&gt; B\n</code></pre><!--FEOH_MERMAID_START-->";
        let result = add_diagrams(html, markdown, feoh_md::RenderTheme::GitHubLight);
        assert!(result.contains("data:image/png;base64,"));
        assert!(result.contains("copy.dataset.copySource=source"));
        assert!(result.contains("<!--FEOH_MERMAID_START-->"));
        assert!(result.contains("<pre lang=mermaid>"));
    }

    #[test]
    fn rejects_flowcharts_above_the_edge_limit() {
        let mut source = String::from("graph TD;A");
        for n in 0..501 {
            source.push_str(if n % 2 == 0 { " --> B" } else { " --> A" });
        }
        assert!(render(&source, feoh_md::RenderTheme::GitHubLight).is_none());
    }

    #[test]
    fn system_theme_contains_both_palettes() {
        let result = add_diagrams(
            "<!--FEOH_MERMAID_START-->",
            "```mermaid\ngraph TD\n  A --> B\n```\n",
            feoh_md::RenderTheme::System,
        );
        assert!(result.contains("media.matches?1:0"));
        let light = render("graph TD\n  A --> B\n", feoh_md::RenderTheme::GitHubLight).unwrap();
        let dark = render("graph TD\n  A --> B\n", feoh_md::RenderTheme::GitHubDark).unwrap();
        assert_ne!(light, dark);
        assert!(result.contains(&light));
        assert!(result.contains(&dark));
    }

    #[test]
    fn unsupported_diagram_keeps_original_html() {
        let html = "<pre lang=mermaid><code>not a diagram</code></pre><!--FEOH_MERMAID_START-->";
        let markdown = "```mermaid\nnot a diagram\n```\n";
        assert_eq!(
            add_diagrams(html, markdown, feoh_md::RenderTheme::GitHubLight),
            html
        );
    }

    #[test]
    fn integrates_with_actual_markdown_renderer() {
        let markdown = "# Example\n\n```mermaid\ngraph TD\n  A[Start] --> B[Finish]\n```\n";
        let page = feoh_md::render_document_with_options(
            markdown,
            std::path::Path::new("example.md"),
            feoh_md::RenderOptions {
                theme: feoh_md::RenderTheme::GitHubLight,
                heading_ids: true,
                copy_controls: true,
                button_mode: feoh_md::ButtonMode::IconsAndText,
            },
        )
        .unwrap();
        let html = add_diagrams(page.html(), markdown, feoh_md::RenderTheme::GitHubLight);
        assert!(html.contains("graph TD\\n  A[Start] --> B[Finish]\\n"));
        assert!(html.contains("data:image/png;base64,"));
        assert!(html.contains("feoh-copy-code"));
    }
}
