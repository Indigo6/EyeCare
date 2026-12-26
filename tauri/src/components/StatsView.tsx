import React, { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { AppConfig, StatsSummary } from "../types";
import { t } from "../i18n";

interface StatsViewProps {
  config: AppConfig;
}

export const StatsView: React.FC<StatsViewProps> = ({ config }) => {
  const [summary, setSummary] = useState<StatsSummary | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const s = t(config.language);

  const load = async () => {
    const data = await invoke<StatsSummary>("get_stats");
    setSummary(data);
  };

  useEffect(() => {
    void load();
  }, []);

  const handleExport = async () => {
    const path = await invoke<string>("export_stats_csv");
    setNotice(`${s.exportedTo}${path}`);
  };

  const handleClear = async () => {
    if (!window.confirm(s.clearConfirm)) return;
    const data = await invoke<StatsSummary>("clear_stats");
    setSummary(data);
    setNotice(null);
  };

  if (!summary) return null;

  const maxBreaks = Math.max(1, ...summary.recentDays.map((d) => d.completedBreaks));

  return (
    <div>
      <div className="card streak-card">
        <div>
          <div className="status-text">{s.streakTitle}</div>
          <div className="streak-num">
            {summary.currentStreak} {s.daysUnit}
          </div>
        </div>
        <div className="btn-row" style={{ marginTop: 0 }}>
          <button className="btn" onClick={() => void handleExport()}>
            {s.exportCsv}
          </button>
          <button className="btn btn-danger" onClick={() => void handleClear()}>
            {s.clearStats}
          </button>
        </div>
      </div>

      {notice && (
        <div className="card" style={{ marginBottom: 14, padding: "10px 14px", fontSize: 12 }}>
          {notice}
        </div>
      )}

      <div className="card">
        <h3 className="section-title">{s.recent7Days}</h3>
        {summary.recentDays.length === 0 ? (
          <div className="status-text">{s.noData}</div>
        ) : (
          <table className="data-table">
            <thead>
              <tr>
                <th>{s.colDate}</th>
                <th>{s.colWork}</th>
                <th>{s.colRest}</th>
                <th>{s.colDone}</th>
                <th>{s.colSkip}</th>
              </tr>
            </thead>
            <tbody>
              {summary.recentDays.map((day) => (
                <tr key={day.date}>
                  <td>{day.date}</td>
                  <td>{(day.workingSeconds / 60).toFixed(1)}</td>
                  <td>{(day.restingSeconds / 60).toFixed(1)}</td>
                  <td>
                    <div className="bar-row">
                      <span>{day.completedBreaks}</span>
                      <div className="bar-track">
                        <div
                          className="bar-fill"
                          style={{ width: `${(day.completedBreaks / maxBreaks) * 100}%` }}
                        />
                      </div>
                    </div>
                  </td>
                  <td>{day.skipCount}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
};
