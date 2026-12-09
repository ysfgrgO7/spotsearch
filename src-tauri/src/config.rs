use directories::BaseDirs;
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct ThemeColors {
    pub bg_color: String,
    pub text_color: String,
    pub text_dim: String,
    pub accent_bg: String,
    pub accent_bar: String,
    pub glow_color: String,
    pub border_radius: u32,
    pub backdrop_blur: u32,
    pub transparency: u32,
}

impl Default for ThemeColors {
    fn default() -> Self {
        Self {
            bg_color: "#181a24".to_string(),
            text_color: "#f8fafc".to_string(),
            text_dim: "#94a3b8".to_string(),
            accent_bg: "rgba(99, 102, 241, 0.16)".to_string(),
            accent_bar: "#6366f1".to_string(),
            glow_color: "rgba(99, 102, 241, 0.25)".to_string(),
            border_radius: 14,
            backdrop_blur: 20,
            transparency: 15,
        }
    }
}

fn default_hide_on_blur() -> bool {
    true
}

fn default_enable_shortcut() -> bool {
    false
}

fn default_shortcut() -> String {
    "Alt+Shift+Space".to_string()
}

fn default_web_browser() -> String {
    "default".to_string()
}

fn default_web_search_template() -> String {
    "https://www.google.com/search?q={query}".to_string()
}

fn default_terminal() -> String {
    "default".to_string()
}

fn default_terminal_apps() -> Vec<String> {
    vec![
        "vim".to_string(),
        "neovim".to_string(),
        "nvim".to_string(),
        "btop".to_string(),
        "htop".to_string(),
        "nano".to_string(),
        "less".to_string(),
        "ranger".to_string(),
    ]
}

fn default_enable_ai_indexing() -> bool {
    true
}

fn default_autostart() -> bool {
    false
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct AppConfig {
    pub theme: ThemeColors,
    pub search_paths: Vec<String>,
    pub excluded_dirs: Vec<String>,
    pub excluded_extensions: Vec<String>,
    pub max_depth: usize,
    #[serde(default = "default_hide_on_blur")]
    pub hide_on_blur: bool,
    #[serde(default = "default_enable_shortcut")]
    pub enable_shortcut: bool,
    #[serde(default = "default_shortcut")]
    pub shortcut: String,
    #[serde(default = "default_web_browser")]
    pub web_browser: String,
    #[serde(default = "default_web_search_template")]
    pub web_search_template: String,
    #[serde(default = "default_terminal")]
    pub terminal: String,
    #[serde(default = "default_terminal_apps")]
    pub terminal_apps: Vec<String>,
    #[serde(default = "default_enable_ai_indexing")]
    pub enable_ai_indexing: bool,
    #[serde(default = "default_autostart")]
    pub autostart: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        let home_dir = BaseDirs::new()
            .map(|b| b.home_dir().to_string_lossy().to_string())
            .or_else(|| std::env::var("HOME").ok())
            .unwrap_or_else(|| ".".to_string());

        Self {
            theme: ThemeColors::default(),
            search_paths: vec![home_dir],
            excluded_dirs: vec![
                "AppData",
                "Application Data",
                "Local Settings",
                "$Recycle.Bin",
                "$RECYCLE.BIN",
                "System Volume Information",
                "Searches",
                "Tracing",
                "ProgramData",
                "node_modules",
                ".git",
                ".cache",
                ".cargo",
                ".npm",
                ".rustup",
                "target",
                "Trash",
                ".local",
                ".config",
                ".mozilla",
                ".thunderbird",
                "__pycache__",
                ".pycache",
                ".venv",
                "venv",
                "env",
                ".env",
                ".tox",
                ".mypy_cache",
                ".pytest_cache",
                ".ruff_cache",
                "dist",
                "build",
                ".next",
                ".nuxt",
                ".svelte-kit",
                ".gradle",
                ".m2",
                ".ivy2",
                "vendor",
                "bower_components",
                ".steam",
                ".wine",
                "snap",
                ".thumbnails",
                ".Trash-1000",
                ".antigravity",
                ".antigravity-ide",
                ".gemini",
                ".copilot",
                ".vscode",
                ".vscode-shared",
                ".redhat",
                "Cookies",
                "NetHood",
                "PrintHood",
                "Recent",
                "SendTo",
                "Templates",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            excluded_extensions: vec![
                "o", "so", "a", "dylib", "pyc", "pyo", "class", "jar", "lock", "log", "tmp", "swp",
                "swo", "min.js", "min.css", "map", "whl", "egg-info",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            max_depth: 7,
            hide_on_blur: true,
            enable_shortcut: default_enable_shortcut(),
            shortcut: default_shortcut(),
            web_browser: default_web_browser(),
            web_search_template: default_web_search_template(),
            terminal: default_terminal(),
            terminal_apps: default_terminal_apps(),
            enable_ai_indexing: default_enable_ai_indexing(),
            autostart: default_autostart(),
        }
    }
}

impl AppConfig {
    pub fn load() -> Self {
        let default_config = Self::default();
        let base_dirs = match BaseDirs::new() {
            Some(dirs) => dirs,
            None => return default_config,
        };

        let config_dir = base_dirs.config_dir().join("spotsearch");
        let config_path = config_dir.join("config.json");

        if config_path.exists() {
            if let Ok(content) = fs::read_to_string(&config_path) {
                if let Ok(user_config) = serde_json::from_str::<AppConfig>(&content) {
                    // Rust config.rs holds the primary authority defaults.
                    // Return user config merged with Rust defaults.
                    return user_config;
                }
            }
        }

        let _ = default_config.save();
        default_config
    }

    pub fn save(&self) -> Result<(), std::io::Error> {
        let base_dirs = match BaseDirs::new() {
            Some(dirs) => dirs,
            None => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    "Could not find home directory",
                ))
            }
        };

        let config_dir = base_dirs.config_dir().join("spotsearch");
        if !config_dir.exists() {
            fs::create_dir_all(&config_dir)?;
        }

        let config_path = config_dir.join("config.json");
        let content = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;
        fs::write(config_path, content)?;
        Ok(())
    }
}
