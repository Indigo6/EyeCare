import React, { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { AppConfig } from "../types";
import { t } from "../i18n";

interface SettingsViewProps {
  config: AppConfig;
  onSaved: (next: AppConfig) => void;
}

export const SettingsView: React.FC<SettingsViewProps> = ({ config, onSaved }) => {
  const [draft, setDraft] = useState<AppConfig>(config);
  const [allowlistText, setAllowlistText] = useState(config.processAllowlist.join(", "));
  const [message, setMessage] = useState<string | null>(null);
  const s = t(draft.language);

  const update = <K extends keyof AppConfig>(key: K, value: AppConfig[K]) => {
    setDraft((prev) => ({ ...prev, [key]: value }));
    setMessage(null);
  };

  const handleMergePresets = async () => {
    const existing = allowlistText
      .split(",")
      .map((x) => x.trim())
      .filter(Boolean);
    const merged = await invoke<string[]>("merge_meeting_presets", { existing });
    setAllowlistText(merged.join(", "));
    update("processAllowlist", merged);
  };

  const handleSave = async () => {
    const payload: AppConfig = {
      ...draft,
      processAllowlist: allowlistText
        .split(",")
        .map((x) => x.trim())
        .filter(Boolean),
    };
    const saved = await invoke<AppConfig>("save_config", { config: payload });
    setDraft(saved);
    setAllowlistText(saved.processAllowlist.join(", "));
    onSaved(saved);
    setMessage(t(saved.language).saved);
  };

  return (
    <div className="settings-stack">
      <div className="card">
        <h3 className="section-title">{s.secTimer}</h3>
        <div className="field-row">
          <span className="field-label">{s.remindersEnabled}</span>
          <input
            type="checkbox"
            checked={draft.remindersEnabled}
            onChange={(e) => update("remindersEnabled", e.target.checked)}
          />
        </div>
        <div className="field-row">
          <span className="field-label">{s.autostart}</span>
          <input
            type="checkbox"
            checked={draft.autostartEnabled}
            onChange={(e) => update("autostartEnabled", e.target.checked)}
          />
        </div>
        <div className="field-row">
          <span className="field-label">{s.soundEnabled}</span>
          <input
            type="checkbox"
            checked={draft.soundEnabled}
            onChange={(e) => update("soundEnabled", e.target.checked)}
          />
        </div>
        <div className="field-row">
          <span className="field-label">{s.workMinutes}</span>
          <input
            className="field-input"
            type="number"
            min={1}
            max={240}
            value={draft.workMinutes}
            onChange={(e) => update("workMinutes", Number(e.target.value) || 20)}
          />
        </div>
        <div className="field-row">
          <span className="field-label">{s.restSeconds}</span>
          <input
            className="field-input"
            type="number"
            min={5}
            max={3600}
            value={draft.restSeconds}
            onChange={(e) => update("restSeconds", Number(e.target.value) || 20)}
          />
        </div>
        <div className="field-row">
          <span className="field-label">{s.leaveDetection}</span>
          <input
            type="checkbox"
            checked={draft.leaveDetectionEnabled}
            onChange={(e) => update("leaveDetectionEnabled", e.target.checked)}
          />
        </div>
        <div className="field-row">
          <span className="field-label">{s.idleThreshold}</span>
          <input
            className="field-input"
            type="number"
            min={30}
            max={3600}
            value={draft.idleThresholdSeconds}
            onChange={(e) => update("idleThresholdSeconds", Number(e.target.value) || 300)}
          />
        </div>
      </div>

      <div className="card">
        <h3 className="section-title">{s.secFriction}</h3>
        <div className="field-row">
          <span className="field-label">{s.askBeforeRest}</span>
          <input
            type="checkbox"
            checked={draft.askBeforeRest}
            onChange={(e) => update("askBeforeRest", e.target.checked)}
          />
        </div>
        <div className="field-row">
          <span className="field-label">{s.confirmBeforeEnd}</span>
          <input
            type="checkbox"
            checked={draft.confirmBeforeEndingRest}
            onChange={(e) => update("confirmBeforeEndingRest", e.target.checked)}
          />
        </div>
        <div className="field-row">
          <span className="field-label">{s.showFeedback}</span>
          <input
            type="checkbox"
            checked={draft.showReminderFeedback}
            onChange={(e) => update("showReminderFeedback", e.target.checked)}
          />
        </div>
        <div className="field-row">
          <span className="field-label">{s.disableSkip}</span>
          <input
            type="checkbox"
            checked={draft.disableSkip}
            onChange={(e) => update("disableSkip", e.target.checked)}
          />
        </div>
        <div className="field-row">
          <span className="field-label">{s.confirmSkipThreshold}</span>
          <input
            className="field-input"
            type="number"
            min={0}
            max={10}
            value={draft.consecutiveSkipThreshold}
            onChange={(e) => update("consecutiveSkipThreshold", Number(e.target.value) || 0)}
          />
        </div>
        <div className="field-row">
          <span className="field-label">{s.autoRestThreshold}</span>
          <input
            className="field-input"
            type="number"
            min={0}
            max={10}
            value={draft.autoRestSkipThreshold}
            onChange={(e) => update("autoRestSkipThreshold", Number(e.target.value) || 0)}
          />
        </div>
        <div className="field-stack">
          <span className="field-label">{s.customTip}</span>
          <input
            className="field-input wide"
            type="text"
            value={draft.reminderText}
            onChange={(e) => update("reminderText", e.target.value)}
          />
        </div>
      </div>

      <div className="card">
        <h3 className="section-title">{s.secDnd}</h3>
        <div className="field-row">
          <span className="field-label">{s.fullscreenSkip}</span>
          <input
            type="checkbox"
            checked={draft.skipWhenFullscreen}
            onChange={(e) => update("skipWhenFullscreen", e.target.checked)}
          />
        </div>
        <div className="field-row">
          <span className="field-label">{s.processSkip}</span>
          <input
            type="checkbox"
            checked={draft.processSkipEnabled}
            onChange={(e) => update("processSkipEnabled", e.target.checked)}
          />
        </div>
        <div className="field-stack">
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
            <span className="field-label">{s.allowlistLabel}</span>
            <button className="btn" type="button" onClick={() => void handleMergePresets()}>
              {s.addMeetingPresets}
            </button>
          </div>
          <input
            className="field-input wide"
            type="text"
            value={allowlistText}
            onChange={(e) => setAllowlistText(e.target.value)}
          />
        </div>
      </div>

      <div className="card">
        <h3 className="section-title">{s.secAppearance}</h3>
        <div className="field-row">
          <span className="field-label">{s.themeMode}</span>
          <select
            className="field-select"
            value={draft.themeMode}
            onChange={(e) => update("themeMode", e.target.value as AppConfig["themeMode"])}
          >
            <option value="system">{s.themeSystem}</option>
            <option value="light">{s.themeLight}</option>
            <option value="dark">{s.themeDark}</option>
          </select>
        </div>
        <div className="field-row">
          <span className="field-label">{s.overlayOpacity} ({Math.round(draft.overlayOpacity * 100)}%)</span>
          <input
            type="range"
            min={0.45}
            max={1}
            step={0.01}
            value={draft.overlayOpacity}
            onChange={(e) => update("overlayOpacity", Number(e.target.value))}
          />
        </div>
        <div className="field-row">
          <span className="field-label">{s.language}</span>
          <select
            className="field-select"
            value={draft.language}
            onChange={(e) => update("language", e.target.value as AppConfig["language"])}
          >
            <option value="zh">中文</option>
            <option value="en">English</option>
          </select>
        </div>
      </div>

      <div className="save-bar">
        {message && <span className="save-msg">{message}</span>}
        <button className="btn btn-primary" onClick={() => void handleSave()}>
          {s.save}
        </button>
      </div>
    </div>
  );
};
