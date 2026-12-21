#[cfg(test)]
mod tests {
    use std::path::Path;

    use feoh_md::ButtonMode;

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
}
use std::path::{Path, PathBuf};

use feoh_md::{ButtonMode, RenderTheme};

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub theme: ThemeChoice,
    pub toc_visible: bool,
    pub toc_side: TocSide,
    pub button_mode: ButtonMode,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemeChoice::System,
            toc_visible: true,
            toc_side: TocSide::Left,
            button_mode: ButtonMode::IconsAndText,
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
                _ => {}
            }
        }
        settings
    }

    fn save_to(&self, path: &Path) -> Result<(), String> {
        let parent = path
            .parent()
            .ok_or_else(|| "settings path has no parent directory".to_owned())?;
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("could not create settings directory: {error}"))?;
        let contents = format!(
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
        std::fs::write(path, contents).map_err(|error| format!("could not save settings: {error}"))
    }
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
