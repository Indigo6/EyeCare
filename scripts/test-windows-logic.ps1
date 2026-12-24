$ErrorActionPreference = "Stop"

$RepoRoot = Split-Path -Parent $PSScriptRoot
$Csc = "C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
if (-not (Test-Path $Csc)) {
    throw "csc.exe not found at $Csc"
}

$WorkDir = Join-Path $env:TEMP "projecteye-logic-tests"
New-Item -ItemType Directory -Force $WorkDir | Out-Null

$Harness = @'
using System;
using ProjectEye.Core.Service;

class LogicTestRunner
{
    private static int passed = 0;
    private static int failed = 0;

    private static void Check(bool condition, string name)
    {
        if (condition) { passed++; }
        else { failed++; Console.WriteLine("FAIL: " + name); }
    }

    static void Main()
    {
        TestWorkStateTracker();
        TestSkipPolicy();
        TestIdleDetector();
        TestRestTipProvider();
        TestStreakCalculator();
        Console.WriteLine(string.Format("Logic tests finished: {0} passed, {1} failed", passed, failed));
        Environment.Exit(failed == 0 ? 0 : 1);
    }

    static void TestWorkStateTracker()
    {
        var wall = new DateTime(2026, 1, 1, 9, 0, 0, DateTimeKind.Local);
        var mono = TimeSpan.Zero;
        Action<int> advance = mins => { wall = wall.AddMinutes(mins); mono = mono.Add(TimeSpan.FromMinutes(mins)); };

        var t = new WorkStateTracker(() => wall, () => mono);
        t.ResumeWork();
        advance(10);
        t.PauseWork();
        advance(30);
        t.ResumeWork();
        advance(5);
        Check(t.KnownWorkTime == TimeSpan.FromMinutes(15), "WorkTime accumulates only while running");

        // Wall-clock jump forward/backward must not affect KnownWorkTime
        wall = wall.AddHours(3);
        Check(t.KnownWorkTime == TimeSpan.FromMinutes(15), "KnownWorkTime immune to wall clock forward jump");
        wall = wall.AddHours(-6);
        Check(t.KnownWorkTime == TimeSpan.FromMinutes(15), "KnownWorkTime immune to wall clock backward jump");

        t.BeginRest();
        t.ResumeWork();
        advance(5);
        Check(t.IsRestInProgress && !t.IsWorkRunning && t.KnownWorkTime == TimeSpan.FromMinutes(15), "BeginRest blocks ResumeWork");

        t.ConfirmRest();
        Check(t.KnownWorkTime == TimeSpan.Zero && t.UnconfirmedTime == TimeSpan.Zero && !t.IsRestInProgress && t.LastConfirmedRest == wall, "ConfirmRest resets all");

        t.ResumeWork();
        advance(12);
        t.BeginUnconfirmed();
        advance(3);
        t.EndUnconfirmed();
        t.BeginUnconfirmed();
        var lines = t.Save();

        var t2 = new WorkStateTracker(() => wall, () => mono);
        t2.Load(lines);
        Check(t2.KnownWorkTime == TimeSpan.FromMinutes(12) && t2.UnconfirmedTime == TimeSpan.FromMinutes(3) && t2.IsUnconfirmed, "Save/Load roundtrip");

        // Idempotent reload with garbage resets previous fields
        t2.Load(new[] { "abc", "-5", "bad-date", "" });
        Check(t2.KnownWorkTime == TimeSpan.Zero && t2.UnconfirmedTime == TimeSpan.Zero && !t2.IsUnconfirmed && !t2.LastConfirmedRest.HasValue, "Load resets state on garbage");
        t2.Load(null);
        Check(t2.KnownWorkTime == TimeSpan.Zero, "Load(null) safe");
    }

    static void TestSkipPolicy()
    {
        Check(SkipPolicy.Decide(0, 2, 4) == SkipDecision.Allow, "Skip 1 allow");
        Check(SkipPolicy.Decide(1, 2, 4) == SkipDecision.Confirm, "Skip 2 confirm");
        Check(SkipPolicy.Decide(2, 2, 4) == SkipDecision.Confirm, "Skip 3 confirm");
        Check(SkipPolicy.Decide(3, 2, 4) == SkipDecision.AutoShortRest, "Skip 4 auto short rest");
        Check(SkipPolicy.Decide(5, 0, 0) == SkipDecision.Allow, "Disabled thresholds allow");
        Check(SkipPolicy.Decide(0, 0, 1) == SkipDecision.AutoShortRest, "Auto threshold 1 immediate");
        Check(SkipPolicy.Decide(1, 3, 2) == SkipDecision.AutoShortRest, "Auto threshold overrides confirm");
        Check(SkipPolicy.Decide(-3, 2, 4) == SkipDecision.Allow, "Negative skips safe");
        Check(SkipPolicy.ClampThreshold(-1) == 0 && SkipPolicy.ClampThreshold(99) == 10, "ClampThreshold bounds");
        Check(SkipPolicy.ShortRestSeconds(20) == 10, "ShortRest 20->10");
        Check(SkipPolicy.ShortRestSeconds(60) == 30, "ShortRest 60->30");
        Check(SkipPolicy.ShortRestSeconds(12) == 10, "ShortRest 12->10 min");
        Check(SkipPolicy.ShortRestSeconds(8) == 8, "ShortRest 8->8 cap");
        Check(SkipPolicy.ShortRestSeconds(0) == 10, "ShortRest 0->10 fallback");
    }

