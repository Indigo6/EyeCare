export type TimerPhase = "working" | "waitingForRest" | "resting" | "restFinished";

export interface AppConfig {
  workMinutes: number;
  restSeconds: number;
  remindersEnabled: boolean;
  leaveDetectionEnabled: boolean;
  idleThresholdSeconds: number;
  skipWhenFullscreen: boolean;
  processSkipEnabled: boolean;
  processAllowlist: string[];
  disableSkip: boolean;
  askBeforeRest: boolean;
  confirmBeforeEndingRest: boolean;
  showReminderFeedback: boolean;
  reminderText: string;
  consecutiveSkipThreshold: number;
  autoRestSkipThreshold: number;
  themeMode: "system" | "light" | "dark";
  overlayOpacity: number;
  language: "zh" | "en";
  soundEnabled: boolean;
  autostartEnabled: boolean;
}

export interface AppSnapshot {
  phase: TimerPhase;
  remainingSeconds: number;
  totalSeconds: number;
  isPaused: boolean;
  isAway: boolean;
  pauseRemainingSeconds: number | null;
  consecutiveSkips: number;
  snoozedMinutes: number;
  currentTip: string;
  notice: string | null;
  todayCompletedBreaks: number;
  todaySkipCount: number;
  knownWorkSeconds: number;
  unconfirmedSeconds: number;
}

export interface DailyRecord {
  date: string;
  workingSeconds: number;
  restingSeconds: number;
  completedBreaks: number;
  skipCount: number;
}

export interface StatsSummary {
  today: DailyRecord;
  currentStreak: number;
  recentDays: DailyRecord[];
}
