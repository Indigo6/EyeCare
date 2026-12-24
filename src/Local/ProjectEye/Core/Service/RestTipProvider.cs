using System;
using System.Collections.Generic;
using System.Linq;

namespace ProjectEye.Core.Service
{
    /// <summary>
    /// 护眼动作轮换与常见会议软件白名单预设（纯逻辑，无 UI 依赖）。
    /// </summary>
    public static class RestTipProvider
    {
        public static readonly string[] DefaultTips = new[]
        {
            "身体健康比工作重要哦～起身活动活动，眺望远处休息休息眼睛吧！",
            "把视线移向至少 6 米外的固定目标，慢慢完整地眨眼 10 次，滋润泪膜。",
            "离开屏幕 20 秒：先闭眼深呼吸 3 次，再向窗外远方放松睫状肌。",
            "让眼球顺时针、逆时针各缓慢画圈 3 次，随后起身伸展肩颈。",
            "站起来喝口水，看看远处的绿植或建筑轮廓，缓解连续盯屏疲劳。"
        };

        /// <summary>Windows 常见会议与共享屏幕进程预设。</summary>
        public static readonly string[] MeetingProcessPresets = new[]
        {
            "Zoom",
            "wemeetapp",
            "ms-teams",
            "Teams",
            "Feishu",
            "Lark",
            "DingTalk"
        };

        /// <summary>
        /// 用户未自定义文案时按次轮换内置护眼动作；若已自定义则原样保留。
        /// </summary>
        public static string ResolveTip(string configuredAction, string defaultAction, int rotationIndex)
        {
            if (!string.IsNullOrWhiteSpace(configuredAction)
                && !string.Equals(configuredAction.Trim(), defaultAction, StringComparison.Ordinal))
            {
                return configuredAction;
            }
            int idx = ((rotationIndex % DefaultTips.Length) + DefaultTips.Length) % DefaultTips.Length;
            return DefaultTips[idx];
        }

        /// <summary>
        /// 将预设进程按大小写不敏感去重合并到目标集合，返回本次新增数量。
        /// </summary>
        public static int MergeUnique(ICollection<string> target, IEnumerable<string> presets)
        {
            if (target == null || presets == null) return 0;
            var existing = new HashSet<string>(target.Where(s => !string.IsNullOrWhiteSpace(s)), StringComparer.OrdinalIgnoreCase);
            int added = 0;
            foreach (var item in presets)
            {
                if (string.IsNullOrWhiteSpace(item)) continue;
                string trimmed = item.Trim();
                if (existing.Add(trimmed))
                {
                    target.Add(trimmed);
                    added++;
                }
            }
            return added;
        }
    }
}
