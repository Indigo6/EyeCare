use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

use crate::policy::{
    DEFAULT_AUTO_REST_SKIP_THRESHOLD, DEFAULT_CONFIRM_SKIP_THRESHOLD, MAX_SKIP_THRESHOLD,
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct AppConfig {
    pub work_minutes: u32,
    pub rest_seconds: u32,
    pub reminders_enabled: bool,
    pub leave_detection_enabled: bool,
    pub idle_threshold_seconds: u64,
    pub skip_when_fullscreen: bool,
    pub process_skip_enabled: bool,
    pub process_allowlist: Vec<String>,
    pub disable_skip: bool,
    pub ask_before_rest: bool,
    pub confirm_before_ending_rest: bool,
    pub show_reminder_feedback: bool,
    pub reminder_text: String,
    pub consecutive_skip_threshold: u32,
    pub auto_rest_skip_threshold: u32,
    pub theme_mode: String, // "system" | "light" | "dark"
    pub overlay_opacity: f64,
    pub language: String, // "zh" | "en"
    pub sound_enabled: bool,
    pub autostart_enabled: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            work_minutes: 20,
            rest_seconds: 20,
            reminders_enabled: true,
            leave_detection_enabled: true,
            idle_threshold_seconds: 300,
            skip_when_fullscreen: true,
            process_skip_enabled: false,
            process_allowlist: Vec::new(),
            disable_skip: false,
            ask_before_rest: true,
            confirm_before_ending_rest: true,
            show_reminder_feedback: true,
            reminder_text: String::new(),
            consecutive_skip_threshold: DEFAULT_CONFIRM_SKIP_THRESHOLD,
            auto_rest_skip_threshold: DEFAULT_AUTO_REST_SKIP_THRESHOLD,
            theme_mode: "system".to_string(),
            overlay_opacity: 0.92,
            language: "zh".to_string(),
            sound_enabled: true,
            autostart_enabled: false,
        }
    }
}

impl AppConfig {
    pub fn sanitize(&mut self) {
        self.work_minutes = self.work_minutes.clamp(1, 240);
        self.rest_seconds = self.rest_seconds.clamp(5, 3600);
        self.idle_threshold_seconds = self.idle_threshold_seconds.clamp(30, 3600);
        self.consecutive_skip_threshold = self.consecutive_skip_threshold.min(MAX_SKIP_THRESHOLD);
        self.auto_rest_skip_threshold = self.auto_rest_skip_threshold.min(MAX_SKIP_THRESHOLD);
        self.overlay_opacity = self.overlay_opacity.clamp(0.45, 1.0);
        if self.theme_mode != "system" && self.theme_mode != "light" && self.theme_mode != "dark" {
            self.theme_mode = "system".to_string();
        }
        if self.language != "zh" && self.language != "en" {
            self.language = "zh".to_string();
        }
        self.reminder_text = self.reminder_text.trim().to_string();
        self.process_allowlist = self
            .process_allowlist
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
    }

    pub fn load(path: &Path) -> Self {
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        let mut cfg: Self = serde_json::from_str(&raw).unwrap_or_default();
        cfg.sanitize();
        cfg
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_clamps_invalid_values() {
        let mut cfg = AppConfig {
            work_minutes: 0,
            rest_seconds: 99999,
            idle_threshold_seconds: 1,
            consecutive_skip_threshold: 42,
            auto_rest_skip_threshold: 99,
            theme_mode: "invalid".to_string(),
            overlay_opacity: 0.1,
            language: "jp".to_string(),
            ..AppConfig::default()
        };
        cfg.sanitize();
        assert_eq!(cfg.work_minutes, 1);
        assert_eq!(cfg.rest_seconds, 3600);
        assert_eq!(cfg.idle_threshold_seconds, 30);
        assert_eq!(cfg.consecutive_skip_threshold, 10);
        assert_eq!(cfg.auto_rest_skip_threshold, 10);
        assert_eq!(cfg.theme_mode, "system");
        assert_eq!(cfg.overlay_opacity, 0.45);
        assert_eq!(cfg.language, "zh");
    }
}
