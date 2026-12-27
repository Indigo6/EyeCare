use std::collections::HashSet;

pub const MAX_SKIP_THRESHOLD: u32 = 10;
pub const MIN_SHORT_REST_SECONDS: u32 = 10;
pub const DEFAULT_CONFIRM_SKIP_THRESHOLD: u32 = 2;
pub const DEFAULT_AUTO_REST_SKIP_THRESHOLD: u32 = 4;

pub const DEFAULT_REST_TIPS_ZH: &[&str] = &[
    "身体健康比工作重要哦～起身活动活动，眺望远处休息休息眼睛吧！",
    "把视线移向至少 6 米外的固定目标，慢慢完整地眨眼 10 次，滋润泪膜。",
    "离开屏幕 20 秒：先闭眼深呼吸 3 次，再向窗外远方放松睫状肌。",
    "让眼球顺时针、逆时针各缓慢画圈 3 次，随后起身伸展肩颈。",
    "站起来喝口水，看看远处的绿植或建筑轮廓，缓解连续盯屏疲劳。",
];

pub const DEFAULT_REST_TIPS_EN: &[&str] = &[
    "Your health matters more than work. Stand up and look into the distance!",
    "Focus on a fixed object at least 20 ft (6 m) away and slowly blink 10 times.",
    "Step away for 20 seconds: close your eyes, take 3 deep breaths, then look outside.",
    "Gently roll your eyes clockwise and counter-clockwise 3 times, then stretch your neck.",
    "Take a sip of water and look at distant greenery or buildings to relax eye strain.",
];

pub const MEETING_PROCESS_PRESETS: &[&str] = &[
    "Zoom",
    "zoom.us",
    "wemeetapp",
    "TencentMeeting",
    "ms-teams",
    "Microsoft Teams",
    "Teams",
    "Feishu",
    "Lark",
    "DingTalk",
    "FaceTime",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipDecision {
    Allow,
    Confirm,
    AutoShortRest,
}

pub fn clamp_threshold(value: u32) -> u32 {
    value.min(MAX_SKIP_THRESHOLD)
}

pub fn decide_skip(consecutive_skips: u32, confirm_threshold: u32, auto_rest_threshold: u32) -> SkipDecision {
    let attempt = consecutive_skips.saturating_add(1);
    let safe_auto = clamp_threshold(auto_rest_threshold);
    let safe_confirm = clamp_threshold(confirm_threshold);
    if safe_auto > 0 && attempt >= safe_auto {
        SkipDecision::AutoShortRest
    } else if safe_confirm > 0 && attempt >= safe_confirm {
        SkipDecision::Confirm
    } else {
        SkipDecision::Allow
    }
}

pub fn short_rest_seconds(normal_rest_seconds: u32) -> u32 {
    if normal_rest_seconds == 0 {
        return MIN_SHORT_REST_SECONDS;
    }
    let half = normal_rest_seconds / 2;
    normal_rest_seconds.min(half.max(MIN_SHORT_REST_SECONDS))
}

/// Scales break duration at 90 seconds per 30 minutes of recorded work (1s per 20s),
/// rounding up to the nearest whole second, and never below `minimum_rest_seconds`.
pub fn recommended_rest_seconds(known_work_seconds: u64, minimum_rest_seconds: u32) -> u32 {
    let scaled = known_work_seconds.saturating_add(19) / 20;
    let clamped = scaled.min(u32::MAX as u64) as u32;
    clamped.max(minimum_rest_seconds)
}

pub fn resolve_tip(configured: &str, language: &str, rotation_index: usize) -> String {
    let trimmed = configured.trim();
    if !trimmed.is_empty()
        && trimmed != DEFAULT_REST_TIPS_ZH[0]
        && trimmed != DEFAULT_REST_TIPS_EN[0]
    {
        return trimmed.to_string();
    }
    let tips = if language == "en" {
        DEFAULT_REST_TIPS_EN
    } else {
        DEFAULT_REST_TIPS_ZH
    };
    tips[rotation_index % tips.len()].to_string()
}

pub fn merge_unique_processes(existing: &[String], presets: &[&str]) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for item in existing {
        let trimmed = item.trim();
        if !trimmed.is_empty() && seen.insert(trimmed.to_ascii_lowercase()) {
            result.push(trimmed.to_string());
        }
    }
    for item in presets {
        let trimmed = item.trim();
        if !trimmed.is_empty() && seen.insert(trimmed.to_ascii_lowercase()) {
            result.push(trimmed.to_string());
        }
    }
    result
}

pub fn is_idle_away(idle_seconds: Option<u64>, threshold_seconds: u64) -> bool {
    match idle_seconds {
        Some(secs) => secs >= threshold_seconds,
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skip_policy_transitions() {
        assert_eq!(decide_skip(0, 2, 4), SkipDecision::Allow);
        assert_eq!(decide_skip(1, 2, 4), SkipDecision::Confirm);
        assert_eq!(decide_skip(2, 2, 4), SkipDecision::Confirm);
        assert_eq!(decide_skip(3, 2, 4), SkipDecision::AutoShortRest);
        assert_eq!(decide_skip(5, 0, 0), SkipDecision::Allow);
        assert_eq!(decide_skip(0, 0, 1), SkipDecision::AutoShortRest);
        assert_eq!(decide_skip(1, 3, 2), SkipDecision::AutoShortRest);
    }

    #[test]
    fn short_rest_calculation() {
        assert_eq!(short_rest_seconds(20), 10);
        assert_eq!(short_rest_seconds(60), 30);
        assert_eq!(short_rest_seconds(12), 10);
        assert_eq!(short_rest_seconds(8), 8);
        assert_eq!(short_rest_seconds(0), 10);
    }

    #[test]
    fn recommended_rest_scales_90s_per_30m() {
        assert_eq!(recommended_rest_seconds(0, 20), 20);
        assert_eq!(recommended_rest_seconds(1, 20), 20);
        assert_eq!(recommended_rest_seconds(401, 20), 21);
        assert_eq!(recommended_rest_seconds(1800, 20), 90);
        assert_eq!(recommended_rest_seconds(2700, 20), 135);
        assert_eq!(recommended_rest_seconds(3600, 20), 180);
        assert_eq!(recommended_rest_seconds(1800, 120), 120);
    }

    #[test]
    fn tip_rotation_and_custom_override() {
        assert_eq!(resolve_tip("", "zh", 0), DEFAULT_REST_TIPS_ZH[0]);
        assert_eq!(resolve_tip("", "zh", 1), DEFAULT_REST_TIPS_ZH[1]);
        assert_eq!(resolve_tip("", "en", 2), DEFAULT_REST_TIPS_EN[2]);
        assert_eq!(resolve_tip("Custom eye tip", "en", 3), "Custom eye tip");
    }

    #[test]
    fn merge_processes_deduplicates_case_insensitively() {
        let existing = vec!["Zoom".to_string(), "  ".to_string()];
        let merged = merge_unique_processes(&existing, &["zoom", "Feishu", "feishu"]);
        assert_eq!(merged, vec!["Zoom".to_string(), "Feishu".to_string()]);
    }
}
