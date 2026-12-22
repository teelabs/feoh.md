#[cfg(test)]
mod tests {
    use std::path::Path;

    use feoh_md::ButtonMode;
    use url::Url;

    use super::{Settings, ThemeChoice, TocSide};

    #[test]
    fn settings_round_trip_through_a_durable_file() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.conf");
        let settings = Settings {
            theme: ThemeChoice::ObsidianDark,
            toc_visible: false,
            toc_side: TocSide::Right,
            button_mode: ButtonMode::TextOnly,
            recent_files: Vec::new(),
        };

        settings.save_to(&path).unwrap();

        assert_eq!(Settings::load_from(&path), settings);
    }

    #[test]
    fn malformed_values_fall_back_to_safe_defaults() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.conf");
        std::fs::write(
            &path,
            "theme=unknown\ntoc_visible=maybe\ntoc_side=below\nbutton_mode=wide\n",
        )
        .unwrap();

        assert_eq!(Settings::load_from(&path), Settings::default());
    }

    #[test]
    fn missing_settings_file_uses_defaults_without_creating_a_file() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("missing.conf");

        assert_eq!(Settings::load_from(&path), Settings::default());
        assert!(!Path::new(&path).exists());
    }

    #[test]
    fn theme_choice_indices_cover_system_and_all_named_light_dark_presets() {
        assert_eq!(ThemeChoice::from_index(0), ThemeChoice::System);
        assert_eq!(
            Settings::default().theme.render_theme(),
            feoh_md::RenderTheme::System
        );
        assert_eq!(
            ThemeChoice::from_index(3).render_theme(),
            feoh_md::RenderTheme::GitLabLight
        );
        assert_eq!(
            ThemeChoice::from_index(4).render_theme(),
            feoh_md::RenderTheme::GitLabDark
        );
        assert_eq!(
            ThemeChoice::from_index(5).render_theme(),
            feoh_md::RenderTheme::VsCodeLight
        );
        assert_eq!(
            ThemeChoice::from_index(6).render_theme(),
            feoh_md::RenderTheme::VsCodeDark
        );
        assert_eq!(
            ThemeChoice::from_index(7).render_theme(),
            feoh_md::RenderTheme::ObsidianLight
        );
        assert_eq!(
            ThemeChoice::from_index(8).render_theme(),
            feoh_md::RenderTheme::ObsidianDark
        );
        assert_eq!(ThemeChoice::ObsidianDark.index(), 8);
    }

    #[test]
    fn recent_files_persist_in_mru_order_with_a_five_item_limit() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.conf");
        let mut settings = Settings::default();
        let files: Vec<_> = (0..7)
            .map(|index| directory.path().join(format!("file-{index}.md")))
            .collect();

        for file in &files {
            std::fs::write(file, "# Document").unwrap();
            settings.record_recent_file(file);
        }
        settings.record_recent_file(&files[5]);
        settings.save_to(&path).unwrap();

        let loaded = Settings::load_from(&path);
        assert_eq!(loaded.recent_files.len(), 5);
        assert_eq!(
            Url::parse(&loaded.recent_files[0])
                .unwrap()
                .to_file_path()
                .unwrap(),
            files[5]
        );
        assert_eq!(
            loaded.recent_files[1],
            Url::from_file_path(&files[6]).unwrap().to_string()
        );
        assert_eq!(loaded.recent_files, settings.recent_files);
    }

    #[test]
    fn older_settings_without_recent_files_keep_existing_defaults() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.conf");
        std::fs::write(
            &path,
            "theme=github-dark\ntoc_visible=false\ntoc_side=right\nbutton_mode=text\n",
        )
        .unwrap();

        let settings = Settings::load_from(&path);
        assert_eq!(settings.theme, ThemeChoice::GitHubDark);
        assert!(!settings.toc_visible);
        assert_eq!(settings.toc_side, TocSide::Right);
        assert_eq!(settings.button_mode, ButtonMode::TextOnly);
        assert!(settings.recent_files.is_empty());
    }
}
use std::path::{Path, PathBuf};

use feoh_md::{ButtonMode, RenderTheme};
use url::Url;

