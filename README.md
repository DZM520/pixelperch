<div align="center">
  <img src="docs/download/icon.png" width="112" alt="PixelPerch 图标">
  <h1>PixelPerch · Windows 11 灵动岛</h1>
  <p>顶部灵动岛 + 玻璃 Dock，单文件 Rust 应用；本仓库是 1.3.0 自定义增强版。</p>
  <p>
    <a href="https://github.com/DZM520/pixelperch/releases/latest"><img alt="下载安装" src="https://img.shields.io/badge/下载安装-GitHub%20Release-e8384f?style=flat-square"></a>
    <a href="https://github.com/Rover1218/PixelPerch"><img alt="上游项目" src="https://img.shields.io/badge/上游-Rover1218%2FPixelPerch-e99043?style=flat-square"></a>
    <a href="https://github.com/DZM520/pixelperch/releases/latest"><img alt="最新版本" src="https://img.shields.io/github/v/release/DZM520/pixelperch?style=flat-square&label=最新版本"></a>
    <img alt="Windows" src="https://img.shields.io/badge/Windows-11%20x64-0078d4?style=flat-square">
    <img alt="Rust" src="https://img.shields.io/badge/Rust-2024%20edition-dea584?style=flat-square">
  </p>
</div>

---

## 这是什么

**PixelPerch** 是跑在 Windows 11 顶部的灵动岛与玻璃 Dock：收起时是一枚显示日期和时间的小胶囊，鼠标移上去即可展开音乐、搜索、剪贴板、日历、待办、文件架、天气、快捷设置等面板；开启 Dock 后还可以替代系统任务栏。整个应用是一个约 3 MB 的单文件 Rust 程序，配置和记录全部保存在本机 `data\` 目录。

本仓库是上游 [Rover1218/PixelPerch](https://github.com/Rover1218/PixelPerch) `v1.3.0` 的**非官方自定义增强版**：保留官方 1.3.0 全部功能与修复，并加入多源歌词（含 QQ 音乐）、可拖动灵动岛与复原入口、中文三段日期布局、中文地名天气兜底、全应用流畅度修复和自定义应用图标。自动更新已关闭，避免官方更新器覆盖后不识别自定义偏移配置。

## 界面预览

![PixelPerch 界面演示](docs/pictures/film.webp)

*上图为官方 1.3.0 功能演示；本仓库的自定义改动见下方「自定义增强」与「版本记录」。*

## 下载安装

| 端 | 安装包 | 适用 | 说明 |
| --- | --- | --- | --- |
| Windows | [pixelperch.exe](https://github.com/DZM520/pixelperch/releases/latest/download/pixelperch.exe) | Windows 11 x64 | 免安装单文件，放到固定目录双击运行；配置存同目录 `data\`，覆盖 exe 即可升级 |

- **下载页 / 全部版本**：<https://github.com/DZM520/pixelperch/releases>
- **当前版本**：以 <https://github.com/DZM520/pixelperch/releases/latest> 为准；从 `build-20` 起已内置自定义图标。
- **源码**：完整 Rust 源码已在本仓库（`src\`、`res\`、`Cargo.toml`），构建与发布脚本见 `.github\workflows\build.yml`。
- 安装包未签名：Windows 若提示「已保护你的电脑」，点「更多信息」→「仍要运行」。开启 Smart App Control 的系统可能直接拦截未签名程序，可在系统设置中关闭后再安装，或自行从源码构建。
- 本自定义版已关闭官方自动更新：避免官方更新器覆盖 `pixelperch.exe` 后不识别 `offset_x` / `offset_y`，导致位置与配置看起来丢失。
- 包内为纯净副本，不含历史配置与个人数据。

## 快速开始

1. 下载 `pixelperch.exe`，放到一个固定目录（例如 `E:\AppStoreDownload\PixelPerch\`），双击运行。以后移动程序时，把同目录的 `data\` 一起带走。
2. 鼠标移到屏幕顶部胶囊即展开；右键托盘里的 PixelPerch 图标打开「设置」。所有面板都可以在设置里单独开关。
3. 首次启动会在程序目录生成 `data\config.toml`；拖动灵动岛后，`offset_x` / `offset_y` 会自动保存，重启后仍在原位置。
4. 如果位置拖乱了：点展开页的「复原图标」，或到「设置 → 常规 → 还原初始位置」。
5. 需要通知栏消息时，在「设置 → 通知」允许 Windows 通知权限；不允许也不影响其他功能。

> 覆盖升级前先退出旧版，替换 `pixelperch.exe` 即可，`data\` 目录和配置保持不变。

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
- **中文日期布局**：收起态按「12月21日　周一　时间」三段排布，四段间距均分。
- **天气兜底**：中文区县 / 地名搜索失败时逐级回退，避免「找不到该地点」。
- **流畅度**：1ms 定时器精度、切换 tab 不重置定时器、DirectWrite 文本布局缓存、设置页滚轮缓动、歌词按需重绘、进程描述缓存、列表平滑滚动与悬停高亮。
- **官方 1.3.0 合并**：透明度滑条、Windows 主题色、收起态完全隐藏、平滑滚动 + 细滚动条 + 可拖动 thumb、磁盘卡片、Dock 跳转列表、更多文件预览、多屏托盘图标、固定浏览器配置文件，以及官方 1.3.0 的 Dock / 灵动岛 / 设置修复。

## 自定义增强

| 项 | 官方 1.3.0 | 本仓库增强版 |
| --- | --- | --- |
| 歌词 | 在线歌词源 | 增加 QQ 音乐歌词源；精确匹配、歌名 + 时长与去括号后缀兜底 |
| 位置 | 固定在顶部居中 | 可拖动并保存 `offset_x` / `offset_y`；展开页复原图标 + 设置页「还原初始位置」 |
| 中文收起态 | 日期时间顺序固定 | `12月21日　周一　时间` 三段布局，间距均分 |
| 天气 | 地名查询 | 中文区县 / 地名查询兜底 |
| 流畅度 | 标准渲染 | 定时器、DirectWrite 缓存、滚轮缓动、按需重绘、平滑滚动与悬停高亮 |
| 自动更新 | 官方更新器 | 关闭更新器，避免覆盖自定义版 exe 与偏移配置 |
| 应用图标 | 官方图标 | 内置自定义图标（`res/pixelperch.ico`） |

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
- 备份：退出程序后整体复制 `data\` 目录即可；换机或覆盖升级时放回 exe 同级目录。
- 网络：歌词（LRCLIB / 网易云音乐 / 酷狗音乐 / QQ 音乐）、天气（Open-Meteo 地理编码与预报）、日历订阅（Google / Outlook / Todoist 的 iCal 链接）、壁纸（必应 / Wallhaven 等）按功能访问；无账号体系，不收集使用数据。
- 自动更新已关闭；需要升级时从 Releases 下载新版 `pixelperch.exe` 覆盖即可。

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
- `.gitattributes` 已将 `*.rs` 标记为 `linguist-language=Rust`，避免与 RenderScript 共用扩展名时被误判。
- 推送到 `main` 会触发 GitHub Actions：构建 → 替换包身份 → 运行测试 → 发布 `build-N` Release；测试日志随 Release 一并上传为 `test.log`。
- 源码不含构建产物、日志与个人配置。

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
| build-20 | 内置自定义图标（`res/pixelperch.ico`） |
| build-19 | 合并官方 1.3.0 + 卡顿修复 |
| build-18 | 中文收起态三段布局：日期 / 周几 / 时间 |
| build-17 | 日期移至左侧、时间移至右侧，间距均分 |
| build-16 | 中文日期格式改为「12月21日」 |
| build-15 | 关闭官方自动更新器，保护自定义配置 |
| build-13 | 全应用卡顿修复 |
| build-11 | QQ 音乐歌词源 + 天气地点兜底 |
| build-10 | 收起态拖动不再带动下层窗口 |
| build-9 | 展开页增加复原图标 |
| build-8 | 灵动岛支持自定义拖动并保存偏移 |

## 安全与声明

- 本项目为非官方自定义增强版，基于 [Rover1218/PixelPerch](https://github.com/Rover1218/PixelPerch) `v1.3.0`，遵循 MIT 许可；上游版权归原作者所有。
- 应用无账号体系、无遥测；所有设置与历史数据保存在本机 `data\` 目录。
- 歌词、天气、日历、壁纸等在线内容由第三方接口提供，需要联网；接口不可用时对应功能会回退或显示空状态。
- 自定义版关闭了官方自动更新；请只从本仓库 Releases 下载，不要混用官方安装包覆盖。
- 安装包未签名，Windows SmartScreen 提示属正常现象；如不放心可自行从源码构建。
- 本项目仅供学习与个人使用。