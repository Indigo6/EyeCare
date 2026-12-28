mod config;
mod platform;
mod policy;
mod state;
mod stats;

use config::AppConfig;
use policy::{
    decide_skip, is_idle_away, merge_unique_processes, recommended_rest_seconds, resolve_tip,
    short_rest_seconds, SkipDecision, MEETING_PROCESS_PRESETS,
};
use state::{AppSnapshot, TimerPhase, WorkHistory};
use stats::{StatsStore, StatsSummary};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Position, Size, State, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

struct InnerState {
    config: AppConfig,
    config_path: PathBuf,
    stats: StatsStore,
    stats_path: PathBuf,
    phase: TimerPhase,
    remaining_seconds: u32,
    total_seconds: u32,
    is_paused: bool,
    is_away: bool,
    pause_until: Option<Instant>,
    consecutive_skips: u32,
    snoozed_minutes: u32,
    tip_rotation_index: usize,
    current_tip: String,
    notice: Option<String>,
    work_history: WorkHistory,
    unsaved_stats_seconds: u32,
}

impl InnerState {
    fn snapshot(&self, now: Instant) -> AppSnapshot {
        let today = self.stats.today_record();
        let pause_remaining = self.pause_until.map(|end| {
            if end > now {
                end.saturating_duration_since(now).as_secs() as u32
            } else {
                0
            }
        });
        AppSnapshot {
            phase: self.phase,
            remaining_seconds: self.remaining_seconds,
            total_seconds: self.total_seconds,
            is_paused: self.is_paused,
            is_away: self.is_away,
            pause_remaining_seconds: pause_remaining,
            consecutive_skips: self.consecutive_skips,
            snoozed_minutes: self.snoozed_minutes,
            current_tip: self.current_tip.clone(),
            notice: self.notice.clone(),
            today_completed_breaks: today.completed_breaks,
            today_skip_count: today.skip_count,
            known_work_seconds: self.work_history.known_seconds(now),
            unconfirmed_seconds: self.work_history.unconfirmed_seconds(now),
        }
    }

    fn reset_to_work(&mut self, now: Instant) {
        self.phase = TimerPhase::Working;
        self.total_seconds = self.config.work_minutes.saturating_mul(60);
        self.remaining_seconds = self.total_seconds;
        self.snoozed_minutes = 0;
        self.notice = None;
        if !self.is_paused && !self.is_away && self.config.reminders_enabled {
            self.work_history.resume_work(now);
        }
    }

    fn prepare_prompt(&mut self, now: Instant) -> bool {
        self.current_tip = resolve_tip(
            &self.config.reminder_text,
            &self.config.language,
            self.tip_rotation_index,
        );
        self.tip_rotation_index = self.tip_rotation_index.wrapping_add(1);
        self.notice = None;
        let duration = recommended_rest_seconds(
            self.work_history.known_seconds(now),
            self.config.rest_seconds,
        );
        if self.config.ask_before_rest {
            self.phase = TimerPhase::WaitingForRest;
            self.total_seconds = duration;
            self.remaining_seconds = duration;
            self.work_history.pause_work(now);
            true
        } else {
            self.phase = TimerPhase::Resting;
            self.total_seconds = duration;
            self.remaining_seconds = duration;
            self.consecutive_skips = 0;
            self.work_history.begin_rest(now);
            true
        }
    }
}

struct AppState(Arc<Mutex<InnerState>>);

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn close_overlay_windows(app: &AppHandle) {
    let app_clone = app.clone();
    thread::spawn(move || {
        let labels: Vec<String> = app_clone
            .webview_windows()
            .keys()
            .filter(|k| k.starts_with("overlay-"))
            .cloned()
            .collect();
        for label in labels {
            if let Some(win) = app_clone.get_webview_window(&label) {
                // On macOS, hiding a window inside a native fullscreen Space leaves a black Space.
                if win.is_fullscreen().unwrap_or(false) {
                    let _ = win.set_fullscreen(false);
                }
                let _ = win.hide();
                if label != "overlay-0" {
                    let _ = win.close();
                }
            }
        }
    });
}

