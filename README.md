<div align="center">

<img src="crates/app/assets/icons/app/cdo-256.png" width="120" alt="首席下载官" />

# 首席下载官 · Chief Download Officer

**网页、FTP、磁力、在线视频，一个下载管理器全管 —— Windows（含 Windows 7 版）+ Android 双端，浏览器扩展把下载统统交给它**

网页 / FTP / BitTorrent（种子、磁力、整文件夹）与在线视频同在一个下载列表：分片并发、断点续传、镜像逐字校验、站点规则与 P2P 封禁，删除进回收站；
视频由 yt-dlp 识别，画质自选、边下边看、直播可录；浏览器扩展（Chromium 系 / Firefox）接管浏览器下载，Android 手机版与桌面同一套引擎、列表同步。

</div>

---

> 本仓库为首席下载官（ChiefDownloadOfficer，CDO）的统一仓库：桌面端在 `crates/`（Rust），Android 端在 `android/`（Kotlin），浏览器扩展在 `extension/`；发布产物不入库，出产物时落在本地 `release/`。

## 功能一览

- **多源下载** —— 网页、FTP、BitTorrent（种子 / 磁力 / 整文件夹）与在线视频、歌单；视频可只下字幕
- **高速与校验** —— Range 分片并发、断点续传、全局 / 单任务限速；镜像逐字节验证是同一文件后才启用；HLS / DASH 多片段并发
- **站点规则与封禁** —— 按站点自定义 User-Agent、请求头、连接数、代理；P2P 封禁名单（多分卷列表完整生效）
- **视频下载** —— 画质与音轨自选、边下载边预览、直播流录制保留
- **预览 / 统计 / 迷你模式** —— 文件预览面板、下载统计、迷你模式贴边停靠
- **发送到设备** —— 把下载发送到手机或另一台电脑；配对双向证明，配对码不在网络明文传输
- **链接抓取** —— 抓取网页里的链接，支持整文件夹（FTP、网页服务器、网盘、Hugging Face、GitHub releases）
- **浏览器扩展** —— Chromium 系与 Firefox 扩展接管浏览器下载；本页媒体可发送直播流
- **Android 手机版** —— 与桌面同一套下载引擎，下载列表双端同步
- **命令行与自动化** —— 无界面下载（`chiefdownloadofficer-cli`）与 MCP 服务器（`chiefdownloadofficer-mcp`），可接入别的工具
- **删除进回收站** —— 删除下载的文件进回收站，回收站不收的予以保留
- **多语言** —— 88 种语言（含中文）

## 目录结构

```
ChiefDownloadOfficer/
├── crates/           桌面端与下载引擎（Rust 工作区：界面、引擎、命令行、MCP 等）
├── android/          Android 端（Kotlin，同一套下载引擎）
├── extension/        浏览器扩展源码（Chromium 系与 Firefox）
├── docs/             使用手册
├── i18n/             多语言目录（88 个语言）
├── art/              图标与美术
├── changes/          下一版的变更条目（一条一文件）
└── release/          发布产物（不入库；出产物时落在本地）
```

## 获取

- 发布产物在 [GitHub Releases](https://github.com/PointersMZX/chiefdownloadofficer/releases)（当前 1.0.0，正式版）：
  - Windows 10/11 x64 安装目录（zip）
  - Windows 7 SP1 x64 安装目录（zip）
  - Linux：x86-64 与 ARM64 的 AppImage、tar.gz、.deb、.rpm
  - macOS：Apple Silicon 与 Intel 的 dmg
  - Android：universal 与 arm64-v8a / armeabi-v7a / x86_64 共 4 个 APK
  - 浏览器扩展：Chromium 系 zip（手动安装）与 Firefox xpi
  - SHA256SUMS 校验文件
- 产品文档与完整更新日志：[chiefdownloadofficer.com](https://chiefdownloadofficer.com)

## 构建

- 桌面端：Rust 工作区（`crates/`），Windows 7 版用专用工具链（`tools/win7/`）
- Android 端：`android/` 内 Gradle 构建（含 Rust 引擎交叉编译）
- 浏览器扩展：`tools/extension/` 打包

## 交流

- 问题与反馈：[GitHub Issues](https://github.com/PointersMZX/chiefdownloadofficer/issues)

## 版权

首席下载官基于 Mister Download Manager 制作。

Copyright © 2026 ChiefDownloadOfficer All Rights Reserved