    static void TestIdleDetector()
    {
        Check(IdleDetector.ComputeIdleTime(500u, uint.MaxValue - 999u) == TimeSpan.FromMilliseconds(1500), "TickCount wrap-around");
        Check(!IdleDetector.IsUserAway(TimeSpan.FromSeconds(10), TimeSpan.FromMinutes(5), false, false), "Keyboard active not away");
        Check(IdleDetector.IsUserAway(TimeSpan.FromMinutes(5), TimeSpan.FromMinutes(5), false, false), "Idle threshold away");
        Check(!IdleDetector.IsUserAway(TimeSpan.FromMinutes(30), TimeSpan.FromMinutes(5), false, true), "Audio playing not away");
        Check(IdleDetector.IsUserAway(null, TimeSpan.FromMinutes(5), false, false), "Fallback away when cursor static");
        Check(!IdleDetector.IsUserAway(null, TimeSpan.FromMinutes(5), true, false), "Fallback present when cursor moved");
        Check(IdleDetector.IsUserBack(TimeSpan.FromSeconds(5), TimeSpan.FromMinutes(1), false), "Back on keyboard input");
        Check(!IdleDetector.IsUserBack(TimeSpan.FromMinutes(2), TimeSpan.FromMinutes(1), false), "Still away when idle exceeds window");
        Check(IdleDetector.IsUserBack(null, TimeSpan.FromMinutes(1), true), "Back fallback on cursor");
    }

    static void TestRestTipProvider()
    {
        var def = RestTipProvider.DefaultTips[0];
        Check(RestTipProvider.ResolveTip(def, def, 0) == RestTipProvider.DefaultTips[0], "Tip rotation 0");
        Check(RestTipProvider.ResolveTip(def, def, 1) == RestTipProvider.DefaultTips[1], "Tip rotation 1");
        Check(RestTipProvider.ResolveTip(def, def, RestTipProvider.DefaultTips.Length) == RestTipProvider.DefaultTips[0], "Tip rotation wraps");
        Check(RestTipProvider.ResolveTip("", def, 2) == RestTipProvider.DefaultTips[2], "Empty configured tip rotates");
        Check(RestTipProvider.ResolveTip("自定义文案", def, 2) == "自定义文案", "Custom tip preserved");

        var list = new System.Collections.Generic.List<string> { "zoom" };
        int added = RestTipProvider.MergeUnique(list, new[] { "Zoom", "Feishu", "  ", "feishu" });
        Check(added == 1 && list.Count == 2, "MergeUnique case-insensitive dedup");
    }

    static void TestStreakCalculator()
    {
        var today = new DateTime(2026, 12, 23);
        Check(StreakCalculator.CalculateCurrentStreak(null, today) == 0, "Null dates streak 0");
        Check(StreakCalculator.CalculateCurrentStreak(new[] { today, today.AddDays(-1), today.AddDays(-2) }, today) == 3, "3-day streak including today");
        Check(StreakCalculator.CalculateCurrentStreak(new[] { today.AddDays(-1), today.AddDays(-2) }, today) == 2, "2-day streak preserved before today completes");
        Check(StreakCalculator.CalculateCurrentStreak(new[] { today.AddDays(-2), today.AddDays(-3) }, today) == 0, "Broken streak returns 0");
        Check(StreakCalculator.CalculateCurrentStreak(new[] { today, today, today.AddDays(-1) }, today) == 2, "Duplicate dates deduplicated");
    }
}
'@

$HarnessPath = Join-Path $WorkDir "LogicTestRunner.cs"
$ExePath = Join-Path $WorkDir "LogicTestRunner.exe"
Set-Content -Path $HarnessPath -Value $Harness -Encoding UTF8

$Sources = @(
    $HarnessPath,
    (Join-Path $RepoRoot "src\Local\ProjectEye\Core\Service\WorkStateTracker.cs"),
    (Join-Path $RepoRoot "src\Local\ProjectEye\Core\Service\SkipPolicy.cs"),
    (Join-Path $RepoRoot "src\Local\ProjectEye\Core\Service\IdleDetector.cs"),
    (Join-Path $RepoRoot "src\Local\ProjectEye\Core\Service\RestTipProvider.cs"),
    (Join-Path $RepoRoot "src\Local\ProjectEye\Core\Service\StreakCalculator.cs")
)

& $Csc /nologo /warn:4 /out:$ExePath @Sources
if ($LASTEXITCODE -ne 0) { throw "Compilation failed" }

& $ExePath
if ($LASTEXITCODE -ne 0) { throw "Logic tests failed" }
