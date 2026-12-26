import React, { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { AppConfig, AppSnapshot } from "../types";
import { formatClock, t } from "../i18n";
import { ProgressRing } from "./ProgressRing";

interface OverlayViewProps {
  snapshot: AppSnapshot;
  config: AppConfig;
}

export const OverlayView: React.FC<OverlayViewProps> = ({ snapshot, config }) => {
  const [confirmingSkip, setConfirmingSkip] = useState(false);
  const s = t(config.language);

  const handleSkip = async (confirmed: boolean) => {
    const result = await invoke<string>("request_skip", { confirmed });
    if (result === "needs_confirm") {
      setConfirmingSkip(true);
    } else {
      setConfirmingSkip(false);
    }
  };

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        if (confirmingSkip) {
          setConfirmingSkip(false);
        } else if (snapshot.phase === "waitingForRest" && !config.disableSkip) {
          void handleSkip(false);
        } else if (snapshot.phase === "restFinished") {
          void invoke("confirm_rest_finished");
        }
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [confirmingSkip, snapshot.phase, config.disableSkip]);

  const backdropColor =
    document.documentElement.dataset.theme === "dark"
      ? `rgba(17, 22, 25, ${Math.max(0.45, config.overlayOpacity * 0.72)})`
      : `rgba(232, 240, 235, ${Math.max(0.45, config.overlayOpacity * 0.72)})`;

  const ringTotal = snapshot.phase === "waitingForRest" ? config.restSeconds : snapshot.totalSeconds;
  const ringRemaining = snapshot.phase === "waitingForRest" ? config.restSeconds : snapshot.remainingSeconds;

  return (
    <div className="overlay-backdrop" style={{ background: backdropColor }}>
      <div className="overlay-card">
        {!config.disableSkip && (
          <button
            className="overlay-close-btn"
            aria-label="Close"
            onClick={() =>
              void invoke(
                snapshot.phase === "restFinished" ? "confirm_rest_finished" : "snooze_rest",
                snapshot.phase === "restFinished" ? {} : { minutes: 1 }
              )
            }
          >
            ×
          </button>
        )}
        <p className="overlay-tip">
          {snapshot.phase === "restFinished" ? s.restFinishedTitle : snapshot.currentTip}
        </p>

        <ProgressRing
          remaining={snapshot.phase === "restFinished" ? 0 : ringRemaining}
          total={ringTotal}
          label={formatClock(snapshot.phase === "restFinished" ? 0 : ringRemaining)}
        />

        {snapshot.notice && <div className="overlay-notice">{snapshot.notice}</div>}

        {config.showReminderFeedback && (
          <div className="overlay-feedback">
            {s.todayCompleted} {snapshot.todayCompletedBreaks} · {s.todaySkipped} {snapshot.todaySkipCount}
          </div>
        )}

        {snapshot.phase === "waitingForRest" && !confirmingSkip && (
          <div className="btn-row">
            <button
              className="btn btn-primary"
              onClick={() => void invoke("begin_rest")}
            >
              {s.startRest}
            </button>
            {[1, 5, 15, 30].map((mins) => (
              <button
                key={mins}
                className="btn"
                onClick={() => void invoke("snooze_rest", { minutes: mins })}
              >
                {mins}
                {s.minutesUnit}
              </button>
            ))}
            {!config.disableSkip && (
              <button
                className="btn btn-ghost"
                onClick={() => void handleSkip(false)}
              >
                {s.skip}
              </button>
            )}
          </div>
        )}

        {snapshot.phase === "waitingForRest" && confirmingSkip && (
          <div className="confirm-box">
            <strong>{s.skipConfirmTitle}</strong>
            <span className="status-text">
              {s.skipConfirmBody
                .replace("{0}", String(snapshot.todayCompletedBreaks))
                .replace("{1}", String(snapshot.todaySkipCount))}
            </span>
            <div className="btn-row" style={{ marginTop: 4 }}>
              <button className="btn btn-danger" onClick={() => void handleSkip(true)}>
                {s.skipConfirmYes}
              </button>
              <button className="btn" onClick={() => setConfirmingSkip(false)}>
                {s.cancel}
              </button>
            </div>
          </div>
        )}

        {snapshot.phase === "restFinished" && (
          <button
            className="btn btn-primary"
            onClick={() => void invoke("confirm_rest_finished")}
          >
            {s.confirmRestFinished}
          </button>
        )}
      </div>
    </div>
  );
};
