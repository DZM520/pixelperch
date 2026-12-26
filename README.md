<div align="center">
  <img src="docs/download/icon.png" width="112" alt="PixelPerch 图标">
  <h1>PixelPerch · Windows 11 灵动岛</h1>
  <p>顶部灵动岛 + 玻璃 Dock，单文件 Rust 应用；本仓库是 1.3.0 自定义增强版。</p>
  <p>
    <a href="https://github.com/huuohuo/pixelperch/releases/latest"><img alt="下载安装" src="https://img.shields.io/badge/下载安装-GitHub%20Release-e8384f?style=flat-square"></a>
    <a href="https://github.com/Rover1218/PixelPerch"><img alt="上游项目" src="https://img.shields.io/badge/上游-Rover1218%2FPixelPerch-e99043?style=flat-square"></a>
    <a href="https://github.com/huuohuo/pixelperch/releases/latest"><img alt="最新版本" src="https://img.shields.io/github/v/release/huuohuo/pixelperch?style=flat-square&label=最新版本"></a>
    <img alt="Windows" src="https://img.shields.io/badge/Windows-11%20x64-0078d4?style=flat-square">
    <img alt="Rust" src="https://img.shields.io/badge/Rust-2024%20edition-dea584?style=flat-square">
  </p>
</div>

---

## 这是什么

