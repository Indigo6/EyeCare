use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TimerPhase {
    Working,
    WaitingForRest,
    Resting,
    RestFinished,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSnapshot {
    pub phase: TimerPhase,
    pub remaining_seconds: u32,
    pub total_seconds: u32,
    pub is_paused: bool,
    pub is_away: bool,
    pub pause_remaining_seconds: Option<u32>,
    pub consecutive_skips: u32,
    pub snoozed_minutes: u32,
    pub current_tip: String,
    pub notice: Option<String>,
    pub today_completed_breaks: u32,
    pub today_skip_count: u32,
    pub known_work_seconds: u64,
    pub unconfirmed_seconds: u64,
}

/// Monotonic work-history tracker immune to wall-clock jumps.
#[derive(Debug)]
pub struct WorkHistory {
    saved_known: Duration,
    known_start: Option<Instant>,
    saved_unconfirmed: Duration,
    unconfirmed_start: Option<Instant>,
    rest_in_progress: bool,
}

impl Default for WorkHistory {
    fn default() -> Self {
        Self {
            saved_known: Duration::ZERO,
            known_start: None,
            saved_unconfirmed: Duration::ZERO,
            unconfirmed_start: None,
            rest_in_progress: false,
        }
    }
}

impl WorkHistory {
    pub fn known_seconds(&self, now: Instant) -> u64 {
        let running = self
            .known_start
            .map(|s| now.saturating_duration_since(s))
            .unwrap_or(Duration::ZERO);
        (self.saved_known + running).as_secs()
    }

    pub fn unconfirmed_seconds(&self, now: Instant) -> u64 {
        let running = self
            .unconfirmed_start
            .map(|s| now.saturating_duration_since(s))
            .unwrap_or(Duration::ZERO);
        (self.saved_unconfirmed + running).as_secs()
    }

    pub fn resume_work(&mut self, now: Instant) {
        if self.rest_in_progress || self.known_start.is_some() {
            return;
        }
        self.known_start = Some(now);
    }

    pub fn pause_work(&mut self, now: Instant) {
        if let Some(start) = self.known_start.take() {
            self.saved_known += now.saturating_duration_since(start);
        }
    }

    pub fn begin_unconfirmed(&mut self, now: Instant) {
        if self.unconfirmed_start.is_some() {
            return;
        }
        self.pause_work(now);
        self.unconfirmed_start = Some(now);
    }

    pub fn end_unconfirmed(&mut self, now: Instant) {
        if let Some(start) = self.unconfirmed_start.take() {
            self.saved_unconfirmed += now.saturating_duration_since(start);
        }
    }

    pub fn begin_rest(&mut self, now: Instant) {
        self.rest_in_progress = true;
        self.pause_work(now);
    }

    pub fn confirm_rest(&mut self) {
        self.rest_in_progress = false;
        self.saved_known = Duration::ZERO;
        self.known_start = None;
        self.saved_unconfirmed = Duration::ZERO;
        self.unconfirmed_start = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn work_history_tracks_and_resets_monotonically() {
        let t0 = Instant::now();
        let mut h = WorkHistory::default();
        h.resume_work(t0);
        let t1 = t0 + Duration::from_secs(60);
        h.pause_work(t1);
        assert_eq!(h.known_seconds(t1 + Duration::from_secs(300)), 60);

        h.begin_unconfirmed(t1);
        let t2 = t1 + Duration::from_secs(120);
        assert_eq!(h.unconfirmed_seconds(t2), 120);
        h.end_unconfirmed(t2);

        h.begin_rest(t2);
        h.resume_work(t2 + Duration::from_secs(10));
        assert_eq!(h.known_seconds(t2 + Duration::from_secs(20)), 60);

        h.confirm_rest();
        assert_eq!(h.known_seconds(t2 + Duration::from_secs(30)), 0);
        assert_eq!(h.unconfirmed_seconds(t2 + Duration::from_secs(30)), 0);
    }
}
