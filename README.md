<div align="center">
  <img src="docs/download/icon.png" width="112" alt="LumenPerch 光栖图标">
  <h1>LumenPerch · 光栖</h1>
  <p>常驻 Windows 顶部的灵动岛与玻璃 Dock，基于 <a href="https://github.com/Rover1218/PixelPerch">PixelPerch</a> 1.4.0 取长补短二次开发。</p>
  <p>
    <a href="https://huuohuo.github.io/lumenperch/"><img alt="下载页" src="https://img.shields.io/badge/下载页-GitHub%20Pages-7da2ff?style=flat-square"></a>
    <a href="https://github.com/huuohuo/lumenperch/releases/latest"><img alt="最新版本" src="https://img.shields.io/github/v/release/huuohuo/lumenperch?style=flat-square&label=最新版本"></a>
    <img alt="许可" src="https://img.shields.io/badge/License-MIT-blue?style=flat-square">
    <img alt="平台" src="https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-0078d4?style=flat-square">
    <img alt="Rust" src="https://img.shields.io/badge/Rust-2024%20edition-dea584?style=flat-square">
    <a href="https://github.com/Rover1218/PixelPerch"><img alt="上游项目" src="https://img.shields.io/badge/上游-PixelPerch%201.4.0-e99043?style=flat-square"></a>
  </p>
</div>

<p align="center">
  <img src="docs/pictures/film.webp" alt="LumenPerch 界面演示" width="720">
</p>
<p align="center"><sub>界面演示（素材来自上游 PixelPerch）</sub></p>

## 简介

**LumenPerch（光栖）** 是一个常驻屏幕顶部的灵动岛与玻璃 Dock：收起时显示日期、星期与时间，播放媒体时显示封面、歌曲和歌词；展开后可放音乐、搜索、剪贴板、日历、待办、文件架、天气、计时器和快捷控制，开启 Dock 后可替代任务栏。

