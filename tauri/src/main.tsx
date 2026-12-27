import React, { useEffect, useState } from "react";
import ReactDOM from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { AppConfig, AppSnapshot } from "./types";
import { t } from "./i18n";
import { MainView } from "./components/MainView";
import { SettingsView } from "./components/SettingsView";
import { StatsView } from "./components/StatsView";
import { OverlayView } from "./components/OverlayView";
import { playChime } from "./sound";
import "./styles.css";

type Tab = "home" | "stats" | "settings";

function applyTheme(mode: AppConfig["themeMode"]) {
  const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
  const resolved = mode === "system" ? (prefersDark ? "dark" : "light") : mode;
  document.documentElement.dataset.theme = resolved;
}

const App: React.FC = () => {
  const currentWindow = getCurrentWindow();
  const isOverlay = currentWindow.label.startsWith("overlay-");
  const [tab, setTab] = useState<Tab>("home");
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [snapshot, setSnapshot] = useState<AppSnapshot | null>(null);
  const [error, setError] = useState<string | null>(null);
  const prevPhaseRef = React.useRef<AppSnapshot["phase"] | null>(null);
  const soundEnabledRef = React.useRef<boolean>(true);

  useEffect(() => {
    soundEnabledRef.current = config?.soundEnabled ?? true;
  }, [config?.soundEnabled]);

  useEffect(() => {
    if (isOverlay) {
      document.body.classList.add("overlay-mode");
    }
    let unlisten: (() => void) | undefined;
    const init = async () => {
      try {
        const [cfg, snap] = await Promise.all([
          invoke<AppConfig>("get_config"),
          invoke<AppSnapshot>("get_snapshot"),
        ]);
        setConfig(cfg);
        setSnapshot(snap);
        prevPhaseRef.current = snap.phase;
        soundEnabledRef.current = cfg.soundEnabled;
        applyTheme(cfg.themeMode);
        unlisten = await listen<AppSnapshot>("state-update", (event) => {
          const next = event.payload;
          if (!isOverlay && soundEnabledRef.current) {
            const prev = prevPhaseRef.current;
            if (prev && prev !== next.phase) {
              if (next.phase === "resting") {
                playChime("start");
              } else if (next.phase === "restFinished") {
                playChime("end");
              }
            }
          }
          prevPhaseRef.current = next.phase;
          setSnapshot(next);
        });
      } catch (err) {
        setError(String(err));
      }
    };
    void init();
    return () => {
      unlisten?.();
    };
  }, [isOverlay]);

  useEffect(() => {
    if (!config) return;
    applyTheme(config.themeMode);
    if (config.themeMode !== "system") return;
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    const listener = () => applyTheme("system");
    mq.addEventListener("change", listener);
    return () => mq.removeEventListener("change", listener);
  }, [config?.themeMode]);

  if (error) {
    return (
      <div className="overlay-backdrop" style={{ background: "var(--bg)" }}>
        <div className="overlay-card">
          <p className="overlay-tip">EyeCare</p>
          <div className="status-text">{error}</div>
          <button className="btn btn-primary" onClick={() => void currentWindow.hide()}>
            Close
          </button>
        </div>
      </div>
    );
  }

  if (!config || !snapshot) {
    return null;
  }

  if (isOverlay) {
    return <OverlayView snapshot={snapshot} config={config} />;
  }

  const s = t(config.language);

  return (
    <div className="app-shell">
      <header className="topbar">
        <div className="brand">
          <span className="brand-dot" />
          <span className="brand-title">{s.appName}</span>
        </div>
        <nav className="nav-tabs">
          <button
            className={`nav-tab ${tab === "home" ? "active" : ""}`}
            onClick={() => setTab("home")}
          >
            {s.navHome}
          </button>
          <button
            className={`nav-tab ${tab === "stats" ? "active" : ""}`}
            onClick={() => setTab("stats")}
          >
            {s.navStats}
          </button>
          <button
            className={`nav-tab ${tab === "settings" ? "active" : ""}`}
            onClick={() => setTab("settings")}
          >
            {s.navSettings}
          </button>
        </nav>
      </header>

      <main className="content">
        {tab === "home" && <MainView snapshot={snapshot} config={config} />}
        {tab === "stats" && <StatsView config={config} />}
        {tab === "settings" && <SettingsView config={config} onSaved={setConfig} />}
      </main>
    </div>
  );
};

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>
);
