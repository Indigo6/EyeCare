using System;

namespace ProjectEye.Core.Service
{
    /// <summary>跳过休息时应采取的动作。</summary>
    public enum SkipDecision
    {
        /// <summary>直接允许跳过。</summary>
        Allow,
        /// <summary>需用户确认后才跳过。</summary>
        Confirm,
        /// <summary>不再允许跳过，自动开始一次短休息。</summary>
        AutoShortRest
    }

    /// <summary>
    /// 渐进式跳过策略（纯逻辑，无 UI 依赖）。
    /// 例：确认阈值=2、自动休息阈值=4 时，第 1 次直接跳过，第 2~3 次需确认，第 4 次起自动开始短休息。
    /// </summary>
    public static class SkipPolicy
    {
        public const int MaxThreshold = 10;
        public const int MinShortRestSeconds = 10;
        public const int DefaultConfirmThreshold = 2;
        public const int DefaultAutoRestThreshold = 4;

        public static int ClampThreshold(int value)
        {
            if (value < 0) return 0;
            if (value > MaxThreshold) return MaxThreshold;
            return value;
        }

        /// <param name="consecutiveSkips">此前已连续跳过的次数（不含本次）。</param>
        /// <param name="confirmThreshold">从第几次连续跳过起需确认，0 关闭。</param>
        /// <param name="autoRestThreshold">从第几次连续跳过起自动短休息，0 关闭。</param>
        public static SkipDecision Decide(int consecutiveSkips, int confirmThreshold, int autoRestThreshold)
        {
            int attempt = Math.Max(0, consecutiveSkips) + 1;
            int safeAuto = ClampThreshold(autoRestThreshold);
            int safeConfirm = ClampThreshold(confirmThreshold);
            if (safeAuto > 0 && attempt >= safeAuto)
            {
                return SkipDecision.AutoShortRest;
            }
            if (safeConfirm > 0 && attempt >= safeConfirm)
            {
                return SkipDecision.Confirm;
            }
            return SkipDecision.Allow;
        }

        /// <summary>短休息时长：正常休息的一半，不低于 10 秒，且不超过正常休息时长。</summary>
        public static int ShortRestSeconds(int normalRestSeconds)
        {
            if (normalRestSeconds <= 0) return MinShortRestSeconds;
            int half = normalRestSeconds / 2;
            return Math.Min(normalRestSeconds, Math.Max(MinShortRestSeconds, half));
        }
    }
}