本仓库基于 [PixelPerch](https://github.com/Rover1218/PixelPerch) `v1.4.0` 二次开发：合入上游 1.4.0 的全部改进，同时保留并增强本仓库的歌词、灵动岛、中文日期、天气兜底与流畅度优化。

## 下载

| 形态 | 文件 | 说明 |
| --- | --- | --- |
| 安装版 | [LumenPerch-Setup.exe](https://github.com/huuohuo/lumenperch/releases/latest/download/LumenPerch-Setup.exe) | 双击安装，自动注册通知身份与开机启动 |
| 便携版 | [LumenPerch-portable-x64.zip](https://github.com/huuohuo/lumenperch/releases/latest/download/LumenPerch-portable-x64.zip) | 解压即用，配置与记录保存在程序目录 `data\` |
| 下载页 | <https://huuohuo.github.io/lumenperch/> | 优先读取 `version.json` 静态清单，失败时回退 GitHub API |
| 全部版本 | <https://github.com/huuohuo/lumenperch/releases> | 含历史构建与 `SHA256SUMS.txt` |

- 安装包未做代码签名：Windows 若提示「已保护你的电脑」，点「更多信息 → 仍要运行」；也可以从源码自行构建。
- 覆盖升级前先退出旧版；本仓库已关闭上游自动安装，改为应用内「设置 → 更新」手动检查 `build-N` 新构建并提示下载，不覆盖当前配置。
- 安装后程序文件名为 `pixelperch.exe`（用于匹配内嵌通知包身份）；界面、开始菜单与卸载项显示 **LumenPerch 光栖**。

## 亮点

| 方向 | 内容 |
| --- | --- |
| 灵动岛 | 收起态「日期 / 周几 / 时间」三段均分；日期可在设置中关闭，或选星期、月日、Windows 短日期、完整日期 4 种格式；拖动位置自动保存；展开页复原图标与设置页「还原初始位置」 |
| 媒体与歌词 | 跟随系统媒体控制；LRCLIB、网易云、酷狗、QQ 音乐四源并行；展开页逐字进度高亮；收起胶囊可选显示歌词与时钟 |
| 桌面工具 | 搜索、剪贴板、日历 / 待办、文件架、截图与格式转换、任务管理器、屏幕使用时间、壁纸、天气、磁盘、快捷控制 |
| 小组件 | 天气中文区县 / 地名搜索兜底；磁盘卡片；计时器支持预设分钟与自定义分钟输入 |
| 玻璃 Dock | 窗口预览、托盘图标、中键关闭该应用全部窗口；多屏全屏时自动鼠标穿透（上游 1.4.0） |
| 更新提醒 | 每 6 小时读取随 Release 同步的 `version.json` 静态清单（失败回退 GitHub API），与当前 `build-N` 比较，发现新版本弹窗提示并打开下载页，不自动覆盖 |
| 流畅度 | 1ms 定时器精度、DirectWrite 文本缓存、设置页滚轮缓动、歌词按需重绘、列表平滑滚动与细滚动条 |
| 上游 1.4.0 | 合入 Windows 10 / ARM64 适配、内存回收、新播放器兼容与一批交互修复（本仓库 Release 目前提供 Windows x64 构建） |

## 内存与功耗

实测环境：Windows 11 x64、Intel Core i7-13700HX（16 核 24 线程）、连续运行约 3.7 小时，采用 20 秒静置采样。实际数值会随主题、打开的面板与媒体播放状态浮动。`docs/footprint.md` 保留 2026-12-06 的旧采样（1.4.0 之前），仅作历史对照，不并入当前口径。

| 指标 | 实测数据 | 说明 |
| --- | --- | --- |
| 常驻内存 | 私有内存约 **77 MB**，工作集约 **109 MB** | 连续运行约 3.7 小时后保持稳定，20 秒静置内无增长 |
| 空闲 CPU | 约 **0.08% 单核**（24 线程整机约 **0.003%**） | 静置 20 秒采样；连续运行 3.7 小时平均约 0.17% 单核 |
| 功耗表现 | 空闲额外功耗可忽略，无持续独立显卡负载 | 按空闲 CPU 占用估算，应用本体对整机续航影响很小；播放音乐、展开面板或滑动列表时 CPU 会短时上升，整机功耗仍主要取决于屏幕与后台程序（未使用外接功率计实测） |

## 快速开始

1. 下载安装版或解压便携版；首次运行遇到 SmartScreen 提示时选择「更多信息 → 仍要运行」。
2. 鼠标移到顶部胶囊即可展开；右键托盘图标进入「设置」，各面板可单独开关。
3. 拖动灵动岛后位置自动保存；位置拖乱时点展开页复原图标，或到「设置 → 常规 → 还原初始位置」。
4. 需要通知中心消息时，在「设置 → 通知」按提示允许 Windows 通知权限。

## 快捷键

| 快捷键 | 作用 |
| --- | --- |
| `Alt+Space` | 搜索；Enter 打开，Ctrl+Enter 打开所在文件夹，Esc 关闭 |
| `Ctrl+Print Screen` | 截图；拖选区域或点击窗口，Enter 截全屏，Esc 取消 |
| 资源管理器中按 `Space` | 预览选中的文件 |
| `Win+1` ~ `Win+9` | 开启 Dock 时打开 Dock 上对应位置的应用 |

其余按键与鼠标操作见应用内「设置 → 快捷键」。

## 数据与升级

- 便携版把配置和历史数据保存在程序同级的 `data\`：`config.toml`、`clipboard\`、`wallpapers\`、`screentime.json` 等。
- 备份或换机时退出程序后复制整个 `data\` 目录；覆盖升级只替换程序文件，保留 `data\` 即可保留设置。
- 本应用无账号体系、无遥测；歌词、天气、日历订阅与壁纸等在线内容需要联网。

## 构建与发布

需要 Windows 10 / 11、Rust stable（2024 edition）与 Visual Studio C++ 构建工具：

```powershell
cargo build --release --locked
cargo test  --release --locked
```

- 工具链版本固定在 `rust-toolchain.toml`（1.101.0），CI 带 Clippy 与测试门禁；`.github/workflows/ci.yml` 在 PR 与手动触发时运行检查。
- 推送 `main` 后 `.github/workflows/build.yml` 只跑 Clippy、测试、打包并上传构建产物（artifact），**不会自动发 Release**。
- 需要发布时，在 `main` 上手动触发 `Build LumenPerch`，将 `publish` 设为 `true`：生成 `build-<run>` Release（`LumenPerch-Setup.exe`、`LumenPerch-portable-x64.zip`、`SHA256SUMS.txt`、`version.json`），并把同一份 `version.json` 同步到 `docs/version.json` 供下载页读取。`scripts/release.ps1 -Publish` 已禁用，避免 `v*` Release 覆盖 `build-N`。
- 发布前请按 `docs/TESTING.md` 过一遍人工验证项；PixelPerch 兼容身份见 `docs/compat.md`。

## 致谢与许可

- 上游项目：[Rover1218/PixelPerch](https://github.com/Rover1218/PixelPerch)（MIT），感谢原作者与贡献者。
- 本仓库改进与反馈：[huuohuo/lumenperch](https://github.com/huuohuo/lumenperch/issues)
- 本项目遵循 MIT 许可；安装包来自本仓库源码构建，请只从本仓库 Releases 或下载页获取。
