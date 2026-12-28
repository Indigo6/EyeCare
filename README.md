# EyeCare

一个基于 `30-90` 节奏（默认每 30 分钟休息 90 秒，可自定义）的跨平台护眼休息提醒软件（Windows / macOS），自 **v2.0.0** 起采用 **Tauri 2（Rust 核心 + React/TypeScript 前端）** 统一架构（前身为 ProjectEye）。

每 **30** 分钟提醒你将视线移向至少 **20** 英尺（约 **6** 米）远处放松 **90** 秒，帮助减少连续用眼时间，并记录每日完成与跳过情况。

## 下载安装

前往 [Releases](https://github.com/Indigo6/EyeCare/releases) 下载对应平台产物：

- **Windows x86_64**：`eyecare.exe`（便携版，约 3.5 MB，双击即用）或 NSIS 安装包
- **macOS Apple Silicon**：`.dmg` 磁盘映像

> **macOS 首次打开提示“EyeCare”已损坏，无法打开 / 移到废纸篓？**
> 当前 CI 构建采用 ad-hoc 签名，尚未接入付费 Apple Developer ID 公证；浏览器下载后系统会附加隔离属性（`com.apple.quarantine`），在 macOS 15+（Sequoia）及更新版本上会直接弹出“已损坏”提示（右键“打开”可能不生效）。将 `EyeCare.app` 拖入 `/Applications` 后，在终端执行：
>
> ```bash
> xattr -dr com.apple.quarantine /Applications/EyeCare.app
> ```
>
> 若使用旧版本构建仍提示已损坏，可同时补充一次本地 ad-hoc 重签名：
>
> ```bash
> codesign --force --deep --sign - /Applications/EyeCare.app
> ```
>
> （也可尝试在 **系统设置 → 隐私与安全性** 中点击“仍要打开”。）

## v2.0.0 核心特性

- **统一双端架构**：核心计时、策略、配置、统计与 UI 共用一套代码（`tauri/`），体积小、内存低
- **秒开无闪白提醒**：主屏休息遮罩随应用启动预创建（默认隐藏），触发时直接显示，支持多显示器覆盖
- **渐进式防跳过**：默认第 1 次允许跳过、第 2 次起二次确认、第 4 次自动开始减半短休息（均可在设置调整或关闭）
- **动态休息时长**：每累计工作 30 分钟对应休息 90 秒（不足 1 秒向上取整），且不低于设置中的最低休息时长；跳过、延后保留累计时间，完成休息或“我刚休息过”后清零
- **灵活延后**：支持 1 / 5 / 15 / 30 分钟延后，不计入跳过次数
- **智能免打扰**：全局键鼠空闲离开检测（Windows `GetLastInputInfo` / macOS `CGEventSource`）、双端前台全屏跳过与常见会议软件一键白名单
- **开机自启与柔和提示音**：支持开机自动启动，并在休息开始/结束播放轻柔双音提示（可静音）
- **护眼视觉与统计**：柔和护眼绿浅色 + 低蓝光深色主题（支持跟随系统）、环形倒计时进度条、5 组内置护眼动作轮换、连续达标天数（Streak）、近 7 日记录与 CSV 导出
- **中英文界面**：支持中文与 English 切换

## 本地开发

```bash
cd tauri
npm install
npm run dev
```

前端类型检查与构建：

```bash
cd tauri
npm run build
```

Rust 单元测试（需本地安装 Rust 工具链，或交由 GitHub Actions 执行）：

```bash
cd tauri/src-tauri
cargo test
```

## 目录说明

- `tauri/`：v2.0.0 统一 Tauri 2 应用（当前主力版本）
  - `tauri/src/`：React + TypeScript + Vite 前端
  - `tauri/src-tauri/src/`：Rust 核心（`state.rs`、`policy.rs`、`config.rs`、`stats.rs`、`platform.rs`、`lib.rs`）
- `docs/reminder-improvement-research.md`：护眼提醒行为设计调研文档
- 旧版 v1.x（WPF / Swift）代码已归档至 [`v1-legacy`](https://github.com/Indigo6/EyeCare/tree/v1-legacy) 标签

## 开源许可

MIT License
