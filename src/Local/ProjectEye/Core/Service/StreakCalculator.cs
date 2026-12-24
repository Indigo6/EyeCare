using System;
using System.Collections.Generic;
using System.Linq;

namespace ProjectEye.Core.Service
{
    /// <summary>
    /// 护眼习惯连续达标天数（Streak）计算器（纯逻辑，无 UI/数据库依赖）。
    /// 规则：某天至少完成 1 次休息即视为达标；若今天尚未达标，仍保留截至昨天的连续天数，避免早晨一打开就归零。
    /// </summary>
    public static class StreakCalculator
    {
        public static int CalculateCurrentStreak(IEnumerable<DateTime> completedDates, DateTime today)
        {
            if (completedDates == null) return 0;
            var daySet = new HashSet<DateTime>(completedDates.Select(d => d.Date));
            var cursor = today.Date;
            if (!daySet.Contains(cursor))
            {
                cursor = cursor.AddDays(-1);
                if (!daySet.Contains(cursor))
                {
                    return 0;
                }
            }
            int streak = 0;
            while (daySet.Contains(cursor))
            {
                streak++;
                cursor = cursor.AddDays(-1);
            }
            return streak;
        }
    }
}