**PixelPerch** 是跑在 Windows 11 顶部的灵动岛与玻璃 Dock：收起时显示日期与时间，展开后可放音乐、搜索、剪贴板、日历、待办、文件架、天气和快捷控制；开启 Dock 后可替代任务栏。单文件 Rust 程序，配置与记录保存在同目录 `data\`。

本仓库是上游 [Rover1218/PixelPerch](https://github.com/Rover1218/PixelPerch) `v1.3.0` 的非官方增强版：加入多源歌词（含 QQ 音乐）、灵动岛拖动与复原、中文三段日期、中文地名天气兜底、流畅度优化和自定义图标；已关闭官方自动更新，避免覆盖自定义配置。

## 界面预览

![PixelPerch 界面演示](docs/pictures/film.webp)

*官方 1.3.0 功能演示；本仓库改动见下方「其他能力」与「版本记录」。*

## 下载安装

| 端 | 安装包 | 适用 | 说明 |
| --- | --- | --- | --- |
| Windows | [pixelperch.exe](https://github.com/huuohuo/pixelperch/releases/latest/download/pixelperch.exe) | Windows 11 x64 | 免安装单文件，放到固定目录双击运行；配置存同目录 `data\`，覆盖 exe 即可升级 |

- **全部版本**：<https://github.com/huuohuo/pixelperch/releases>
- **源码**：完整 Rust 源码在本仓库（`src\`、`res\`、`Cargo.toml`），构建发布见 `.github\workflows\build.yml`。
- 安装包未签名：Windows 若提示「已保护你的电脑」，点「更多信息」→「仍要运行」；不放心可从源码构建。
- 覆盖升级前先退出旧版，替换 `pixelperch.exe` 即可，`data\` 与配置不变；本版已关闭官方自动更新。

## 快速开始

1. 下载 `pixelperch.exe` 放到固定目录（如 `E:\AppStoreDownload\PixelPerch\`）并运行；移动程序时把同目录 `data\` 一起带走。
2. 鼠标移到顶部胶囊展开；右键托盘图标进入「设置」，各面板可单独开关。
3. 拖动灵动岛后 `offset_x` / `offset_y` 自动保存；位置拖乱时点展开页「复原图标」，或到「设置 → 常规 → 还原初始位置」。
4. 需要通知栏消息时，在「设置 → 通知」允许 Windows 通知权限。

## 功能与页面

| 面板 | 入口 | 能看什么 / 能做什么 |
| --- | --- | --- |
| 灵动岛 | 屏幕顶部居中（可拖动） | 收起态显示「日期 周几 时间」；悬停或点击展开音乐、搜索、日历、待办、文件架、小组件、剪贴板等面板 |
| 音乐 | 展开页 → 音乐 | 跟随系统正在播放的媒体，进度与音量控制、同步歌词；收起胶囊第二行显示当前歌词行 |
| 天气 | 展开页 → 小组件 | Open-Meteo 天气与多日预报；支持中文区县 / 地名搜索与常用城市 |
| 日历 & 待办 | 展开页 → 日历 / 待办 | 月视图与自然语言提醒（如 `call mum 6pm`、`tea in 5 min`）；可订阅 Google / Outlook / Todoist 日历链接 |
| 文件架 | 展开页 → 文件架 | 把文件拖到岛上暂存，切换目录后再拖出；可选择复制或移动 |
| 搜索 | `Alt+Space` 或展开页 → 搜索 | 按名称查找应用、Windows 设置和文件；空搜索显示最近 10 项 |
| 剪贴板 | 展开页 → 剪贴板 | 剪贴板历史：粘贴、固定、搜索或拖出 |
| 工具 | 展开页 → 工具 | 截图、图片 / 音频 / 视频 / PDF / Office 文档格式转换（本机完成） |
| 任务管理器 & 屏幕使用时间 | 展开页 → 任务管理器 / 屏幕使用时间 | 查看进程资源占用并结束应用；统计今日及近 7 天各应用使用时长 |
| 通知 & 快速控制 | 展开页 → 通知 / 快速控制 | Windows 通知中心消息；音量、亮度、Wi-Fi、蓝牙、夜间模式等 |
| 壁纸 & 小组件 | 展开页 → 壁纸 / 小组件 | 分类壁纸与每日一图；天气、磁盘、计时器等 |
| 玻璃 Dock | 设置 → 任务栏（默认关闭） | 替代任务栏：固定应用、运行应用与窗口预览、托盘、通知角标、上下左右停靠、自动隐藏 |
| 设置 | 托盘右键 → 设置 | 常规、外观、面板开关、通知、音乐、日历、任务栏、数据与关于等 |

其他能力：

- **多源歌词**：LRCLIB、网易云音乐、酷狗音乐并行查询，并接入 QQ 音乐歌词源；精确匹配、仅歌名 + 时长差、去括号后缀兜底。
- **拖动与复原**：收起态 / 展开态均可拖动，位置写回 `config.toml`；展开页复原图标、设置页「还原初始位置」。
- **中文日期与天气**：收起态按「12月21日　周一　时间」三段排布，四段间距均分；中文区县 / 地名搜索失败时逐级回退。
- **流畅度**：1ms 定时器精度、切换 tab 不重置定时器、DirectWrite 文本布局缓存、设置页滚轮缓动、歌词按需重绘、进程描述缓存、列表平滑滚动与悬停高亮。
- **官方 1.3.0 合并**：透明度滑条、Windows 主题色、收起态完全隐藏、平滑滚动 + 细滚动条 + 可拖动 thumb、磁盘卡片、Dock 跳转列表、更多文件预览、多屏托盘图标、固定浏览器配置文件，以及官方 1.3.0 的 Dock / 灵动岛 / 设置修复。

## 快捷键

| 快捷键 | 作用 |
| --- | --- |
| `Alt+Space` | 搜索；Enter 打开，Ctrl+Enter 打开所在文件夹，Esc 关闭 |
| `Ctrl+Print Screen` | 截图；拖选区域或点击窗口，Enter 截全屏，Esc 取消 |
| 资源管理器中按 `Space` | 预览选中的文件 |
| `Win+1` ~ `Win+9` | 开启 Dock 时打开 Dock 上对应位置的应用 |

搜索和截图快捷键可在设置里修改或关闭；把 `Alt+Space` 改成其他键后，Windows 原本的窗口菜单快捷键会自动恢复。

## 数据、备份与网络

- 配置：`data\config.toml`（含 `offset_x` / `offset_y` 等外观与位置设置）。
- 其他数据：`data\clipboard\`（剪贴板历史）、`data\wallpapers\`（壁纸缓存）、`data\screentime.json`（屏幕使用时间）、`data\ddc-skip.txt`（显示器 DDC 跳过记录）。
- 备份：退出程序后复制整个 `data\` 目录；换机或覆盖升级时放回 exe 同级目录。
- 网络：歌词（LRCLIB / 网易云音乐 / 酷狗音乐 / QQ 音乐）、天气（Open-Meteo 地理编码与预报）、日历订阅（Google / Outlook / Todoist 的 iCal 链接）、壁纸（必应 / Wallhaven 等）按功能访问；无账号体系，不收集使用数据。完整说明见 [PRIVACY.md](PRIVACY.md)。
- 自动更新已关闭；需要升级时从 Releases 下载新版 `pixelperch.exe` 覆盖，或点设置页的「检查更新」打开 Releases 页面。

## 常见问题

- **Windows 提示「已保护你的电脑」**：安装包未签名属正常现象，点「更多信息」→「仍要运行」；开启 Smart App Control 的系统可能直接拦截。
- **音乐面板没有歌词**：先确认 Windows 的媒体控制里能看到这首歌（播放器需支持系统媒体控制）；LRCLIB、网易云、酷狗、QQ 音乐都没匹配到时会显示空状态，可检查歌名 / 歌手和网络后重试。
- **天气找不到地点**：自定义版已加入中文区县 / 地名逐级兜底；仍失败时换用城市名或「市 + 区」再搜一次，并确认网络可用。
- **怎么升级**：自动更新已关闭；先退出旧版，从 Releases 下载最新 `pixelperch.exe` 覆盖，`data\` 目录和配置不动。
- **换电脑 / 备份配置**：退出程序后复制整个 `data\` 目录；新机放回 exe 同级目录即可。
- **支持 Windows 10 / ARM64 吗**：本仓库基于官方 1.3.0，仅构建 Windows 11 x64；需要 Win10 / ARM64 请使用上游 1.4.0（不含本仓库自定义改动）。

## 本地构建与发布

```powershell
# 1) 安装 stable Rust 工具链（Windows MSVC）

