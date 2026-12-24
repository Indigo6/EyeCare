using System;

namespace ProjectEye.Core.Service
{
    /// <summary>
    /// 键鼠活跃与离开判定（纯逻辑，无 UI/Win32 依赖，便于单元测试）。
    /// </summary>
    public static class IdleDetector
    {
        /// <summary>
        /// 根据 32 位系统 TickCount 计算空闲时长，安全处理 49.7 天无符号回绕。
        /// </summary>
        public static TimeSpan ComputeIdleTime(uint currentTickCount, uint lastInputTick)
        {
            uint elapsedMs = unchecked(currentTickCount - lastInputTick);
            return TimeSpan.FromMilliseconds(elapsedMs);
        }

        /// <summary>
        /// 判断用户是否离开电脑：优先依据系统全局键鼠空闲时长，同时排除正在播放音频的场景。
        /// 当无法获取全局输入时间时，回退到光标坐标变化判断。
        /// </summary>
        public static bool IsUserAway(
            TimeSpan? idleTime,
            TimeSpan threshold,
            bool isCursorPosChanged,
            bool isPlayingSound)
        {
            if (isPlayingSound)
            {
                return false;
            }
            if (idleTime.HasValue)
            {
                return idleTime.Value >= threshold;
            }
            return !isCursorPosChanged;
        }

        /// <summary>
        /// 判断用户是否回到电脑前（键盘或鼠标任意输入即可判定回来）。
        /// </summary>
        public static bool IsUserBack(
            TimeSpan? idleTime,
            TimeSpan activeWindow,
            bool isCursorPosChanged)
        {
            if (idleTime.HasValue)
            {
                return idleTime.Value < activeWindow;
            }
            return isCursorPosChanged;
        }
    }
}
