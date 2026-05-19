use serde::{Deserialize, Serialize};
use ratatui::style::{Color, Style};
use std::fs;
use std::path::PathBuf;
use dirs::home_dir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorTheme {
    pub bg_color: String,
    pub text_color: String,
    pub cpu_color: String,
    pub memory_color: String,
    pub disk_read_color: String,
    pub disk_write_color: String,
    pub border_color: String,
    pub highlight_color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub refresh_rate: u64,
    pub theme: ColorTheme,
}

impl Default for ColorTheme {
    fn default() -> Self {
        Self {
            bg_color: "Black".to_string(),
            text_color: "White".to_string(),
            cpu_color: "Green".to_string(),
            memory_color: "Blue".to_string(),
            disk_read_color: "Cyan".to_string(),
            disk_write_color: "Yellow".to_string(),
            border_color: "Gray".to_string(),
            highlight_color: "LightGreen".to_string(),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            refresh_rate: 1000,
            theme: ColorTheme::default(),
        }
    }
}

impl ColorTheme {
    pub fn parse_color(&self, color_str: &str) -> Color {
        match color_str.to_lowercase().as_str() {
            "black" => Color::Black,
            "red" => Color::Red,
            "green" => Color::Green,
            "yellow" => Color::Yellow,
            "blue" => Color::Blue,
            "magenta" => Color::Magenta,
            "cyan" => Color::Cyan,
            "gray" => Color::Gray,
            "lightred" => Color::LightRed,
            "lightgreen" => Color::LightGreen,
            "lightyellow" => Color::LightYellow,
            "lightblue" => Color::LightBlue,
            "lightmagenta" => Color::LightMagenta,
            "lightcyan" => Color::LightCyan,
            "white" => Color::White,
            _ => Color::White,
        }
    }

    pub fn bg_style(&self) -> Style {
        Style::default().bg(self.parse_color(&self.bg_color))
    }

    pub fn text_style(&self) -> Style {
        Style::default().fg(self.parse_color(&self.text_color))
    }

    pub fn cpu_style(&self) -> Style {
        Style::default().fg(self.parse_color(&self.cpu_color))
    }

    pub fn memory_style(&self) -> Style {
        Style::default().fg(self.parse_color(&self.memory_color))
    }

    pub fn disk_read_style(&self) -> Style {
        Style::default().fg(self.parse_color(&self.disk_read_color))
    }

    pub fn disk_write_style(&self) -> Style {
        Style::default().fg(self.parse_color(&self.disk_write_color))
    }

    pub fn border_style(&self) -> Style {
        Style::default().fg(self.parse_color(&self.border_color))
    }

    pub fn highlight_style(&self) -> Style {
        Style::default().fg(self.parse_color(&self.highlight_color))
    }
}

impl Config {
    pub fn get_config_path() -> Option<PathBuf> {
        home_dir().map(|home| home.join(".sysmon-tui.toml"))
    }

    pub fn load() -> Self {
        if let Some(config_path) = Self::get_config_path() {
            if config_path.exists() {
                if let Ok(content) = fs::read_to_string(&config_path) {
                    if let Ok(config) = toml::from_str(&content) {
                        return config;
                    }
                }
            }
        }
        Self::default()
    }

    pub fn save_default(&self) -> std::io::Result<()> {
        if let Some(config_path) = Self::get_config_path() {
            let content = toml::to_string_pretty(self).unwrap_or_default();
            fs::write(config_path, content)?;
        }
        Ok(())
    }
}
