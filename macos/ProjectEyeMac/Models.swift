import AppKit
import Foundation

enum AppLanguage: String, Codable, CaseIterable {
    case chinese
    case english

    var displayName: String { self == .chinese ? "中文" : "English" }
}

enum ThemeMode: String, Codable, CaseIterable {
    case system
    case light
    case dark

    var displayName: String {
        switch self {
        case .system: return "跟随系统"
        case .light: return "浅色"
        case .dark: return "深色"
        }
    }
}

struct AppSettings: Codable, Equatable {
    static let defaultReminderText = "身体健康比工作重要哦～起身活动活动，眺望远处休息休息眼睛吧！"

    var workMinutes = 20
    var restSeconds = 20
    var remindersEnabled = true
    var soundEnabled = true
    var soundPath = ""
    var statisticsEnabled = true
    var leaveDetectionEnabled = false
    var idleThresholdSeconds = 120
    var launchAtLogin = false

    var skipWhenFullscreen = true
    var processSkipEnabled = false
    var processAllowlist: [String] = []
    var disableSkip = false
    var askBeforeRest = true
    var autoStartRest = true
    var promptTimeoutSeconds = 20
    var clickThroughOverlay = false
    var confirmBeforeEndingRest = true

    var preAlertEnabled = false
    var preAlertSeconds = 20
    var preAlertSound = true
    var preAlertTitle = "Project Eye"
    var preAlertMessage = "即将休息，请将视线移向至少 6 米外。"

    var themeMode = ThemeMode.system
    var autoDarkMode = false
    var darkStartHour = 18
    var darkEndHour = 6
    var accentHex = "#4F6BED"
    var overlayOpacity = 0.96
    var reminderText = AppSettings.defaultReminderText
    var consecutiveSkipThreshold: Int?
    var autoRestSkipThreshold: Int?
    var showReminderFeedback: Bool?
    var overlayTextSize = 34.0
    var animationsEnabled = true
    var language = AppLanguage.chinese

    var tomatoEnabled = false
    var tomatoWorkMinutes = 25
    var tomatoShortRestMinutes = 5
    var tomatoLongRestMinutes = 30
    var tomatoInteractive = false
    var tomatoStartSound = true
    var tomatoEndSound = true

    var pauseShortcut = "⌥⌘P"
    var restShortcut = "⌥⌘R"
    var tomatoShortcut = "⌥⌘T"

    static let defaults = AppSettings()

    enum CodingKeys: String, CodingKey {
        case workMinutes, restSeconds, remindersEnabled, soundEnabled, soundPath
        case statisticsEnabled, leaveDetectionEnabled, idleThresholdSeconds, launchAtLogin
        case skipWhenFullscreen, processSkipEnabled, processAllowlist, disableSkip
        case askBeforeRest, autoStartRest, promptTimeoutSeconds, clickThroughOverlay
        case confirmBeforeEndingRest
        case preAlertEnabled, preAlertSeconds, preAlertSound, preAlertTitle, preAlertMessage
        case themeMode, autoDarkMode, darkStartHour, darkEndHour, accentHex, overlayOpacity
        case reminderText, consecutiveSkipThreshold, autoRestSkipThreshold, showReminderFeedback
        case overlayTextSize, animationsEnabled, language
        case tomatoEnabled, tomatoWorkMinutes, tomatoShortRestMinutes, tomatoLongRestMinutes
        case tomatoInteractive, tomatoStartSound, tomatoEndSound
        case pauseShortcut, restShortcut, tomatoShortcut
        case overlayTitle, overlayMessage, reminderAction
    }

    init() {}