# 2) 构建
cargo build --release --locked

# 3) 运行测试
cargo test --release --locked

# 4) 产物
target\release\pixelperch.exe
```

- 构建后需要把 `pixelperch.exe` 内嵌清单里的 `packageName="PixelPerch.SetupApp"` 等长替换为 `packageName="PixelPerch.Personal"`（用于通知权限包身份）；`.github\workflows\build.yml` 会自动完成这一步。
- `res/pixelperch.ico` 是构建时嵌入的唯一图标源；`res/app.rc` 通过资源 ID 1 引用，`build.rs` 负责打包资源。
- 推送到 `main` 会触发 GitHub Actions：构建 → 替换包身份 → 运行测试（测试失败不出包）→ 发布 `build-N` Release；测试日志随 Release 一并上传为 `test.log`。仅改文档不会触发构建。

## 目录结构

```text
pixelperch\
├─ src\                  Rust 源码（灵动岛、Dock、设置、面板、歌词、天气等）
├─ res\                  图标、manifest、资源脚本与内置 SVG
├─ docs\                 截图、演示素材与下载图标
├─ package\              MSIX 包清单与图标资源
├─ scripts\              辅助脚本
├─ Cargo.toml / Cargo.lock
└─ .github\workflows\    构建、测试与 Release 发布
```

## 版本记录

| 版本 | 主要变化 |
| --- | --- |
| build-21+ | 源码迁入本仓库，Actions 从 `main` 直接构建（当前 build-29） |
| build-20 | 内置自定义图标（`res/pixelperch.ico`） |
| build-15~19 | 关闭官方更新器、中文日期三段布局、合并官方 1.3.0 与卡顿修复 |
| build-8~13 | 灵动岛拖动与复原、收起态拖动隔离、QQ 音乐歌词、天气兜底、全应用卡顿修复 |

## 安全与声明

- 本项目为非官方自定义增强版，基于 [Rover1218/PixelPerch](https://github.com/Rover1218/PixelPerch) `v1.3.0`，遵循 MIT 许可；上游版权归原作者所有。
- 应用无账号体系、无遥测；所有设置与历史数据保存在本机 `data\` 目录。
- 歌词、天气、日历、壁纸等在线内容由第三方接口提供，需要联网；接口不可用时对应功能会回退或显示空状态。
- 安装包未签名，Windows SmartScreen 提示属正常现象；请只从本仓库 Releases 下载，不要混用官方安装包覆盖。本项目仅供学习与个人使用。