const MAX_RECENT_FILES: usize = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeChoice {
    #[default]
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

impl ThemeChoice {
    pub fn from_index(index: i32) -> Self {
        match index {
            1 => Self::GitHubLight,
            2 => Self::GitHubDark,
            3 => Self::GitLabLight,
            4 => Self::GitLabDark,
            5 => Self::VsCodeLight,
            6 => Self::VsCodeDark,
            7 => Self::ObsidianLight,
            8 => Self::ObsidianDark,
            _ => Self::System,
        }
    }

    pub fn index(self) -> i32 {
        match self {
            Self::System => 0,
            Self::GitHubLight => 1,
            Self::GitHubDark => 2,
            Self::GitLabLight => 3,
            Self::GitLabDark => 4,
            Self::VsCodeLight => 5,
            Self::VsCodeDark => 6,
            Self::ObsidianLight => 7,
            Self::ObsidianDark => 8,
        }
    }

    pub fn render_theme(self) -> RenderTheme {
        match self {
            Self::System => RenderTheme::System,
            Self::GitHubLight => RenderTheme::GitHubLight,
            Self::GitHubDark => RenderTheme::GitHubDark,
            Self::GitLabLight => RenderTheme::GitLabLight,
            Self::GitLabDark => RenderTheme::GitLabDark,
            Self::VsCodeLight => RenderTheme::VsCodeLight,
            Self::VsCodeDark => RenderTheme::VsCodeDark,
            Self::ObsidianLight => RenderTheme::ObsidianLight,
            Self::ObsidianDark => RenderTheme::ObsidianDark,
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::GitHubLight => "github-light",
            Self::GitHubDark => "github-dark",
            Self::GitLabLight => "gitlab-light",
            Self::GitLabDark => "gitlab-dark",
            Self::VsCodeLight => "vscode-light",
            Self::VsCodeDark => "vscode-dark",
            Self::ObsidianLight => "obsidian-light",
            Self::ObsidianDark => "obsidian-dark",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "system" => Self::System,
            "github-light" => Self::GitHubLight,
            "github-dark" => Self::GitHubDark,
            "gitlab-light" => Self::GitLabLight,
            "gitlab-dark" => Self::GitLabDark,
            "vscode-light" => Self::VsCodeLight,
            "vscode-dark" => Self::VsCodeDark,
            "obsidian-light" => Self::ObsidianLight,
            "obsidian-dark" => Self::ObsidianDark,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TocSide {
    Left,
    Right,
}

pub fn button_mode_from_index(index: i32) -> ButtonMode {
    match index {
        1 => ButtonMode::IconsOnly,
        2 => ButtonMode::TextOnly,
        _ => ButtonMode::IconsAndText,
    }
}

impl TocSide {
    fn key(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "left" => Some(Self::Left),
            "right" => Some(Self::Right),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub theme: ThemeChoice,
    pub toc_visible: bool,
    pub toc_side: TocSide,
    pub button_mode: ButtonMode,
    pub recent_files: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemeChoice::System,
            toc_visible: true,
            toc_side: TocSide::Left,
            button_mode: ButtonMode::IconsAndText,
            recent_files: Vec::new(),
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        config_path().map_or_else(Self::default, |path| Self::load_from(&path))
    }

    pub fn save(&self) -> Result<(), String> {
        let path = config_path()
            .ok_or_else(|| "no per-user configuration directory is available".to_owned())?;
        self.save_to(&path)
    }

    fn load_from(path: &Path) -> Self {
        let Ok(contents) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        let mut settings = Self::default();
        let mut recent_files = Vec::new();
        for line in contents.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            match key {
                "theme" => settings.theme = ThemeChoice::parse(value).unwrap_or_default(),
                "toc_visible" => settings.toc_visible = value.parse().unwrap_or(true),
                "toc_side" => settings.toc_side = TocSide::parse(value).unwrap_or(TocSide::Left),
                "button_mode" => {
                    settings.button_mode = match value {
                        "icons-text" => ButtonMode::IconsAndText,
                        "icons" => ButtonMode::IconsOnly,
                        "text" => ButtonMode::TextOnly,
                        _ => ButtonMode::IconsAndText,
                    }
                }
                "recent_file" => {
                    if let Ok(url) = Url::parse(value)
                        && url.scheme() == "file"
                        && url.to_file_path().is_ok()
                    {
                        recent_files.push(url.to_string());
                    }
                }
                _ => {}
            }
        }
        settings.recent_files = normalize_recent_files(recent_files);
        settings
    }

    pub fn record_recent_file(&mut self, path: &Path) {
        let path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let Ok(url) = Url::from_file_path(path) else {
            return;
        };
        let mut recent_files = vec![url.to_string()];
        recent_files.extend(self.recent_files.iter().cloned());
        self.recent_files = normalize_recent_files(recent_files);
    }

    fn save_to(&self, path: &Path) -> Result<(), String> {
        let parent = path
            .parent()
            .ok_or_else(|| "settings path has no parent directory".to_owned())?;
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("could not create settings directory: {error}"))?;
        let mut contents = format!(
            "theme={}\ntoc_visible={}\ntoc_side={}\nbutton_mode={}\n",
            self.theme.key(),
            self.toc_visible,
            self.toc_side.key(),
            match self.button_mode {
                ButtonMode::IconsAndText => "icons-text",
                ButtonMode::IconsOnly => "icons",
                ButtonMode::TextOnly => "text",
            }
        );
        for recent_file in &self.recent_files {
            contents.push_str("recent_file=");
            contents.push_str(recent_file);
            contents.push('\n');
        }
        std::fs::write(path, contents).map_err(|error| format!("could not save settings: {error}"))
    }
}

fn normalize_recent_files(files: Vec<String>) -> Vec<String> {
    let mut recent = Vec::with_capacity(MAX_RECENT_FILES);
    for file in files {
        if !recent.iter().any(|known| known == &file) {
            recent.push(file);
            if recent.len() == MAX_RECENT_FILES {
                break;
            }
        }
    }
    recent
}

fn config_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);

    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join("Library/Application Support"));

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")));

    base.map(|base| base.join("feoh.md").join("settings.conf"))
}