    init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        workMinutes = try container.decodeIfPresent(Int.self, forKey: .workMinutes) ?? 20
        restSeconds = try container.decodeIfPresent(Int.self, forKey: .restSeconds) ?? 20
        remindersEnabled = try container.decodeIfPresent(Bool.self, forKey: .remindersEnabled) ?? true
        soundEnabled = try container.decodeIfPresent(Bool.self, forKey: .soundEnabled) ?? true
        soundPath = try container.decodeIfPresent(String.self, forKey: .soundPath) ?? ""
        statisticsEnabled = try container.decodeIfPresent(Bool.self, forKey: .statisticsEnabled) ?? true
        leaveDetectionEnabled = try container.decodeIfPresent(Bool.self, forKey: .leaveDetectionEnabled) ?? false
        idleThresholdSeconds = try container.decodeIfPresent(Int.self, forKey: .idleThresholdSeconds) ?? 120
        launchAtLogin = try container.decodeIfPresent(Bool.self, forKey: .launchAtLogin) ?? false
        skipWhenFullscreen = try container.decodeIfPresent(Bool.self, forKey: .skipWhenFullscreen) ?? true
        processSkipEnabled = try container.decodeIfPresent(Bool.self, forKey: .processSkipEnabled) ?? false
        processAllowlist = try container.decodeIfPresent([String].self, forKey: .processAllowlist) ?? []
        disableSkip = try container.decodeIfPresent(Bool.self, forKey: .disableSkip) ?? false
        askBeforeRest = try container.decodeIfPresent(Bool.self, forKey: .askBeforeRest) ?? true
        autoStartRest = try container.decodeIfPresent(Bool.self, forKey: .autoStartRest) ?? true
        promptTimeoutSeconds = try container.decodeIfPresent(Int.self, forKey: .promptTimeoutSeconds) ?? 20
        clickThroughOverlay = try container.decodeIfPresent(Bool.self, forKey: .clickThroughOverlay) ?? false
        confirmBeforeEndingRest = try container.decodeIfPresent(Bool.self, forKey: .confirmBeforeEndingRest) ?? true
        preAlertEnabled = try container.decodeIfPresent(Bool.self, forKey: .preAlertEnabled) ?? false
        preAlertSeconds = try container.decodeIfPresent(Int.self, forKey: .preAlertSeconds) ?? 20
        preAlertSound = try container.decodeIfPresent(Bool.self, forKey: .preAlertSound) ?? true
        preAlertTitle = try container.decodeIfPresent(String.self, forKey: .preAlertTitle) ?? "Project Eye"
        preAlertMessage = try container.decodeIfPresent(String.self, forKey: .preAlertMessage) ?? "即将休息，请将视线移向至少 6 米外。"
        themeMode = try container.decodeIfPresent(ThemeMode.self, forKey: .themeMode) ?? .system
        autoDarkMode = try container.decodeIfPresent(Bool.self, forKey: .autoDarkMode) ?? false
        darkStartHour = try container.decodeIfPresent(Int.self, forKey: .darkStartHour) ?? 18
        darkEndHour = try container.decodeIfPresent(Int.self, forKey: .darkEndHour) ?? 6
        accentHex = try container.decodeIfPresent(String.self, forKey: .accentHex) ?? "#4F6BED"
        overlayOpacity = try container.decodeIfPresent(Double.self, forKey: .overlayOpacity) ?? 0.96
        if let text = try container.decodeIfPresent(String.self, forKey: .reminderText) {
            reminderText = text
        } else {
            let legacyAction = try container.decodeIfPresent(String.self, forKey: .reminderAction)?
                .trimmingCharacters(in: .whitespacesAndNewlines)
            if let legacyAction, !legacyAction.isEmpty {
                reminderText = legacyAction
            } else {
                let title = try container.decodeIfPresent(String.self, forKey: .overlayTitle)?
                    .trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
                let message = try container.decodeIfPresent(String.self, forKey: .overlayMessage)?
                    .trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
                if title == "该让眼睛休息一下了 😎", message == "请眺望至少 6 米外的地方" {
                    reminderText = AppSettings.defaultReminderText
                } else if !title.isEmpty, !message.isEmpty {
                    reminderText = "\(title)\n\(message)"
                } else if !title.isEmpty {
                    reminderText = title
                } else if !message.isEmpty {
                    reminderText = message
                } else {
                    reminderText = AppSettings.defaultReminderText
                }
            }
        }
        consecutiveSkipThreshold = try container.decodeIfPresent(Int.self, forKey: .consecutiveSkipThreshold)
        autoRestSkipThreshold = try container.decodeIfPresent(Int.self, forKey: .autoRestSkipThreshold)
        showReminderFeedback = try container.decodeIfPresent(Bool.self, forKey: .showReminderFeedback)
        overlayTextSize = try container.decodeIfPresent(Double.self, forKey: .overlayTextSize) ?? 34.0
        animationsEnabled = try container.decodeIfPresent(Bool.self, forKey: .animationsEnabled) ?? true
        language = try container.decodeIfPresent(AppLanguage.self, forKey: .language) ?? .chinese
        tomatoEnabled = try container.decodeIfPresent(Bool.self, forKey: .tomatoEnabled) ?? false
        tomatoWorkMinutes = try container.decodeIfPresent(Int.self, forKey: .tomatoWorkMinutes) ?? 25
        tomatoShortRestMinutes = try container.decodeIfPresent(Int.self, forKey: .tomatoShortRestMinutes) ?? 5
        tomatoLongRestMinutes = try container.decodeIfPresent(Int.self, forKey: .tomatoLongRestMinutes) ?? 30
        tomatoInteractive = try container.decodeIfPresent(Bool.self, forKey: .tomatoInteractive) ?? false
        tomatoStartSound = try container.decodeIfPresent(Bool.self, forKey: .tomatoStartSound) ?? true
        tomatoEndSound = try container.decodeIfPresent(Bool.self, forKey: .tomatoEndSound) ?? true
        pauseShortcut = try container.decodeIfPresent(String.self, forKey: .pauseShortcut) ?? "⌥⌘P"
        restShortcut = try container.decodeIfPresent(String.self, forKey: .restShortcut) ?? "⌥⌘R"
        tomatoShortcut = try container.decodeIfPresent(String.self, forKey: .tomatoShortcut) ?? "⌥⌘T"
    }

    func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encode(workMinutes, forKey: .workMinutes)
        try container.encode(restSeconds, forKey: .restSeconds)
        try container.encode(remindersEnabled, forKey: .remindersEnabled)
        try container.encode(soundEnabled, forKey: .soundEnabled)
        try container.encode(soundPath, forKey: .soundPath)
        try container.encode(statisticsEnabled, forKey: .statisticsEnabled)
        try container.encode(leaveDetectionEnabled, forKey: .leaveDetectionEnabled)
        try container.encode(idleThresholdSeconds, forKey: .idleThresholdSeconds)
        try container.encode(launchAtLogin, forKey: .launchAtLogin)
        try container.encode(skipWhenFullscreen, forKey: .skipWhenFullscreen)
        try container.encode(processSkipEnabled, forKey: .processSkipEnabled)
        try container.encode(processAllowlist, forKey: .processAllowlist)
        try container.encode(disableSkip, forKey: .disableSkip)
        try container.encode(askBeforeRest, forKey: .askBeforeRest)
        try container.encode(autoStartRest, forKey: .autoStartRest)
        try container.encode(promptTimeoutSeconds, forKey: .promptTimeoutSeconds)
        try container.encode(clickThroughOverlay, forKey: .clickThroughOverlay)
        try container.encode(confirmBeforeEndingRest, forKey: .confirmBeforeEndingRest)
        try container.encode(preAlertEnabled, forKey: .preAlertEnabled)
        try container.encode(preAlertSeconds, forKey: .preAlertSeconds)
        try container.encode(preAlertSound, forKey: .preAlertSound)
        try container.encode(preAlertTitle, forKey: .preAlertTitle)
        try container.encode(preAlertMessage, forKey: .preAlertMessage)
        try container.encode(themeMode, forKey: .themeMode)
        try container.encode(autoDarkMode, forKey: .autoDarkMode)
        try container.encode(darkStartHour, forKey: .darkStartHour)
        try container.encode(darkEndHour, forKey: .darkEndHour)
        try container.encode(accentHex, forKey: .accentHex)
        try container.encode(overlayOpacity, forKey: .overlayOpacity)
        try container.encode(reminderText, forKey: .reminderText)
        try container.encodeIfPresent(consecutiveSkipThreshold, forKey: .consecutiveSkipThreshold)
        try container.encodeIfPresent(autoRestSkipThreshold, forKey: .autoRestSkipThreshold)
        try container.encodeIfPresent(showReminderFeedback, forKey: .showReminderFeedback)
        try container.encode(overlayTextSize, forKey: .overlayTextSize)
        try container.encode(animationsEnabled, forKey: .animationsEnabled)
        try container.encode(language, forKey: .language)
        try container.encode(tomatoEnabled, forKey: .tomatoEnabled)
        try container.encode(tomatoWorkMinutes, forKey: .tomatoWorkMinutes)
        try container.encode(tomatoShortRestMinutes, forKey: .tomatoShortRestMinutes)
        try container.encode(tomatoLongRestMinutes, forKey: .tomatoLongRestMinutes)
        try container.encode(tomatoInteractive, forKey: .tomatoInteractive)
        try container.encode(tomatoStartSound, forKey: .tomatoStartSound)
        try container.encode(tomatoEndSound, forKey: .tomatoEndSound)
        try container.encode(pauseShortcut, forKey: .pauseShortcut)
        try container.encode(restShortcut, forKey: .restShortcut)
        try container.encode(tomatoShortcut, forKey: .tomatoShortcut)
    }

    var resolvedReminderText: String {
        let value = reminderText.trimmingCharacters(in: .whitespacesAndNewlines)
        return value.isEmpty ? Self.defaultReminderText : value
    }

    var resolvedConsecutiveSkipThreshold: Int {
        consecutiveSkipThreshold ?? SkipPolicy.defaultConfirmThreshold
    }

    var resolvedAutoRestSkipThreshold: Int {
        autoRestSkipThreshold ?? SkipPolicy.defaultAutoRestThreshold
    }

    var resolvedShowReminderFeedback: Bool {
        showReminderFeedback ?? true
    }

    mutating func sanitize() {
        workMinutes = workMinutes.clamped(to: 1...240)
        restSeconds = restSeconds.clamped(to: 1...3600)
        idleThresholdSeconds = idleThresholdSeconds.clamped(to: 30...3600)
        promptTimeoutSeconds = promptTimeoutSeconds.clamped(to: 5...300)
        preAlertSeconds = preAlertSeconds.clamped(to: 5...300)
        darkStartHour = darkStartHour.clamped(to: 0...23)
        darkEndHour = darkEndHour.clamped(to: 0...23)
        overlayOpacity = overlayOpacity.clamped(to: 0.25...1)
        overlayTextSize = overlayTextSize.clamped(to: 18...72)
        tomatoWorkMinutes = tomatoWorkMinutes.clamped(to: 1...180)
        tomatoShortRestMinutes = tomatoShortRestMinutes.clamped(to: 1...60)
        tomatoLongRestMinutes = tomatoLongRestMinutes.clamped(to: 1...120)
        let trimmedReminderText = reminderText.trimmingCharacters(in: .whitespacesAndNewlines)
        reminderText = trimmedReminderText.isEmpty ? Self.defaultReminderText : trimmedReminderText
        if let consecutiveSkipThreshold {
            self.consecutiveSkipThreshold = consecutiveSkipThreshold.clamped(to: 0...SkipPolicy.maxThreshold)
        }
        if let autoRestSkipThreshold {
            self.autoRestSkipThreshold = autoRestSkipThreshold.clamped(to: 0...SkipPolicy.maxThreshold)
        }
        processAllowlist = processAllowlist
            .map { $0.trimmingCharacters(in: .whitespacesAndNewlines) }
            .filter { !$0.isEmpty }
    }
}

