use comrak::{
    Options, markdown_to_html, markdown_to_html_with_plugins,
    options::Plugins,
    plugins::syntect::{SyntectAdapter, SyntectAdapterBuilder},
};
use std::sync::OnceLock;
use std::{
    collections::HashSet,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};
use url::Url;

const GITHUB_LIGHT: &str = include_str!("../assets/github-light.css");
const GITHUB_DARK: &str = include_str!("../assets/github-dark.css");
const MERMAID: &str = include_str!("../assets/mermaid.tiny.min.js");
static SYNTAX_ADAPTER: OnceLock<SyntectAdapter> = OnceLock::new();

// GFM tagfilter escapes the opening angle bracket on these raw HTML tags.
const GFM_TAGFILTER_TAGS: [&str; 9] = [
    "title",
    "textarea",
    "style",
    "xmp",
    "iframe",
    "noembed",
    "noframes",
    "script",
    "plaintext",
];

fn apply_gfm_tagfilter(html: &str) -> String {
    let mut output = String::with_capacity(html.len());
    let mut cursor = 0;
    let bytes = html.as_bytes();

    while let Some(relative_start) = html[cursor..].find('<') {
        let start = cursor + relative_start;
        output.push_str(&html[cursor..start]);

        let mut name_start = start + 1;
        if bytes.get(name_start) == Some(&b'/') {
            name_start += 1;
        }
        let mut name_end = name_start;
        while bytes.get(name_end).is_some_and(u8::is_ascii_alphabetic) {
            name_end += 1;
        }

        let tag_name = &html[name_start..name_end];
        let delimiter = bytes.get(name_end).copied();
        let is_tagfilter_tag = GFM_TAGFILTER_TAGS
            .iter()
            .any(|tag| tag.eq_ignore_ascii_case(tag_name));
        let has_tag_delimiter = delimiter.is_some_and(|byte| {
            byte.is_ascii_whitespace()
                || byte == b'>'
                || (byte == b'/' && bytes.get(name_end + 1) == Some(&b'>'))
        });

        if is_tagfilter_tag && has_tag_delimiter {
            output.push_str("&lt;");
        } else {
            output.push('<');
        }

        cursor = start + 1;
    }

    output.push_str(&html[cursor..]);
    output
}

#[derive(Clone, Copy, Debug)]
pub enum Theme {
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderTheme {
    System,
    GitHubLight,
    GitHubDark,
    GitLabLight,
    GitLabDark,
    VsCodeLight,
    VsCodeDark,
    ObsidianLight,
    ObsidianDark,
}

impl RenderTheme {
    pub fn is_dark(self) -> bool {
        matches!(
            self,
            Self::GitHubDark | Self::GitLabDark | Self::VsCodeDark | Self::ObsidianDark
        )
    }

    fn name(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::GitHubLight => "light",
            Self::GitHubDark => "dark",
            Self::GitLabLight => "gitlab-light",
            Self::GitLabDark => "gitlab-dark",
            Self::VsCodeLight => "vscode-light",
            Self::VsCodeDark => "vscode-dark",
            Self::ObsidianLight => "obsidian-light",
            Self::ObsidianDark => "obsidian-dark",
        }
    }

    fn colors(
        self,
    ) -> Option<(
        &'static str,
        &'static str,
        &'static str,
        &'static str,
        &'static str,
    )> {
        match self {
            Self::System => None,
            Self::GitHubLight | Self::GitHubDark => None,
            Self::GitLabLight => Some(("#ffffff", "#303030", "#626168", "#1068bf", "#f2f2f2")),
            Self::GitLabDark => Some(("#1f1f1f", "#d1d1d1", "#a4a3a8", "#73afea", "#2b2b2b")),
            Self::VsCodeLight => Some(("#ffffff", "#333333", "#6c6c6c", "#006ab1", "#f3f3f3")),
            Self::VsCodeDark => Some(("#1e1e1e", "#d4d4d4", "#9d9d9d", "#3794ff", "#252526")),
            Self::ObsidianLight => Some(("#ffffff", "#222222", "#707070", "#7857c5", "#f6f6f6")),
            Self::ObsidianDark => Some(("#1c1c1c", "#dadada", "#999999", "#a88bea", "#282828")),
        }
    }