fn show_overlay_windows(app: &AppHandle) {
    let app_clone = app.clone();
    thread::spawn(move || {
        let monitors = app_clone.available_monitors().unwrap_or_default();

        // Reuse pre-created overlay-0 on the primary monitor (zero runtime WebView2 init deadlock).
        if let Some(win) = app_clone.get_webview_window("overlay-0") {
            if let Some(primary) = monitors.first() {
                let _ = win.set_position(Position::Physical(*primary.position()));
                let _ = win.set_size(Size::Physical(*primary.size()));
            }
            let _ = win.set_always_on_top(true);
            let _ = win.show();
            let _ = win.unminimize();
            // On macOS, avoid entering a native fullscreen Space (which leaves a black Space on hide).
            // Instead elevate the borderless window above the menu bar & Dock and span the full screen frame.
            #[cfg(target_os = "macos")]
            {
                let win_for_main = win.clone();
                let _ = app_clone.run_on_main_thread(move || {
                    if let Ok(ns_window) = win_for_main.ns_window() {
                        unsafe {
                            platform::configure_macos_overlay(ns_window, true);
                        }
                    }
                    let _ = win_for_main.set_focus();
                });
            }
            #[cfg(not(target_os = "macos"))]
            {
                let _ = win.set_fullscreen(true);
                let _ = win.set_focus();
            }
        }

        // Extra monitors (if any): close stale windows and create fresh ones using plain index.html.
        let extra_labels: Vec<String> = app_clone
            .webview_windows()
            .keys()
            .filter(|k| k.starts_with("overlay-") && k.as_str() != "overlay-0")
            .cloned()
            .collect();
        for label in extra_labels {
            if let Some(win) = app_clone.get_webview_window(&label) {
                let _ = win.hide();
                let _ = win.close();
            }
        }

        for (idx, monitor) in monitors.iter().enumerate().skip(1) {
            let label = format!("overlay-{}", idx);
            let scale = monitor.scale_factor();
            let pos = monitor.position();
            let size = monitor.size();
            let logical_x = pos.x as f64 / scale;
            let logical_y = pos.y as f64 / scale;
            let logical_w = size.width as f64 / scale;
            let logical_h = size.height as f64 / scale;

            let builder = WebviewWindowBuilder::new(
                &app_clone,
                &label,
                WebviewUrl::App("index.html".into()),
            )
            .title("EyeCare Break")
            .decorations(false)
            .transparent(false)
            .shadow(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .resizable(false)
            .visible(false)
            .position(logical_x, logical_y)
            .inner_size(logical_w, logical_h);

            if let Ok(win) = builder.build() {
                let _ = win.set_position(Position::Physical(*pos));
                let _ = win.set_size(Size::Physical(*size));
                let _ = win.show();
                #[cfg(target_os = "macos")]
                {
                    let win_for_main = win.clone();
                    let _ = app_clone.run_on_main_thread(move || {
                        if let Ok(ns_window) = win_for_main.ns_window() {
                            unsafe {
                                platform::configure_macos_overlay(ns_window, false);
                            }
                        }
                    });
                }
            }
        }
    });
}

fn emit_snapshot(app: &AppHandle, shared: &Arc<Mutex<InnerState>>) {
    let snap = {
        let guard = shared.lock().unwrap();
        guard.snapshot(Instant::now())
    };
    let _ = app.emit("state-update", snap);
}

#[tauri::command]
fn get_snapshot(state: State<'_, AppState>) -> AppSnapshot {
    let guard = state.0.lock().unwrap();
    guard.snapshot(Instant::now())
}

#[tauri::command]
fn get_config(state: State<'_, AppState>) -> AppConfig {
    let guard = state.0.lock().unwrap();
    guard.config.clone()
}

#[tauri::command]
fn save_config(
    app: AppHandle,
    state: State<'_, AppState>,
    mut config: AppConfig,
) -> Result<AppConfig, String> {
    config.sanitize();
    {
        let mut guard = state.0.lock().unwrap();
        config.save(&guard.config_path)?;
        let work_changed = guard.config.work_minutes != config.work_minutes;
        guard.config = config.clone();
        if work_changed && guard.phase == TimerPhase::Working {
            guard.reset_to_work(Instant::now());
        }
    }
    let autolaunch = app.autolaunch();
    if config.autostart_enabled {
        let _ = autolaunch.enable();
    } else {
        let _ = autolaunch.disable();
    }
    emit_snapshot(&app, &state.0);
    Ok(config)
}

#[tauri::command]
fn get_stats(state: State<'_, AppState>) -> StatsSummary {
    let guard = state.0.lock().unwrap();
    guard.stats.summary()
}

#[tauri::command]
fn export_stats_csv(app: AppHandle, state: State<'_, AppState>) -> Result<String, String> {
    let dir = app
        .path()
        .download_dir()
        .or_else(|_| app.path().app_data_dir())
        .map_err(|e| e.to_string())?;
    let file_path = dir.join("EyeCare-statistics.csv");
    let csv = {
        let guard = state.0.lock().unwrap();
        guard.stats.to_csv()
    };
    std::fs::write(&file_path, csv).map_err(|e| e.to_string())?;
    Ok(file_path.to_string_lossy().to_string())
}

#[tauri::command]
fn clear_stats(app: AppHandle, state: State<'_, AppState>) -> Result<StatsSummary, String> {
    let summary = {
        let mut guard = state.0.lock().unwrap();
        guard.stats.clear();
        guard.stats.save(&guard.stats_path)?;
        guard.stats.summary()
    };
    emit_snapshot(&app, &state.0);
    Ok(summary)
}

#[tauri::command]
fn get_meeting_presets() -> Vec<String> {
    MEETING_PROCESS_PRESETS
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[tauri::command]
fn merge_meeting_presets(existing: Vec<String>) -> Vec<String> {
    merge_unique_processes(&existing, MEETING_PROCESS_PRESETS)
}

#[tauri::command]
fn toggle_pause(app: AppHandle, state: State<'_, AppState>) {
    {
        let mut guard = state.0.lock().unwrap();
        let now = Instant::now();
        guard.is_paused = !guard.is_paused;
        guard.pause_until = None;
        if guard.is_paused {
            guard.work_history.begin_unconfirmed(now);
        } else {
            guard.work_history.end_unconfirmed(now);
            if guard.phase == TimerPhase::Working && !guard.is_away {
                guard.work_history.resume_work(now);
            }
        }
    }
    emit_snapshot(&app, &state.0);
}

#[tauri::command]
fn pause_for_minutes(app: AppHandle, state: State<'_, AppState>, minutes: u32) {
    {
        let mut guard = state.0.lock().unwrap();
        let now = Instant::now();
        guard.is_paused = true;
        guard.pause_until = Some(now + Duration::from_secs(minutes as u64 * 60));
        guard.work_history.begin_unconfirmed(now);
    }
    emit_snapshot(&app, &state.0);
}

#[tauri::command]
fn trigger_rest_now(app: AppHandle, state: State<'_, AppState>) {
    {
        let mut guard = state.0.lock().unwrap();
        guard.is_paused = false;
        guard.pause_until = None;
        guard.prepare_prompt(Instant::now());
    }
    show_overlay_windows(&app);
    emit_snapshot(&app, &state.0);
}

#[tauri::command]
fn begin_rest(app: AppHandle, state: State<'_, AppState>) {
    {
        let mut guard = state.0.lock().unwrap();
        let now = Instant::now();
        let duration = recommended_rest_seconds(
            guard.work_history.known_seconds(now),
            guard.config.rest_seconds,
        );
        guard.phase = TimerPhase::Resting;
        guard.total_seconds = duration;
        guard.remaining_seconds = duration;
        guard.consecutive_skips = 0;
        guard.snoozed_minutes = 0;
        guard.notice = None;
        guard.work_history.begin_rest(now);
    }
    emit_snapshot(&app, &state.0);
}

#[tauri::command]
fn snooze_rest(app: AppHandle, state: State<'_, AppState>, minutes: u32) {
    let safe = minutes.clamp(1, 120);
    {
        let mut guard = state.0.lock().unwrap();
        let now = Instant::now();
        guard.phase = TimerPhase::Working;
        guard.total_seconds = safe * 60;
        guard.remaining_seconds = safe * 60;
        guard.snoozed_minutes = guard.snoozed_minutes.saturating_add(safe);
        guard.notice = None;
        guard.work_history.resume_work(now);
    }
    close_overlay_windows(&app);
    emit_snapshot(&app, &state.0);
}

#[tauri::command]
fn request_skip(app: AppHandle, state: State<'_, AppState>, confirmed: bool) -> String {
    let outcome: &'static str;
    let should_close: bool;
    {
        let mut guard = state.0.lock().unwrap();
        let now = Instant::now();
        let decision = decide_skip(
            guard.consecutive_skips,
            guard.config.consecutive_skip_threshold,
            guard.config.auto_rest_skip_threshold,
        );
        match decision {
            SkipDecision::AutoShortRest => {
                let normal = recommended_rest_seconds(
                    guard.work_history.known_seconds(now),
                    guard.config.rest_seconds,
                );
                let short_secs = short_rest_seconds(normal);
                guard.phase = TimerPhase::Resting;
                guard.total_seconds = short_secs;
                guard.remaining_seconds = short_secs;
                guard.consecutive_skips = 0;
                guard.snoozed_minutes = 0;
                guard.notice = Some(if guard.config.language == "en" {
                    format!("Repeated skips detected. Starting a {}s short break", short_secs)
                } else {
                    format!("已连续跳过，本次自动开始 {} 秒短休息", short_secs)
                });
                guard.work_history.begin_rest(now);
                outcome = "auto_short_rest";
                should_close = false;
            }
            SkipDecision::Confirm if !confirmed => {
                outcome = "needs_confirm";
                should_close = false;
            }
            _ => {
                guard.consecutive_skips = guard.consecutive_skips.saturating_add(1);
                guard.stats.add_skip();
                let _ = guard.stats.save(&guard.stats_path);
                guard.reset_to_work(now);
                outcome = "skipped";
                should_close = true;
            }
        }
    }
    if should_close {
        close_overlay_windows(&app);
    }
    emit_snapshot(&app, &state.0);
    outcome.to_string()
}

#[tauri::command]
fn confirm_rest_finished(app: AppHandle, state: State<'_, AppState>) {
    {
        let mut guard = state.0.lock().unwrap();
        let now = Instant::now();
        guard.work_history.confirm_rest();
        guard.consecutive_skips = 0;
        guard.stats.add_completed_break();
        let _ = guard.stats.save(&guard.stats_path);
        guard.reset_to_work(now);
    }
    close_overlay_windows(&app);
    emit_snapshot(&app, &state.0);
}

#[tauri::command]
fn mark_rest_now(app: AppHandle, state: State<'_, AppState>) {
    {
        let mut guard = state.0.lock().unwrap();
        let now = Instant::now();
        guard.work_history.confirm_rest();
        guard.consecutive_skips = 0;
        guard.reset_to_work(now);
    }
    close_overlay_windows(&app);
    emit_snapshot(&app, &state.0);
}

fn spawn_timer_loop(app: AppHandle, shared: Arc<Mutex<InnerState>>) {
    thread::spawn(move || loop {
        thread::sleep(Duration::from_secs(1));
        let now = Instant::now();
        let mut open_overlay = false;
        let mut close_overlay = false;

        let snapshot = {
            let mut guard = shared.lock().unwrap();

            if let Some(until) = guard.pause_until {
                if now >= until {
                    guard.pause_until = None;
                    guard.is_paused = false;
                    guard.work_history.end_unconfirmed(now);
                }
            }

            if guard.config.leave_detection_enabled {
                let away = is_idle_away(
                    platform::get_idle_seconds(),
                    guard.config.idle_threshold_seconds,
                );
                if away != guard.is_away {
                    guard.is_away = away;
                    if away {
                        guard.work_history.begin_unconfirmed(now);
                    } else {
                        guard.work_history.end_unconfirmed(now);
                        if guard.phase == TimerPhase::Working && !guard.is_paused {
                            guard.work_history.resume_work(now);
                        }
                    }
                }
            } else {
                guard.is_away = false;
            }

            if guard.config.reminders_enabled && !guard.is_paused && !guard.is_away {
                match guard.phase {
                    TimerPhase::Working => {
                        guard.work_history.resume_work(now);
                        guard.stats.add_working(1);
                        guard.unsaved_stats_seconds += 1;
                        if guard.remaining_seconds > 0 {
                            guard.remaining_seconds -= 1;
                        }
                        if guard.remaining_seconds == 0 {
                            let skip_fullscreen = guard.config.skip_when_fullscreen
                                && platform::is_foreground_fullscreen();
                            let skip_process = guard.config.process_skip_enabled
                                && platform::is_allowlisted_process_running(
                                    &guard.config.process_allowlist,
                                );
                            if skip_fullscreen || skip_process {
                                guard.stats.add_skip();
                                let _ = guard.stats.save(&guard.stats_path);
                                guard.reset_to_work(now);
                            } else {
                                open_overlay = guard.prepare_prompt(now);
                            }
                        }
                    }
                    TimerPhase::WaitingForRest => {}
                    TimerPhase::Resting => {
                        guard.stats.add_resting(1);
                        guard.unsaved_stats_seconds += 1;
                        if guard.remaining_seconds > 0 {
                            guard.remaining_seconds -= 1;
                        }
                        if guard.remaining_seconds == 0 {
                            if guard.config.confirm_before_ending_rest {
                                guard.phase = TimerPhase::RestFinished;
                            } else {
                                guard.work_history.confirm_rest();
                                guard.consecutive_skips = 0;
                                guard.stats.add_completed_break();
                                let _ = guard.stats.save(&guard.stats_path);
                                guard.reset_to_work(now);
                                close_overlay = true;
                            }
                        }
                    }
                    TimerPhase::RestFinished => {}
                }
            } else {
                guard.work_history.begin_unconfirmed(now);
            }

            if guard.unsaved_stats_seconds >= 30 {
                guard.unsaved_stats_seconds = 0;
                let _ = guard.stats.save(&guard.stats_path);
            }

            guard.snapshot(now)
        };

        if open_overlay {
            show_overlay_windows(&app);
        } else if close_overlay {
            close_overlay_windows(&app);
        }
        let _ = app.emit("state-update", snapshot);
    });
}

fn setup_tray(app: &AppHandle, shared: Arc<Mutex<InnerState>>) -> tauri::Result<()> {
    let open_item = MenuItem::with_id(app, "open", "打开主窗口 / Open", true, None::<&str>)?;
    let rest_item = MenuItem::with_id(app, "rest", "立即休息 / Rest Now", true, None::<&str>)?;
    let pause_item = MenuItem::with_id(app, "pause", "暂停/继续 / Pause", true, None::<&str>)?;
    let mark_item = MenuItem::with_id(app, "mark", "我刚休息过 / Mark Rest", true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, "quit", "退出 / Quit", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[&open_item, &sep1, &rest_item, &pause_item, &mark_item, &sep2, &quit_item],
    )?;

    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("EyeCare")
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "open" => show_main_window(app),
            "rest" => {
                {
                    let mut guard = shared.lock().unwrap();
                    guard.is_paused = false;
                    guard.pause_until = None;
                    guard.prepare_prompt(Instant::now());
                }
                show_overlay_windows(app);
                emit_snapshot(app, &shared);
            }
            "pause" => {
                {
                    let mut guard = shared.lock().unwrap();
                    let now = Instant::now();
                    guard.is_paused = !guard.is_paused;
                    guard.pause_until = None;
                    if guard.is_paused {
                        guard.work_history.begin_unconfirmed(now);
                    } else {
                        guard.work_history.end_unconfirmed(now);
                    }
                }
                emit_snapshot(app, &shared);
            }
            "mark" => {
                {
                    let mut guard = shared.lock().unwrap();
                    let now = Instant::now();
                    guard.work_history.confirm_rest();
                    guard.consecutive_skips = 0;
                    guard.reset_to_work(now);
                }
                close_overlay_windows(app);
                emit_snapshot(app, &shared);
            }
            "quit" => {
                let guard = shared.lock().unwrap();
                let _ = guard.stats.save(&guard.stats_path);
                drop(guard);
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

fn default_data_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            let base = PathBuf::from(appdata);
            let target = base.join("com.indigo6.eyecare");
            let legacy = base.join("com.indigo6.projecteye");
            migrate_legacy_data_dir(&legacy, &target);
            return target;
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = std::env::var_os("HOME") {
            let base = PathBuf::from(home).join("Library").join("Application Support");
            let target = base.join("com.indigo6.eyecare");
            let legacy = base.join("com.indigo6.projecteye");
            migrate_legacy_data_dir(&legacy, &target);
            return target;
        }
    }
    PathBuf::from(".")
}

fn migrate_legacy_data_dir(legacy: &PathBuf, target: &PathBuf) {
    if !legacy.exists() {
        return;
    }
    let _ = std::fs::create_dir_all(target);
    for file in ["config.json", "statistics.json"] {
        let src = legacy.join(file);
        let dst = target.join(file);
        if src.exists() && !dst.exists() {
            let _ = std::fs::copy(&src, &dst);
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let data_dir = default_data_dir();
    let config_path = data_dir.join("config.json");
    let stats_path = data_dir.join("statistics.json");
    let config = AppConfig::load(&config_path);
    let stats = StatsStore::load(&stats_path);
    let now = Instant::now();
    let total_seconds = config.work_minutes.saturating_mul(60);
    let mut work_history = WorkHistory::default();
    work_history.resume_work(now);

    let initial_tip = resolve_tip(&config.reminder_text, &config.language, 0);
    let shared = Arc::new(Mutex::new(InnerState {
        config,
        config_path,
        stats,
        stats_path,
        phase: TimerPhase::Working,
        remaining_seconds: total_seconds,
        total_seconds,
        is_paused: false,
        is_away: false,
        pause_until: None,
        consecutive_skips: 0,
        snoozed_minutes: 0,
        tip_rotation_index: 1,
        current_tip: initial_tip,
        notice: None,
        work_history,
        unsaved_stats_seconds: 0,
    }));

    let shared_for_setup = Arc::clone(&shared);
    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![]),
        ))
        .manage(AppState(shared))
        .setup(move |app| {
            setup_tray(app.handle(), Arc::clone(&shared_for_setup))?;
            spawn_timer_loop(app.handle().clone(), Arc::clone(&shared_for_setup));
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" || window.label() == "overlay-0" {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    if window.is_fullscreen().unwrap_or(false) {
                        let _ = window.set_fullscreen(false);
                    }
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            get_config,
            save_config,
            get_stats,
            export_stats_csv,
            clear_stats,
            get_meeting_presets,
            merge_meeting_presets,
            toggle_pause,
            pause_for_minutes,
            trigger_rest_now,
            begin_rest,
            snooze_rest,
            request_skip,
            confirm_rest_finished,
            mark_rest_now,
        ])
        .run(tauri::generate_context!())
        .expect("error while running EyeCare");
}