final class SettingsStore {
    private(set) var settings: AppSettings
    private let fileURL: URL

    init(baseDirectory: URL? = nil) {
        let root = baseDirectory ?? FileManager.default.urls(
            for: .applicationSupportDirectory,
            in: .userDomainMask
        ).first!.appendingPathComponent("ProjectEye", isDirectory: true)
        fileURL = root.appendingPathComponent("settings.json")
        try? FileManager.default.createDirectory(
            at: root,
            withIntermediateDirectories: true
        )
        if
            let data = try? Data(contentsOf: fileURL),
            var decoded = try? JSONDecoder().decode(AppSettings.self, from: data)
        {
            decoded.sanitize()
            settings = decoded
        } else {
            settings = .defaults
        }
    }

    func save(_ newValue: AppSettings) throws {
        var value = newValue
        value.sanitize()
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
        try encoder.encode(value).write(to: fileURL, options: .atomic)
        settings = value
    }
}

private struct WorkHistoryState: Codable {
    var knownSeconds = 0
    var unconfirmedSeconds = 0
    var unconfirmedSince: Date?
    var lastConfirmedRest: Date?
}

final class WorkHistoryStore {
    private var state: WorkHistoryState
    private let fileURL: URL
    private var unsavedSeconds = 0

    init(baseDirectory: URL? = nil) {
        let root = baseDirectory ?? FileManager.default.urls(
            for: .applicationSupportDirectory, in: .userDomainMask
        ).first!.appendingPathComponent("ProjectEye", isDirectory: true)
        fileURL = root.appendingPathComponent("work-history.json")
        try? FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        state = (try? Data(contentsOf: fileURL)).flatMap { try? JSONDecoder().decode(WorkHistoryState.self, from: $0) }
            ?? WorkHistoryState()
    }

