use chrono::{Duration, Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DailyRecord {
    pub date: String, // YYYY-MM-DD
    pub working_seconds: u64,
    pub resting_seconds: u64,
    pub completed_breaks: u32,
    pub skip_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatsSummary {
    pub today: DailyRecord,
    pub current_streak: u32,
    pub recent_days: Vec<DailyRecord>,
}

#[derive(Debug, Default)]
pub struct StatsStore {
    records: Vec<DailyRecord>,
}

impl StatsStore {
    pub fn load(path: &Path) -> Self {
        let records = fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Vec<DailyRecord>>(&raw).ok())
            .unwrap_or_default();
        Self { records }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(&self.records).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())
    }

    fn today_key() -> String {
        Local::now().format("%Y-%m-%d").to_string()
    }

    fn entry_mut(&mut self, date: &str) -> &mut DailyRecord {
        if let Some(pos) = self.records.iter().position(|r| r.date == date) {
            return &mut self.records[pos];
        }
        self.records.push(DailyRecord {
            date: date.to_string(),
            ..DailyRecord::default()
        });
        let last = self.records.len() - 1;
        &mut self.records[last]
    }

    pub fn add_working(&mut self, seconds: u64) {
        let key = Self::today_key();
        self.entry_mut(&key).working_seconds += seconds;
    }

    pub fn add_resting(&mut self, seconds: u64) {
        let key = Self::today_key();
        self.entry_mut(&key).resting_seconds += seconds;
    }

    pub fn add_completed_break(&mut self) {
        let key = Self::today_key();
        self.entry_mut(&key).completed_breaks += 1;
    }

    pub fn add_skip(&mut self) {
        let key = Self::today_key();
        self.entry_mut(&key).skip_count += 1;
    }

    pub fn today_record(&self) -> DailyRecord {
        let key = Self::today_key();
        self.records
            .iter()
            .find(|r| r.date == key)
            .cloned()
            .unwrap_or(DailyRecord {
                date: key,
                ..DailyRecord::default()
            })
    }

    pub fn current_streak(&self, today: NaiveDate) -> u32 {
        let completed: HashSet<NaiveDate> = self
            .records
            .iter()
            .filter(|r| r.completed_breaks > 0)
            .filter_map(|r| NaiveDate::parse_from_str(&r.date, "%Y-%m-%d").ok())
            .collect();

        let mut cursor = today;
        if !completed.contains(&cursor) {
            cursor -= Duration::days(1);
            if !completed.contains(&cursor) {
                return 0;
            }
        }
        let mut streak = 0u32;
        while completed.contains(&cursor) {
            streak += 1;
            cursor -= Duration::days(1);
        }
        streak
    }

    pub fn summary(&self) -> StatsSummary {
        let mut sorted = self.records.clone();
        sorted.sort_by(|a, b| b.date.cmp(&a.date));
        sorted.truncate(7);
        StatsSummary {
            today: self.today_record(),
            current_streak: self.current_streak(Local::now().date_naive()),
            recent_days: sorted,
        }
    }

    pub fn to_csv(&self) -> String {
        let mut sorted = self.records.clone();
        sorted.sort_by(|a, b| b.date.cmp(&a.date));
        let mut out = String::from("date,working_minutes,resting_minutes,completed_breaks,skip_count\n");
        for r in sorted {
            out.push_str(&format!(
                "{},{:.1},{:.1},{},{}\n",
                r.date,
                r.working_seconds as f64 / 60.0,
                r.resting_seconds as f64 / 60.0,
                r.completed_breaks,
                r.skip_count
            ));
        }
        out
    }

    pub fn clear(&mut self) {
        self.records.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streak_counts_consecutive_days_and_preserves_yesterday() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 26).unwrap();
        let store = StatsStore {
            records: vec![
                DailyRecord { date: "2026-12-25".into(), completed_breaks: 3, ..Default::default() },
                DailyRecord { date: "2026-12-24".into(), completed_breaks: 1, ..Default::default() },
                DailyRecord { date: "2026-12-22".into(), completed_breaks: 2, ..Default::default() },
            ],
        };
        assert_eq!(store.current_streak(today), 2);
    }

    #[test]
    fn csv_export_contains_header_and_rows() {
        let store = StatsStore {
            records: vec![DailyRecord {
                date: "2026-12-26".into(),
                working_seconds: 120,
                resting_seconds: 30,
                completed_breaks: 1,
                skip_count: 2,
            }],
        };
        let csv = store.to_csv();
        assert!(csv.starts_with("date,working_minutes,resting_minutes,completed_breaks,skip_count\n"));
        assert!(csv.contains("2026-12-26,2.0,0.5,1,2"));
    }
}