    /// Colors used for the document background, text, muted text, links and code.
    #[doc(hidden)]
    pub fn palette(
        self,
    ) -> (
        &'static str,
        &'static str,
        &'static str,
        &'static str,
        &'static str,
    ) {
        match self {
            Self::System | Self::GitHubLight => {
                ("#ffffff", "#1f2328", "#656d76", "#0969da", "#f6f8fa")
            }
            Self::GitHubDark => ("#0d1117", "#e6edf3", "#9198a1", "#4493f8", "#151b23"),
            theme => theme.colors().expect("non-GitHub themes define a palette"),
        }
    }

    fn style(self) -> &'static str {
        match self {
            Self::System => "",
            Self::GitHubLight | Self::GitHubDark => "",
            Self::GitLabLight | Self::GitLabDark => {
                "body { font-family: 'GitLab Sans', -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif; } h1,h2 { font-weight: 600; } pre { border: 1px solid var(--border); }"
            }
            Self::VsCodeLight | Self::VsCodeDark => {
                "body { font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif; font-size: 14px; } h1,h2 { font-weight: 600; } pre { border-radius: 3px; }"
            }
            Self::ObsidianLight | Self::ObsidianDark => {
                "body { font-family: Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif; line-height: 1.65; } .markdown-body { max-width: 850px; } h1,h2,h3 { font-weight: 600; }"
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonMode {
    IconsAndText,
    IconsOnly,
    TextOnly,
}

impl ButtonMode {
    fn name(self) -> &'static str {
        match self {
            Self::IconsAndText => "icons-text",
            Self::IconsOnly => "icons",
            Self::TextOnly => "text",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RenderOptions {
    pub theme: RenderTheme,
    pub heading_ids: bool,
    pub copy_controls: bool,
    pub button_mode: ButtonMode,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderHeading {
    pub level: u8,
    pub id: String,
    pub title: String,
}

#[derive(Debug)]
pub struct RenderError(std::io::Error);
impl std::fmt::Display for RenderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for RenderError {}
impl From<std::io::Error> for RenderError {
    fn from(e: std::io::Error) -> Self {
        Self(e)
    }
}

pub struct RenderedPage {
    html: String,
    has_mermaid: bool,
    source: PathBuf,
    source_base_url: String,
}
impl RenderedPage {
    pub fn html(&self) -> &str {
        &self.html
    }
    pub fn has_mermaid(&self) -> bool {
        self.has_mermaid
    }

    pub fn headings(&self) -> Vec<RenderHeading> {
        let document =
            html5ever::parse_document(markup5ever_rcdom::RcDom::default(), Default::default())
                .one(self.html.as_str());
        let mut headings = Vec::new();
        collect_headings(&document.document, &mut headings);
        headings
    }

    pub fn export_to(&self, output: &Path) -> Result<(), RenderError> {
        let mut html = self.html.clone();
        let mut assets = Vec::new();
        let doc =
            html5ever::parse_document(markup5ever_rcdom::RcDom::default(), Default::default())
                .one(html.as_str());
        collect_images(&doc.document, &mut assets);
        let output_dir = output.parent().unwrap_or_else(|| Path::new("."));
        let stem = output
            .file_stem()
            .and_then(|v| v.to_str())
            .unwrap_or("document");
        let asset_dir = output_dir.join(format!("{stem}_assets"));
        let export_base = Url::from_directory_path(
            output_dir
                .canonicalize()
                .unwrap_or_else(|_| output_dir.to_path_buf()),
        )
        .map(|url| url.to_string())
        .unwrap_or_default();
        html = html.replace(
            &format!("<base href=\"{}\">", self.source_base_url),
            &format!("<base href=\"{export_base}\">"),
        );
        let mut substitutions = Vec::new();
        let mut handled = HashSet::new();
        for source in &assets {
            if !handled.insert(source.clone()) || is_remote_image(source) {
                continue;
            }
            let Some(path) = local_image_path(source, &self.source) else {
                substitutions.push((source.clone(), None));
                continue;
            };
            let Some(ext) = image_extension(&path)? else {
                substitutions.push((source.clone(), None));
                continue;
            };
            fs::create_dir_all(&asset_dir)?;
            let name = create_asset_without_overwrite(
                &asset_dir,
                &format!("image-{:04}.{ext}", handled.len()),
                |existing| files_match(&path, existing),
                |output| io::copy(&mut File::open(&path)?, output).map(|_| ()),
            )?;
            substitutions.push((source.clone(), Some(format!("{stem}_assets/{name}"))));
        }
        for (from, to) in substitutions {
            let old = format!("src=\"{}\"", escape_html_attribute(&from));
            let new = match to {
                Some(path) => format!("src=\"{path}\""),
                None => "data-feoh-missing-image=\"true\"".to_owned(),
            };
            html = html.replace(&old, &new);
        }
        if self.has_mermaid {
            fs::create_dir_all(&asset_dir)?;
            let name = create_asset_without_overwrite(
                &asset_dir,
                "mermaid.tiny.min.js",
                |existing| fs::read(existing).map(|bytes| bytes == MERMAID.as_bytes()),
                |output| output.write_all(MERMAID.as_bytes()),
            )?;
            let start = "<!--FEOH_MERMAID_START-->";
            let end = "<!--FEOH_MERMAID_END-->";
            if let (Some(from), Some(to)) = (html.find(start), html.find(end)) {
                html.replace_range(
                    from..to + end.len(),
                    &format!("<script src=\"{stem}_assets/{name}\"></script>"),
                );
            }
        }
        fs::write(output, html)?;
        Ok(())
    }
}

fn escape_html_attribute(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn is_remote_image(src: &str) -> bool {
    Url::parse(src)
        .ok()
        .is_some_and(|url| matches!(url.scheme(), "http" | "https" | "data"))
}

fn image_extension(path: &Path) -> io::Result<Option<&'static str>> {
    let mut file = File::open(path)?;
    let mut header = [0u8; 4096];
    let length = file.read(&mut header)?;
    let data = &header[..length];
    let extension = if data.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if data.starts_with(b"\xff\xd8\xff") {
        Some("jpg")
    } else if data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a") {
        Some("gif")
    } else if data.starts_with(b"BM") {
        Some("bmp")
    } else if data.starts_with(b"II*\0") || data.starts_with(b"MM\0*") {
        Some("tiff")
    } else if data.starts_with(b"\0\0\x01\0") {
        Some("ico")
    } else if data.len() >= 12 && &data[..4] == b"RIFF" && &data[8..12] == b"WEBP" {
        Some("webp")
    } else if data.len() >= 12
        && &data[4..8] == b"ftyp"
        && (data.windows(4).any(|part| part == b"avif")
            || data.windows(4).any(|part| part == b"avis"))
    {
        Some("avif")
    } else if std::str::from_utf8(data).ok().is_some_and(looks_like_svg) {
        Some("svg")
    } else {
        None
    };
    Ok(extension)
}

fn looks_like_svg(source: &str) -> bool {
    let source = source.trim_start_matches('\u{feff}').trim_start();
    let source = if source.starts_with("<?xml") {
        let Some(end) = source.find("?>") else {
            return false;
        };
        source[end + 2..].trim_start()
    } else {
        source
    };
    source.starts_with("<svg")
}

fn create_asset_without_overwrite<Matches, WriteContent>(
    dir: &Path,
    preferred: &str,
    matches: Matches,
    write_content: WriteContent,
) -> io::Result<String>
where
    Matches: Fn(&Path) -> io::Result<bool>,
    WriteContent: Fn(&mut File) -> io::Result<()>,
{
    let preferred_path = Path::new(preferred);
    let stem = preferred_path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("asset");
    let extension = preferred_path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("");
    for suffix in 0..u32::MAX {
        let name = if suffix == 0 {
            preferred.to_owned()
        } else if extension.is_empty() {
            format!("{stem}-{suffix}")
        } else {
            format!("{stem}-{suffix}.{extension}")
        };
        let destination = dir.join(&name);
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&destination)
        {
            Ok(mut output) => {
                if let Err(error) = write_content(&mut output) {
                    let _ = fs::remove_file(destination);
                    return Err(error);
                }
                output.flush()?;
                return Ok(name);
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                if matches(&destination)? {
                    return Ok(name);
                }
            }
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "could not select a unique export asset filename",
    ))
}

fn files_match(left: &Path, right: &Path) -> io::Result<bool> {
    let mut left = File::open(left)?;
    let mut right = File::open(right)?;
    let mut left_buffer = [0; 8192];
    let mut right_buffer = [0; 8192];
    loop {
        let left_len = left.read(&mut left_buffer)?;
        let right_len = right.read(&mut right_buffer)?;
        if left_len != right_len || left_buffer[..left_len] != right_buffer[..right_len] {
            return Ok(false);
        }
        if left_len == 0 {
            return Ok(true);
        }
    }
}

fn collect_images(node: &markup5ever_rcdom::Handle, out: &mut Vec<String>) {
    use markup5ever_rcdom::NodeData;
    if let NodeData::Element { name, attrs, .. } = &node.data
        && name.local.to_string() == "img"
        && let Some(src) = attrs
            .borrow()
            .iter()
            .find(|a| a.name.local.to_string() == "src")
    {
        out.push(src.value.to_string());
    }
    for child in node.children.borrow().iter() {
        collect_images(child, out);
    }
}

fn collect_headings(node: &markup5ever_rcdom::Handle, out: &mut Vec<RenderHeading>) {
    use markup5ever_rcdom::NodeData;
    if let NodeData::Element { name, attrs, .. } = &node.data {
        let tag = name.local.to_string();
        if let Some(level) = tag
            .strip_prefix('h')
            .and_then(|number| number.parse::<u8>().ok())
            .filter(|level| (1..=6).contains(level))
        {
            let attributes = attrs.borrow();
            if let Some(id) = attributes
                .iter()
                .find(|attribute| attribute.name.local.to_string() == "id")
                .map(|attribute| attribute.value.to_string())
            {
                let mut title = String::new();
                collect_text(node, &mut title);
                let title = title.trim().to_owned();
                if !title.is_empty() {
                    out.push(RenderHeading { level, id, title });
                }
            }
        }
    }
    for child in node.children.borrow().iter() {
        collect_headings(child, out);
    }
}

fn collect_text(node: &markup5ever_rcdom::Handle, out: &mut String) {
    use markup5ever_rcdom::NodeData;
    if let NodeData::Text { contents } = &node.data {
        out.push_str(&contents.borrow());
    }
    for child in node.children.borrow().iter() {
        collect_text(child, out);
    }
}

fn local_image_path(src: &str, source: &Path) -> Option<PathBuf> {
    let parsed = Url::parse(src).ok();
    let resolved = if let Some(url) = parsed {
        if matches!(url.scheme(), "http" | "https" | "data") {
            return None;
        }
        url
    } else {
        let parent = source.parent().unwrap_or_else(|| Path::new("."));
        let base = Url::from_directory_path(
            parent
                .canonicalize()
                .unwrap_or_else(|_| parent.to_path_buf()),
        )
        .ok()?;
        base.join(src).ok()?
    };
    if resolved.scheme() != "file" {
        return None;
    }
    resolved.to_file_path().ok()?.canonicalize().ok()
}

pub fn render_document(
    markdown: &str,
    source_path: &Path,
    theme: Theme,
) -> Result<RenderedPage, RenderError> {
    render_document_with_options(
        markdown,
        source_path,
        RenderOptions {
            theme: match theme {
                Theme::Light => RenderTheme::GitHubLight,
                Theme::Dark => RenderTheme::GitHubDark,
            },
            heading_ids: false,
            copy_controls: false,
            button_mode: ButtonMode::IconsAndText,
        },
    )
}

pub fn render_document_with_options(
    markdown: &str,
    source_path: &Path,
    render_options: RenderOptions,
) -> Result<RenderedPage, RenderError> {
    let mut options = Options::default();
    options.extension.table = true;
    options.extension.tasklist = true;
    options.extension.strikethrough = true;
    options.extension.autolink = true;
    options.extension.footnotes = true;
    if render_options.heading_ids {
        options.extension.header_id_prefix = Some(String::new());
    }
    options.render.r#unsafe = true;
    options.render.github_pre_lang = true;
    let raw = if has_language_fence(markdown) {
        let adapter = SYNTAX_ADAPTER.get_or_init(|| SyntectAdapterBuilder::new().css().build());
        let mut plugins = Plugins::default();
        plugins.render.codefence_syntax_highlighter = Some(adapter);
        markdown_to_html_with_plugins(markdown, &options, &plugins)
    } else {
        markdown_to_html(markdown, &options)
    };
    let raw = apply_gfm_tagfilter(&raw);
    let mut sanitizer = ammonia::Builder::default();
    sanitizer.add_tags(["input"]);
    sanitizer.add_tag_attributes("input", ["type", "checked", "disabled"]);
    for heading in ["h1", "h2", "h3", "h4", "h5", "h6"] {
        sanitizer.add_tag_attributes(heading, ["id"]);
    }
    sanitizer.add_allowed_classes("pre", ["syntax-highlighting"]);
    sanitizer.add_allowed_classes(
        "code",
        [
            "language-rust",
            "language-python",
            "language-javascript",
            "language-typescript",
            "language-json",
            "language-toml",
            "language-yaml",
            "language-bash",
            "language-sh",
            "language-c",
            "language-cpp",
            "language-go",
            "language-java",
            "language-ruby",
            "language-html",
            "language-css",
            "language-sql",
            "language-mermaid",
        ],
    );
    sanitizer.add_allowed_classes(
        "span",
        [
            "source",
            "rust",
            "python",
            "javascript",
            "typescript",
            "json",
            "toml",
            "yaml",
            "bash",
            "sh",
            "c",
            "cpp",
            "go",
            "java",
            "ruby",
            "html",
            "css",
            "sql",
            "meta",
            "function",
            "parameters",
            "punctuation",
            "definition",
            "begin",
            "end",
            "storage",
            "type",
            "keyword",
            "entity",
            "name",
            "string",
            "quoted",
            "single",
            "double",
            "constant",
            "numeric",
            "comment",
            "line",
            "operator",
            "variable",
            "property",
            "attribute",
            "tag",
            "delimiter",
            "boolean",
            "builtin",
            "support",
            "class",
            "struct",
            "enum",
            "namespace",
            "generic",
            "lifetime",
            "modifier",
            "control",
            "flow",
            "conditional",
            "repeat",
            "return",
            "macro",
            "escape",
            "format",
            "interpolation",
            "character",
            "symbol",
            "label",
            "special",
            "regex",
            "match",
            "arm",
            "other",
            "text",
            "normal",
            "identifier",
        ],
    );
    let mut sanitized = sanitizer.clean(&raw).to_string();
    if render_options.copy_controls {
        sanitized = add_copy_controls(&sanitized);
    }
    let has_mermaid = raw.contains("lang=\"mermaid\"") || raw.contains("language-mermaid");
    let theme_name = render_options.theme.name();
    let base_css = if render_options.theme.is_dark() {
        GITHUB_DARK
    } else {
        GITHUB_LIGHT
    };
    let css = match render_options.theme {
        RenderTheme::System => format!(
            "{GITHUB_LIGHT}\n@media (prefers-color-scheme: dark) {{{GITHUB_DARK}}}"
        ),
        theme => theme.colors().map_or_else(
            || base_css.to_owned(),
            |(background, foreground, muted, link, code)| {
                format!(
                    "{base_css}:root {{ color-scheme:{}; --bg:{background}; --fg:{foreground}; --muted:{muted}; --border:{muted}66; --link:{link}; --code:{code}; }} .syntax-highlighting .k,.syntax-highlighting .kd,.syntax-highlighting .kn,.syntax-highlighting .keyword,.syntax-highlighting .storage {{ color:{link}; }} .syntax-highlighting .s,.syntax-highlighting .s1,.syntax-highlighting .s2,.syntax-highlighting .string,.syntax-highlighting .character {{ color:{foreground}; }} .syntax-highlighting .n,.syntax-highlighting .nf,.syntax-highlighting .entity.name.function,.syntax-highlighting .support.function,.syntax-highlighting .constant.numeric,.syntax-highlighting .constant.language {{ color:{link}; }} .syntax-highlighting .comment,.syntax-highlighting .c,.syntax-highlighting .c1,.syntax-highlighting .cm {{ color:{muted}; }} {}",
                    if render_options.theme.is_dark() { "dark" } else { "light" },
                    render_options.theme.style()
                )
            },
        ),
    };
    let mermaid_theme_options = if render_options.copy_controls
        && render_options.theme == RenderTheme::System
    {
        "theme:'base',themeVariables:(()=>{const p=getComputedStyle(document.documentElement);return{primaryColor:p.getPropertyValue('--code'),primaryTextColor:p.getPropertyValue('--fg'),primaryBorderColor:p.getPropertyValue('--muted'),lineColor:p.getPropertyValue('--link'),secondaryColor:p.getPropertyValue('--bg'),tertiaryColor:p.getPropertyValue('--code'),background:p.getPropertyValue('--bg')}})(),".to_owned()
    } else if render_options.copy_controls {
        let (background, foreground, muted, link, code) = render_options.theme.palette();
        format!(
            "theme:'{}',themeVariables:{{primaryColor:'{code}',primaryTextColor:'{foreground}',primaryBorderColor:'{muted}',lineColor:'{link}',secondaryColor:'{background}',tertiaryColor:'{code}',background:'{background}'}},",
            if render_options.theme.is_dark() {
                "dark"
            } else {
                "default"
            }
        )
    } else {
        String::new()
    };
    let mermaid_script = if has_mermaid {
        format!(
            "<!--FEOH_MERMAID_START--><script>{MERMAID}</script><!--FEOH_MERMAID_END--><script>document.querySelectorAll('pre[lang=mermaid] > code,pre > code.language-mermaid').forEach(c=>{{const d=document.createElement('div');d.className='mermaid';d.dataset.source=c.textContent;d.textContent=c.textContent;const pre=c.parentElement;const block=pre.parentElement;const copy=block.querySelector('.feoh-copy-code');if(copy){{copy.dataset.copySource=c.textContent;block.className='feoh-code-block feoh-diagram';block.append(copy,d);pre.remove()}}else pre.replaceWith(d)}});mermaid.initialize({{startOnLoad:false,securityLevel:'strict',{mermaid_theme_options}maxTextSize:65536,maxEdges:500}});mermaid.run({{querySelector:'.mermaid'}}).catch(()=>document.querySelectorAll('.mermaid').forEach(d=>{{d.textContent=d.dataset.source||'Diagram could not be rendered';d.className='mermaid-error'}}));</script>"
        )
    } else {
        String::new()
    };
    let base_url = source_path
        .canonicalize()
        .ok()
        .and_then(|path| Url::from_file_path(path).ok())
        .or_else(|| {
            let parent = source_path.parent().unwrap_or_else(|| Path::new("."));
            Url::from_directory_path(
                parent
                    .canonicalize()
                    .unwrap_or_else(|_| parent.to_path_buf()),
            )
            .ok()
        })
        .map(|url| url.to_string())
        .unwrap_or_default();
    let copy_script = if render_options.copy_controls {
        "<script>document.querySelectorAll('.feoh-copy-code').forEach(button=>button.addEventListener('click',async()=>{const code=button.parentElement.querySelector('code');const diagram=button.parentElement.querySelector('.mermaid');const text=button.dataset.copySource||(code?code.textContent:(diagram?diagram.dataset.source:button.parentElement.textContent));try{await navigator.clipboard.writeText(text)}catch{const area=document.createElement('textarea');area.value=text;area.style.position='fixed';area.style.opacity='0';document.body.append(area);area.select();document.execCommand('copy');area.remove()}clearTimeout(button._copyReset);button.dataset.copied='true';button.querySelector('.feoh-copy-label').textContent='Copied';button._copyReset=setTimeout(()=>{button.dataset.copied='false';button.querySelector('.feoh-copy-label').textContent='Copy'},1200)}));</script>"
    } else {
        ""
    };
    let copy_css = if render_options.copy_controls {
        let light = "--feoh-copy-active-bg:#e8f1fd; --feoh-copy-active-fg:#1e5fa7; --feoh-copy-active-border:#3d7dc0;";
        let dark = "--feoh-copy-active-bg:#203c5b; --feoh-copy-active-fg:#a9d0ff; --feoh-copy-active-border:#68a5e8;";
        let active_colors = match render_options.theme {
            RenderTheme::System => format!(
                ":root {{{light}}} @media(prefers-color-scheme:dark) {{ :root {{{dark}}} }}"
            ),
            theme if theme.is_dark() => format!(":root {{{dark}}}"),
            _ => format!(":root {{{light}}}"),
        };
        format!(
            "{active_colors} .feoh-code-block {{ position:relative; display:block; margin:16px 0; overflow:hidden; color:var(--fg); background:var(--code); border:1px solid var(--border); border-radius:8px; }} .feoh-code-block pre {{ display:block; visibility:visible; min-height:1.5em; margin:0; padding:44px 18px 18px; overflow:auto; color:var(--fg); background:var(--code); border-radius:0; }} .feoh-code-block pre code {{ display:block; color:var(--fg); background:transparent; }} .feoh-copy-code {{ position:absolute; z-index:1; top:8px; right:8px; box-sizing:border-box; display:inline-flex; align-items:center; justify-content:center; gap:6px; width:88px; height:29px; padding:0 10px; color:var(--muted); background:var(--bg); border:1px solid var(--border); border-radius:6px; cursor:pointer; font:500 11px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif; transition:background .12s,border-color .12s,color .12s; }} .feoh-copy-code:hover {{ color:#ffffff; background:#3775b5; border-color:#73a5d7; }} .feoh-copy-icon {{ position:relative; display:block; flex:none; width:16px; height:16px; }} .feoh-copy-icon::before,.feoh-copy-icon::after {{ content:\"\"; position:absolute; width:8px; height:10px; border:1.5px solid currentColor; border-radius:2px; background:var(--bg); }} .feoh-copy-icon::before {{ left:2px; top:4px; }} .feoh-copy-icon::after {{ left:6px; top:2px; }} .feoh-copy-code[data-copied=true] .feoh-copy-icon::before {{ content:\"✓\"; left:0; top:0; width:16px; height:16px; border:0; border-radius:0; background:transparent; font:700 14px/16px -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif; text-align:center; }} .feoh-copy-code[data-copied=true] .feoh-copy-icon::after {{ display:none; }} .feoh-copy-label {{ display:block; flex:none; width:44px; line-height:1; text-align:center; white-space:nowrap; }} .feoh-copy-code[data-copied=true] {{ color:var(--feoh-copy-active-fg); background:var(--feoh-copy-active-bg); border-color:var(--feoh-copy-active-border); }} [data-button-mode=icons] .feoh-button-text {{ display:none; }} [data-button-mode=text] .feoh-button-icon {{ display:none; }}"
        )
    } else {
        String::new()
    };
    let button_mode_attribute = if render_options.copy_controls {
        format!(
            " data-button-mode=\"{}\"",
            render_options.button_mode.name()
        )
    } else {
        String::new()
    };
    let html = format!(
        "<!doctype html><html lang=\"en\" data-theme=\"{theme_name}\"{button_mode_attribute}><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data: https: http: file:; style-src 'unsafe-inline'; script-src 'self' 'unsafe-inline';\"><base href=\"{base_url}\"><title>Markdown preview</title><style>{css}{copy_css}</style></head><body><article class=\"markdown-body\">{sanitized}</article>{mermaid_script}{copy_script}</body></html>"
    );
    Ok(RenderedPage {
        html,
        has_mermaid,
        source: source_path.to_path_buf(),
        source_base_url: base_url,
    })
}

fn add_copy_controls(html: &str) -> String {
    let mut output = String::with_capacity(html.len() + 256);
    let mut cursor = 0;
    while let Some(relative_start) = html[cursor..].find("<pre") {
        let start = cursor + relative_start;
        let Some(relative_end) = html[start..].find('>') else {
            break;
        };
        let content_start = start + relative_end + 1;
        let Some(relative_close) = html[content_start..].find("</pre>") else {
            break;
        };
        output.push_str(&html[cursor..start]);
        output.push_str("<div class=\"feoh-code-block\"><button type=\"button\" class=\"feoh-copy-code\" aria-label=\"Copy code\" title=\"Copy code\"><span class=\"feoh-button-icon feoh-copy-icon\" aria-hidden=\"true\"></span><span class=\"feoh-button-text feoh-copy-label\">Copy</span></button>");
        let block_end = content_start + relative_close + "</pre>".len();
        output.push_str(&html[start..block_end]);
        output.push_str("</div>");
        cursor = block_end;
    }
    output.push_str(&html[cursor..]);
    output
}

fn has_language_fence(markdown: &str) -> bool {
    markdown.lines().any(|line| {
        let line = line.trim_start();
        let marker = if line.starts_with("```") {
            "```"
        } else if line.starts_with("~~~") {
            "~~~"
        } else {
            return false;
        };
        let info = line[marker.len()..].split_whitespace().next().unwrap_or("");
        !info.is_empty() && !info.eq_ignore_ascii_case("mermaid")
    })
}

use html5ever::tendril::TendrilSink;