    var knownSeconds: Int { state.knownSeconds }
    var unconfirmedSeconds: Int {
        state.unconfirmedSeconds + max(0, Int(Date().timeIntervalSince(state.unconfirmedSince ?? Date())))
    }
    var lastConfirmedRest: Date? { state.lastConfirmedRest }

    func tickWork() {
        state.knownSeconds += 1
        unsavedSeconds += 1
        if unsavedSeconds >= 30 { save() }
    }

    func beginUnconfirmed() {
        guard state.unconfirmedSince == nil else { return }
        state.unconfirmedSince = Date()
        save()
    }

    func endUnconfirmed() {
        guard let start = state.unconfirmedSince else { return }
        state.unconfirmedSeconds += max(0, Int(Date().timeIntervalSince(start)))
        state.unconfirmedSince = nil
        save()
    }

    func confirmRest() {
        state = WorkHistoryState(lastConfirmedRest: Date())
        save()
    }

    func save() {
        unsavedSeconds = 0
        if let data = try? JSONEncoder().encode(state) {
            try? data.write(to: fileURL, options: .atomic)
        }
    }
}

struct DailyStatistics: Codable, Equatable {
    var date: String
    var workingSeconds = 0
    var restingSeconds = 0
    var skipCount = 0
    var completedBreaks = 0
    var tomatoCount = 0
    var tomatoRestartCount = 0
    var eyeTestScores: [Double] = []
}

