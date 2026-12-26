import React from "react";
import { invoke } from "@tauri-apps/api/core";
import type { AppConfig, AppSnapshot } from "../types";
import { formatClock, formatDurationCompact, t } from "../i18n";

interface MainViewProps {
  snapshot: AppSnapshot;
  config: AppConfig;
}

export const MainView: React.FC<MainViewProps> = ({ snapshot, config }) => {
  const s = t(config.language);

  const statusText = !config.remindersEnabled
    ? s.statusDisabled
    : snapshot.isAway
      ? s.statusAway
      : snapshot.isPaused
        ? s.statusPaused
        : snapshot.phase === "waitingForRest"
          ? s.statusWaiting
          : snapshot.phase === "resting"
            ? s.statusResting
            : snapshot.phase === "restFinished"
              ? s.statusFinished
              : s.statusWorking;

  return (
    <div>
      <div className="card hero-card">
        <span className="pill">{s.modeLabel}</span>
        <div
          className="countdown-lg"
          style={{
            color: snapshot.isPaused || snapshot.isAway || !config.remindersEnabled
              ? "var(--text-muted)"
              : "var(--accent)",
          }}
        >
          {formatClock(snapshot.remainingSeconds)}
        </div>
        <div className="status-text">{statusText}</div>
        <div className="btn-row">
          <button
            className="btn btn-primary"
            onClick={() => void invoke("trigger_rest_now")}
          >
            {s.restNow}
          </button>
          <button
            className="btn"
            onClick={() => void invoke("toggle_pause")}
          >
            {snapshot.isPaused ? s.resume : s.pause}
          </button>
          <button
            className="btn"
            onClick={() => void invoke("pause_for_minutes", { minutes: 15 })}
          >
            {s.pause15}
          </button>
          <button
            className="btn"
            onClick={() => void invoke("mark_rest_now")}
          >
            {s.markRest}
          </button>
        </div>
      </div>

      <div className="stats-grid">
        <div className="stat-tile">
          <div className="stat-value">
            {snapshot.todayCompletedBreaks}
            {s.timesUnit}
          </div>
          <div className="stat-label">{s.todayCompleted}</div>
        </div>
        <div className="stat-tile">
          <div className="stat-value">
            {snapshot.todaySkipCount}
            {s.timesUnit}
          </div>
          <div className="stat-label">{s.todaySkipped}</div>
        </div>
        <div className="stat-tile">
          <div className="stat-value">
            {formatDurationCompact(snapshot.knownWorkSeconds, config.language)}
          </div>
          <div className="stat-label">{s.knownWork}</div>
        </div>
        <div className="stat-tile">
          <div className="stat-value">
            {formatDurationCompact(snapshot.unconfirmedSeconds, config.language)}
          </div>
          <div className="stat-label">{s.unconfirmed}</div>
        </div>
      </div>

      <div className="hint-footer">{s.trayHint}</div>
    </div>
  );
};
