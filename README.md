<div align="center">

# PixelPerch 自定义增强版

**Windows 11 顶部灵动岛 + 玻璃 Dock · 基于官方 v1.3.0 的个人非官方增强版**

[![Latest release](https://img.shields.io/github/v/release/DZM520/pixelperch?label=release)](https://github.com/DZM520/pixelperch/releases/latest)
[![Build](https://img.shields.io/github/actions/workflow/status/DZM520/pixelperch/build.yml?branch=main&label=build)](https://github.com/DZM520/pixelperch/actions/workflows/build.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](https://github.com/Rover1218/PixelPerch/blob/v1.3.0/LICENSE)
![Windows 11](https://img.shields.io/badge/Windows-11-0078D4)

### [⬇ 下载最新版 pixelperch.exe](https://github.com/DZM520/pixelperch/releases/latest/download/pixelperch.exe)

[全部版本](https://github.com/DZM520/pixelperch/releases) · [上游项目 Rover1218/PixelPerch](https://github.com/Rover1218/PixelPerch) · [构建与源码](#构建与源码)

</div>

> 这是基于官方 PixelPerch v1.3.0 源码的个人自定义增强版，**非官方版本**。保留上游 MIT 许可与原作者版权，主要增加了更稳定的多源歌词、中文天气地点兜底、灵动岛自定义拖动、中文日期布局与全应用流畅度修复，并关闭了会覆盖自定义版的官方自动更新器。

## 简介

PixelPerch 是常驻 Windows 11 顶部的一个小胶囊（灵动岛）：鼠标指向它即可展开音乐、搜索、剪贴板、便签、待办、日历、文件架、通知、快捷控制等功能；也可以替代系统任务栏，变成贴在屏幕边缘的玻璃 Dock。

本项目在官方 **v1.3.0** 基础上维护自定义补丁，当前最新发布为 **build-20**，CI 测试 **1016 passed / 0 failed / 80 ignored**。

## 下载与安装

**系统要求：Windows 11 x64**

1. 从 [Releases](https://github.com/DZM520/pixelperch/releases/latest) 下载 `pixelperch.exe`。
2. 先退出正在运行的旧版 PixelPerch。
3. 将 `pixelperch.exe` 放到固定目录并双击运行；已有旧版可直接覆盖同名 exe。
4. 设置、歌词配置、剪贴板、便签等数据都保存在 exe 同级 `data` 目录，覆盖升级不会改动 `data\config.toml`。
5. 如需通知功能，请在首次弹窗中允许通知；也可以进入 **设置 → 通知** 按提示开启。自定义构建已写入 `PixelPerch.Personal` 包身份，通知权限页面可正常操作。

> 这是单文件便携形态，没有安装器；换目录时请把 `data` 文件夹一起移走。

## 相比官方版的新增与改动

| 模块 | 改动 |
| --- | --- |
| **歌词** | **LRCLIB + 网易云音乐 + 酷狗音乐并行查询**，并接入 **QQ 音乐歌词源**；支持「歌名 + 歌手」精确匹配、仅歌名 + 时长差匹配、去括号后缀兜底；收起胶囊第二行显示当前歌词行，无歌词时回退显示歌手名。 |
| **灵动岛交互** | 支持自定义拖动灵动岛，偏移量保存到 `config.toml` 的 `offset_x` / `offset_y`；展开页左上角增加复原初始位置图标；设置页提供「还原初始位置」；收起胶囊拖动时不会带动下层窗口。 |
| **中文日期布局** | 收起态改为「**12月21日　周一　时间**」三段布局：月日最左、周几居中、时间最右，四段间距均分。 |
| **天气地点** | 中文区县/地名查询增加兜底解析，解决天气组件一直显示「找不到该地点」的问题。 |
| **流畅度** | 动画期间启用 1ms 定时器精度；切 tab 不再重置定时器；DirectWrite 文本布局跨帧缓存；设置页滚轮缓动与按值重绘；歌词按需重绘；任务管理器进程描述缓存；窗口悬停与列表平滑滚动修复。 |
| **官方 1.3.0 功能** | 合并官方 1.3.0 全部更新：透明度滑条、Windows 主题色、收起态完全隐藏、列表平滑滚动 + 细滚动条 + 可拖动 thumb、悬停高亮、磁盘卡片、Dock 跳转列表、更多文件预览、多屏托盘图标、固定浏览器配置文件，以及官方 Dock / 灵动岛 / 设置修复。 |
| **更新与打包** | 自定义版关闭官方内置更新（`PATCHED = true`），避免官方版覆盖 exe 后不识别 `offset_x` / `offset_y` 导致配置看起来丢失；构建时自动将清单包名替换为 `PixelPerch.Personal`；应用图标替换为 `res/pixelperch.ico` 中的自定义图标。 |

## 继承自上游的主要功能

- **灵动岛标签页**：音乐、搜索、AI 快捷入口、日历、便签、待办、文件架、小组件、壁纸、工具（截图/格式转换）、任务管理器、屏幕使用时间、剪贴板历史、通知、快捷控制、弹窗提示。
- **玻璃 Dock**：可替代 Windows 任务栏，支持固定/运行中应用、窗口实时预览、托盘图标、电量与麦克风指示、通知角标、屏幕四边停靠、多屏、最大化窗口时隐藏等。
- **文件预览**：在资源管理器或桌面选中文件按 `Space` 预览，方向键切换，`Space` / `Esc` 关闭。
- **多语言**：自动跟随 Windows 显示语言，也可在 **设置 → 通用** 切换（含简体中文）。
- **本地优先**：无账号、无跟踪；截图、剪贴板、壁纸、便签等数据都留在本机 `data` 目录。

### 默认快捷键

| 快捷键 | 作用 |
| --- | --- |
| `Alt + Space` | 搜索（`Enter` 打开，`Ctrl + Enter` 打开所在文件夹，`Esc` 关闭） |
| `Ctrl + Print Screen` | 截图：拖选区域或点击窗口，`Enter` 截全屏，`Esc` 取消 |
| `Space`（选中文件时） | 文件预览 |
| `Win + 1` ~ `Win + 9` | Dock 开启时打开对应位置的应用 |

搜索和截图快捷键可在设置中修改或关闭。

## 数据与网络

所有数据都位于 `pixelperch.exe` 同级的 `data` 文件夹（默认安装位置通常是 `%LOCALAPPDATA%\Programs\PixelPerch\data`）：

- `config.toml`：全部设置（包含自定义的`offset_x` / `offset_y`）
- `clipboard\`、`screenshots\`、`wallpapers\`：剪贴板历史、截图、壁纸缓存
- `notes.json`、`reminders.json`、`shelf.json`、`search.json`、`screentime.json`、`calendars.json`：便签、提醒、文件架、搜索历史、屏幕时间、日历链接等

联网服务仅在对应功能使用时访问：

- **同步歌词**：播放音乐且开启歌词时，将歌名/歌手发送给 LRCLIB、网易云音乐、酷狗音乐、QQ 音乐
- **天气小组件**：将查询地点发送给 Open-Meteo
- **壁纸**：访问 Wallhaven、Picsum、Bing
- **日历**：仅在设置中粘贴日历链接后，定时读取你配置的日历
- **网页搜索**：仅在主动选择「在网页上搜索」时访问 Google
- **自动更新**：自定义版已关闭

## 构建与源码

本仓库保存自定义增强版的 **README** 与 **GitHub Actions 构建工作流**（`.github/workflows/build.yml`）。完整整包源码（官方 v1.3.0 + 本地补丁）通过工作流下载并构建，当前源码包地址：

`https://aka.doubaocdn.com/s/VPogUMxCPi`（build-20，若链接失效请以 `.github/workflows/build.yml` 中的地址为准）

GitHub Actions 流程：下载源码包 → `cargo build --release --locked` → 将清单中的 `packageName="PixelPerch.SetupApp"` 等长替换为 `packageName="PixelPerch.Personal"` → `cargo test --release --locked` → 发布 release `build-N`（包含 `pixelperch.exe` 与 `test.log`）。

本地手动构建（需要 Rust、Visual Studio C++ Build Tools 与 Windows 11）：

```powershell
cd PixelPerch-1.3.0-lyrics
cargo test --release --locked
cargo build --release --locked
# 产物：target\release\pixelperch.exe
```

> 本地直接 `cargo build` 默认嵌入 `PixelPerch.SetupApp` 包身份；如要与 Release 完全一致，需要按工作流执行一次清单包名等长替换。

## 版本记录

| 版本 | 内容 |
| --- | --- |
| **build-20** | 替换 `res/pixelperch.ico` 为自定义应用图标（6 个尺寸，16–256），重新打包发布 |
| **build-19** | 合并官方 v1.3.0 全部功能与修复，保留全部自定义补丁并补齐平滑滚动、悬停高亮与卡顿修复 |
| **build-18** | 收起态改为「12月21日　周一　时间」三段布局，间距均分 |
| **build-17** | 收起态日期放最左、时间放最右 |
| **build-16** | 中文日期改为「12月21日」样式 |
| **build-15** | 关闭内置官方更新器，修复更新后配置解析失败、设置看似丢失的问题 |
| **build-13** | 全应用卡顿修复：1ms 定时器精度、DirectWrite 文本布局缓存、设置页滚轮缓动等 |
| **build-11** | 新增 QQ 音乐歌词源与中文区县天气地点兜底 |
| **build-10** | 收起胶囊拖动不再带动下层窗口 |
| **build-9** | 展开页增加复原初始位置图标，设置页增加「还原初始位置」 |
| **build-8** | 支持自定义拖动灵动岛并保存 `offset_x` / `offset_y` 偏移 |

完整构建记录、验证数据与可调参数见 [Releases](https://github.com/DZM520/pixelperch/releases) 中的 `test.log` 以及各版本的提交记录。

## 致谢与许可

- 上游项目：[Rover1218/PixelPerch](https://github.com/Rover1218/PixelPerch)（v1.3.0）
- 许可协议：**MIT**，保留上游原作者版权声明；本仓库维护自定义补丁与发布流程。
- `res/brands` 中的品牌图标归各自所有者所有，仅用于指向对应服务；本项目与 Microsoft、Apple、上游作者及所链接服务无隶属关系。