final class StatisticsStore {
    private var records: [DailyStatistics] = []
    private let fileURL: URL
    private let calendar = Calendar.current

    init(baseDirectory: URL? = nil) {
        let root = baseDirectory ?? FileManager.default.urls(
            for: .applicationSupportDirectory,
            in: .userDomainMask
        ).first!.appendingPathComponent("ProjectEye", isDirectory: true)
        fileURL = root.appendingPathComponent("statistics.json")
        try? FileManager.default.createDirectory(
            at: root,
            withIntermediateDirectories: true
        )
        if
            let data = try? Data(contentsOf: fileURL),
            let decoded = try? JSONDecoder().decode([DailyStatistics].self, from: data)
        {
            records = decoded
        }
    }

    var allRecords: [DailyStatistics] {
        records.sorted { $0.date > $1.date }
    }

    var lastSevenDays: [DailyStatistics] {
        Array(allRecords.prefix(7))
    }

    /// 连续达标天数（每天至少完成 1 次休息；若今天尚未达标则延续截至昨天的连续天数）。
    func currentStreak(asOf today: Date = Date()) -> Int {
        let completedKeys = Set(records.filter { $0.completedBreaks > 0 }.map(\.date))
        var cursor = calendar.startOfDay(for: today)
        if !completedKeys.contains(Self.dateFormatter.string(from: cursor)) {
            guard let yesterday = calendar.date(byAdding: .day, value: -1, to: cursor),
                  completedKeys.contains(Self.dateFormatter.string(from: yesterday)) else {
                return 0
            }
            cursor = yesterday
        }
        var streak = 0
        while completedKeys.contains(Self.dateFormatter.string(from: cursor)) {
            streak += 1
            guard let prev = calendar.date(byAdding: .day, value: -1, to: cursor) else { break }
            cursor = prev
        }
        return streak
    }

    func todayRecord() -> DailyStatistics {
        let key = Self.dateFormatter.string(from: Date())
        if let record = records.first(where: { $0.date == key }) {
            return record
        }
        return DailyStatistics(date: key)
    }

    func addWorking(seconds: Int) { updateToday { $0.workingSeconds += seconds } }
    func addResting(seconds: Int) { updateToday { $0.restingSeconds += seconds } }
    func addSkip() { updateToday { $0.skipCount += 1 } }
    func addCompletedBreak() { updateToday { $0.completedBreaks += 1 } }
    func addTomato() { updateToday { $0.tomatoCount += 1 } }
    func addTomatoRestart() { updateToday { $0.tomatoRestartCount += 1 } }
    func addEyeScore(_ score: Double) { updateToday { $0.eyeTestScores.append(score) } }

    func exportCSV(to url: URL) throws {
        var csv = "date,working_minutes,resting_minutes,skips,breaks,tomatoes,tomato_restarts,eye_score\n"
        for item in allRecords {
            let eyeAverage = item.eyeTestScores.isEmpty
                ? ""
                : String(format: "%.1f", item.eyeTestScores.reduce(0, +) / Double(item.eyeTestScores.count))
            csv += [
                item.date,
                String(format: "%.1f", Double(item.workingSeconds) / 60),
                String(format: "%.1f", Double(item.restingSeconds) / 60),
                "\(item.skipCount)",
                "\(item.completedBreaks)",
                "\(item.tomatoCount)",
                "\(item.tomatoRestartCount)",
                eyeAverage
            ].joined(separator: ",") + "\n"
        }
        try csv.write(to: url, atomically: true, encoding: .utf8)
    }

