<div align="center">
  <img src="docs/download/icon.png" width="112" alt="LumenPerch 光栖图标">
  <h1>LumenPerch · 光栖</h1>
  <p>Windows 11 顶部灵动岛与桌面增强工具，基于 <a href="https://github.com/Rover1218/PixelPerch">PixelPerch</a> 1.4.0 二次开发。</p>
  <p>
    <a href="https://huuohuo.github.io/lumenperch/"><img alt="下载页" src="https://img.shields.io/badge/下载页-GitHub%20Pages-7da2ff?style=flat-square"></a>
    <a href="https://github.com/huuohuo/lumenperch/releases/latest"><img alt="最新版本" src="https://img.shields.io/github/v/release/huuohuo/lumenperch?style=flat-square&label=最新版本"></a>
    <a href="https://github.com/Rover1218/PixelPerch"><img alt="上游项目" src="https://img.shields.io/badge/上游-PixelPerch%201.4.0-e99043?style=flat-square"></a>
    <img alt="Windows" src="https://img.shields.io/badge/Windows-11%20x64-0078d4?style=flat-square">
    <img alt="Rust" src="https://img.shields.io/badge/Rust-2024%20edition-dea584?style=flat-square">
  </p>
</div>

## 简介

**LumenPerch（光栖）** 是一个常驻屏幕顶部的灵动岛与玻璃 Dock：收起时显示日期、星期与时间，播放媒体时显示封面、歌曲与歌词；展开后可放音乐、搜索、剪贴板、日历、待办、文件架、天气、计时器和快捷控制，开启 Dock 后可替代任务栏。

本仓库基于上游 [PixelPerch](https://github.com/Rover1218/PixelPerch) `v1.4.0`，保留本仓库原有自定义能力并持续增强。

## 下载

| 形态 | 文件 | 说明 |
| --- | --- | --- |
| 安装版 | [LumenPerch-Setup.exe](https://github.com/huuohuo/lumenperch/releases/latest/download/LumenPerch-Setup.exe) | 双击安装，自动注册通知身份与开机启动 |
| 便携版 | [LumenPerch-portable-x64.zip](https://github.com/huuohuo/lumenperch/releases/latest/download/LumenPerch-portable-x64.zip) | 解压即用，配置与记录保存在程序目录 |
| 下载页 | <https://huuohuo.github.io/lumenperch/> | 自动读取最新 Release 与校验文件 |
| 全部版本 | <https://github.com/huuohuo/lumenperch/releases> | 含历史构建与 SHA-256 校验 |

- 安装包暂未做代码签名：Windows 若提示「已保护你的电脑」，点「更多信息 → 仍要运行」；也可以从源码自行构建。
- 覆盖升级前先退出旧版；本仓库已关闭上游自动安装，改为应用内「设置 → 更新」手动检查新构建并提示下载，避免覆盖自定义配置。

## 本仓库增强

| 方向 | 内容 |
| --- | --- |
| 灵动岛 | 收起态三段日期（月日 / 周几 / 时间）间距均分；拖动位置保存；展开页复原图标与设置页还原初始位置 |
| 歌词 | 多源并行（LRCLIB、网易云、酷狗、QQ 音乐）；展开页当前行逐字进度高亮；收起胶囊可选显示当前歌词 |
| 更新 | 查询本仓库最新 `build-N` 与当前构建号比较，发现新版本弹窗提示并打开下载页，不自动覆盖 |
| 小组件 | 天气中文区县 / 地名搜索兜底；磁盘卡片；计时器支持预设分钟与自定义分钟输入 |
| 任务栏 | 玻璃 Dock、窗口预览、托盘图标；中键点击应用图标关闭该应用全部窗口 |
| 流畅度 | 1ms 定时器、DirectWrite 文本缓存、设置页滚轮缓动、歌词按需重绘、平滑滚动与细滚动条 |
| 上游 1.4.0 | 合并 Windows 10 / ARM64 支持、内存回收、新播放器兼容与一批交互修复 |

## 快捷键

| 快捷键 | 作用 |
| --- | --- |
| `Alt+Space` | 搜索；Enter 打开，Ctrl+Enter 打开所在文件夹，Esc 关闭 |
| `Ctrl+Print Screen` | 截图；拖选区域或点击窗口，Enter 截全屏，Esc 取消 |
| 资源管理器中按 `Space` | 预览选中的文件 |
| `Win+1` ~ `Win+9` | 开启 Dock 时打开 Dock 上对应位置的应用 |

其余按键与鼠标操作见应用内「设置 → 快捷键」。

## 构建

需要 Windows 11、Rust stable（2024 edition）与 Visual Studio C++ 构建工具：

```powershell
cargo build --release --locked
cargo test  --release --locked
```

推送 `main` 后由 GitHub Actions 自动测试、打包安装版与便携 zip，并发布 `build-<run>` Release；下载页由 `docs/` 目录经 GitHub Pages 发布。

## 致谢

- 上游项目：[Rover1218/PixelPerch](https://github.com/Rover1218/PixelPerch)（MIT）
- 本仓库改进与反馈：[huuohuo/lumenperch](https://github.com/huuohuo/lumenperch/issues)diff --git a/docs/index.html b/docs/index.html
