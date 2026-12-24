using System;
using System.Diagnostics;
using System.Globalization;

namespace ProjectEye.Core.Service
{
    /// <summary>
    /// 用眼状态跟踪器（纯逻辑，无 UI/文件依赖，时钟可注入，便于单元测试）。
    /// 记录：已确认的连续工作时长（单调时钟）、未确认（离开/暂停）时长、最近一次确认休息的时间。
    /// </summary>
    public class WorkStateTracker
    {
        private readonly Func<DateTime> wallClock;
        private readonly Func<TimeSpan> monotonicClock;
        private TimeSpan savedKnownWork;
        private TimeSpan? knownWorkStart;
        private TimeSpan savedUnconfirmed;
        private DateTime? unconfirmedSince;
        private DateTime? lastConfirmedRest;
        private bool restInProgress;

        public WorkStateTracker() : this(() => DateTime.Now, CreateDefaultMonotonicClock()) { }

        public WorkStateTracker(Func<DateTime> wallClock, Func<TimeSpan> monotonicClock)
        {
            if (wallClock == null) throw new ArgumentNullException("wallClock");
            if (monotonicClock == null) throw new ArgumentNullException("monotonicClock");
            this.wallClock = wallClock;
            this.monotonicClock = monotonicClock;
        }

        private static Func<TimeSpan> CreateDefaultMonotonicClock()
        {
            var sw = Stopwatch.StartNew();
            return () => sw.Elapsed;
        }

        /// <summary>已确认的连续工作时长（基于单调时钟，不受系统时间跳变影响）。</summary>
        public TimeSpan KnownWorkTime
        {
            get { return savedKnownWork + (knownWorkStart.HasValue ? Positive(monotonicClock() - knownWorkStart.Value) : TimeSpan.Zero); }
        }

        /// <summary>未确认时长（离开、暂停或退出期间，无法确定是否真的休息）。</summary>
        public TimeSpan UnconfirmedTime
        {
            get { return savedUnconfirmed + (unconfirmedSince.HasValue ? Positive(wallClock() - unconfirmedSince.Value) : TimeSpan.Zero); }
        }

        public DateTime? LastConfirmedRest { get { return lastConfirmedRest; } }

        public bool IsRestInProgress { get { return restInProgress; } }

        public bool IsWorkRunning { get { return knownWorkStart.HasValue; } }

        public bool IsUnconfirmed { get { return unconfirmedSince.HasValue; } }

        /// <summary>开始/继续累计工作时长。休息进行中时不生效。</summary>
        public void ResumeWork()
        {
            if (restInProgress || knownWorkStart.HasValue) return;
            knownWorkStart = monotonicClock();
        }

        /// <summary>暂停累计工作时长。</summary>
        public void PauseWork()
        {
            if (!knownWorkStart.HasValue) return;
            savedKnownWork += Positive(monotonicClock() - knownWorkStart.Value);
            knownWorkStart = null;
        }

        public void BeginRest()
        {
            restInProgress = true;
            PauseWork();
        }

        /// <summary>确认完成休息：清零工作/未确认时长并记录时间。</summary>
        public void ConfirmRest()
        {
            restInProgress = false;
            knownWorkStart = null;
            savedKnownWork = TimeSpan.Zero;
            savedUnconfirmed = TimeSpan.Zero;
            unconfirmedSince = null;
            lastConfirmedRest = wallClock();
        }

        public void BeginUnconfirmed()
        {
            if (unconfirmedSince.HasValue) return;
            PauseWork();
            unconfirmedSince = wallClock();
        }

        public void EndUnconfirmed()
        {
            if (!unconfirmedSince.HasValue) return;
            savedUnconfirmed += Positive(wallClock() - unconfirmedSince.Value);
            unconfirmedSince = null;
        }

        /// <summary>序列化为 4 行文本（与旧版 work-state.txt 格式兼容）。</summary>
        public string[] Save()
        {
            return new[]
            {
                KnownWorkTime.Ticks.ToString(CultureInfo.InvariantCulture),
                savedUnconfirmed.Ticks.ToString(CultureInfo.InvariantCulture),
                unconfirmedSince.HasValue ? unconfirmedSince.Value.ToString("o") : "",
                lastConfirmedRest.HasValue ? lastConfirmedRest.Value.ToString("o") : ""
            };
        }

        /// <summary>从文本加载（幂等：先重置全部字段，非法行忽略）。</summary>
        public void Load(string[] data)
        {
            savedKnownWork = TimeSpan.Zero;
            knownWorkStart = null;
            savedUnconfirmed = TimeSpan.Zero;
            unconfirmedSince = null;
            lastConfirmedRest = null;
            restInProgress = false;

            if (data == null) return;
            long ticks;
            DateTime date;
            if (data.Length > 0 && long.TryParse(data[0], NumberStyles.Integer, CultureInfo.InvariantCulture, out ticks) && ticks >= 0)
                savedKnownWork = TimeSpan.FromTicks(ticks);
            if (data.Length > 1 && long.TryParse(data[1], NumberStyles.Integer, CultureInfo.InvariantCulture, out ticks) && ticks >= 0)
                savedUnconfirmed = TimeSpan.FromTicks(ticks);
            if (data.Length > 2 && DateTime.TryParse(data[2], null, DateTimeStyles.RoundtripKind, out date))
                unconfirmedSince = date;
            if (data.Length > 3 && DateTime.TryParse(data[3], null, DateTimeStyles.RoundtripKind, out date))
                lastConfirmedRest = date;
        }

        /// <summary>时钟异常回拨时不产生负时长。</summary>
        private static TimeSpan Positive(TimeSpan span)
        {
            return span < TimeSpan.Zero ? TimeSpan.Zero : span;
        }
    }
}