    func clearAll() {
        records.removeAll()
        save()
    }

    private func updateToday(_ body: (inout DailyStatistics) -> Void) {
        let key = Self.dateFormatter.string(from: Date())
        if let index = records.firstIndex(where: { $0.date == key }) {
            body(&records[index])
        } else {
            var item = DailyStatistics(date: key)
            body(&item)
            records.append(item)
        }
        save()
    }

    private func save() {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
        if let data = try? encoder.encode(records) {
            try? data.write(to: fileURL, options: .atomic)
        }
    }

    private static let dateFormatter: DateFormatter = {
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier: "en_US_POSIX")
        formatter.dateFormat = "yyyy-MM-dd"
        return formatter
    }()
}

extension Comparable {
    func clamped(to range: ClosedRange<Self>) -> Self {
        min(max(self, range.lowerBound), range.upperBound)
    }
}

enum SkipDecision: Equatable {
    case allow
    case confirm
    case autoShortRest
}

enum SkipPolicy {
    static let maxThreshold = 10
    static let minShortRestSeconds = 10
    static let defaultConfirmThreshold = 2
    static let defaultAutoRestThreshold = 4

    static func decide(
        consecutiveSkips: Int,
        confirmThreshold: Int,
        autoRestThreshold: Int
    ) -> SkipDecision {
        let attempt = max(0, consecutiveSkips) + 1
        let safeAuto = autoRestThreshold.clamped(to: 0...maxThreshold)
        let safeConfirm = confirmThreshold.clamped(to: 0...maxThreshold)
        if safeAuto > 0 && attempt >= safeAuto {
            return .autoShortRest
        }
        if safeConfirm > 0 && attempt >= safeConfirm {
            return .confirm
        }
        return .allow
    }

    static func shortRestSeconds(normalRestSeconds: Int) -> Int {
        guard normalRestSeconds > 0 else { return minShortRestSeconds }
        let half = normalRestSeconds / 2
        return min(normalRestSeconds, max(minShortRestSeconds, half))
    }
}

enum RestTipProvider {
    static let defaultTips: [String] = [
        AppSettings.defaultReminderText,
        "把视线移向至少 6 米外的固定目标，慢慢完整地眨眼 10 次，滋润泪膜。",
        "离开屏幕 20 秒：先闭眼深呼吸 3 次，再向窗外远方放松睫状肌。",
        "让眼球顺时针、逆时针各缓慢画圈 3 次，随后起身伸展肩颈。",
        "站起来喝口水，看看远处的绿植或建筑轮廓，缓解连续盯屏疲劳。"
    ]

    static let meetingProcessPresets: [String] = [
        "zoom.us",
        "TencentMeeting",
        "Microsoft Teams",
        "Feishu",
        "Lark",
        "DingTalk",
        "FaceTime"
    ]

    static func resolveTip(configured: String, rotationIndex: Int) -> String {
        let trimmed = configured.trimmingCharacters(in: .whitespacesAndNewlines)
        if !trimmed.isEmpty && trimmed != AppSettings.defaultReminderText {
            return trimmed
        }
        let count = defaultTips.count
        let idx = ((rotationIndex % count) + count) % count
        return defaultTips[idx]
    }

    static func mergeUnique(existing: [String], presets: [String]) -> [String] {
        var result = existing.map { $0.trimmingCharacters(in: .whitespacesAndNewlines) }.filter { !$0.isEmpty }
        var seen = Set(result.map { $0.lowercased() })
        for item in presets {
            let trimmed = item.trimmingCharacters(in: .whitespacesAndNewlines)
            if !trimmed.isEmpty && seen.insert(trimmed.lowercased()).inserted {
                result.append(trimmed)
            }
        }
        return result
    }
}

extension NSColor {
    convenience init?(hex: String) {
        var value = hex.trimmingCharacters(in: .whitespacesAndNewlines)
        if value.hasPrefix("#") { value.removeFirst() }
        guard value.count == 6, let rgb = Int(value, radix: 16) else { return nil }
        self.init(
            red: CGFloat((rgb >> 16) & 0xff) / 255,
            green: CGFloat((rgb >> 8) & 0xff) / 255,
            blue: CGFloat(rgb & 0xff) / 255,
            alpha: 1
        )
    }
}
