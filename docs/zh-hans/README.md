# Chief Download Officer — 文档

Chief Download Officer（CDO）是一款适用于 Windows、Linux、macOS 和 Android 的免费下载管理器。它的布局与 Internet Download Manager 用户熟悉的方式一致：工具栏、左侧的类别、一个下载列表，以及一个把下载交给它的浏览器扩展。

这些页面分别介绍程序的各个部分。教程则逐一讲解最常用的操作，每篇一个任务。

![主窗口](../images/main-light.webp)

## 从这里开始

- **[快速上手](getting-started.md)** — 安装 CDO（Windows 上的安装程序、便携版或 zip；Linux 上的软件包；Mac 上的 .dmg），选择语言并熟悉主窗口。
- **[第一次下载](guide-first-download.md)** — 从复制链接到打开文件的两分钟快速体验。

## 下载

- **[添加下载](adding-downloads.md)** — 添加 URL、剪贴板、拖放目标、批量下载和链接列表，以及“开始下载”与“稍后下载”的区别。
- **[链接抓取器和压缩包](link-grabber.md)** — 一次处理许多链接，按包下载；zip、7z 和 rar 压缩包下载后自动解压。
- **[浏览器集成](browser-integration.md)** — 适用于 Firefox（来自 addons.mozilla.org）、Chrome、Edge、Brave、Opera、Vivaldi 和 Helium（来自 Chrome 应用商店）的扩展，它会接收哪些下载，以及 CDO 未运行时会发生什么。
- **[Android 版 CDO](android.md)** — 手机和平板应用、其文件以及包含的内容；其中的[网页浏览器](android-browser.md)可拦截广告。
- **[在服务器上运行 CDO](server.md)** — 在家庭服务器或 NAS（Docker、Unraid）上运行无窗口的 CDO，下载到其文件夹中；从手机或浏览器发送下载。
- **[从手机控制 CDO](remote-control.md)** — 在家中从手机或其他计算机添加链接、磁力链接和种子，并查看和控制列表。

## 整理

- **[下载列表](download-list.md)** — 列、筛选、类别树、多选下载、查找下载，以及删除下载时是否连同文件。
- **[队列与计划任务](queues-and-scheduler.md)** — 少量同时运行下载，按时间启动和停止，完成后关闭计算机。

## 速度与连接

- **[连接与速度](connections-and-speed.md)** — 进度窗口、CDO 如何把文件拆分到多个连接、续传以及限速器。

## 视频与种子

- **[视频下载](video.md)** — 使用 yt-dlp 从视频页面（YouTube、Vimeo 等众多站点）下载视频。
- **[图片画廊](galleries.md)** — 使用 gallery-dl 下载画廊中的图片（Wikimedia Commons、Flickr、DeviantArt 等众多站点）。
- **[种子](torrents.md)** — 磁力链接和 .torrent 文件、选择文件以及分享。
- **[种子设置](torrent-settings.md)** — 种子和磁力链接的所有设置，逐项说明：分享、磁力链接、节点、跟踪器、监视文件夹。
- **[种子与安全](torrent-security.md)** — 他人能看到什么、网络开关、阻止列表、代理。
- **[Debrid 服务账户](debrid.md)** — Real-Debrid、AllDebrid、Premiumize、TorBox 和 Mega-Debrid：通过自己的账户获取文件托管链接。

## 设置

- **[选项](options.md)** — 选项窗口的每个页面，以及把设置迁移到另一台计算机。
- **[选项：常规](options-general.md)** — CDO 如何启动和关闭、剪贴板、浏览器、托盘图标以及显示或隐藏快捷键。
- **[选项：文件类型](options-file-types.md)** — 浏览器按类型、站点、地址和大小把哪些下载交给 CDO。
- **[选项：保存到](options-save-to.md)** — 类别及其文件夹、所有下载使用一个文件夹，以及网络标记。
- **[选项：下载](options-downloads.md)** — 进度窗口和下载完成窗口、队列、重复下载以及 User-Agent。
- **[选项：连接](options-connection.md)** — 每个下载的连接数、站点规则、重试、下载限制和 DNS。
- **[选项：代理 / SOCKS](options-proxy.md)** — HTTP 和 SOCKS 代理、浏览器的 VPN，以及网络适配器断网开关。
- **[选项：站点登录](options-sites-logins.md)** — 站点密码、视频网站的 Cookie、yt-dlp 的配置和受信任的证书。
- **[选项：账户](options-accounts.md)** — Real-Debrid、AllDebrid、Premiumize、TorBox 和 Mega-Debrid 账户。
- **[选项：声音](options-sounds.md)** — 下载完成或失败时播放声音。
- **[选项：区域](options-regional.md)** — 日期和时间格式、以 Mbit/s 显示速度，以及配音视频的语言。
- **[选项：压缩包](options-archives.md)** — 测试和解压压缩包、7-Zip、密码和链接抓取器。
- **[选项：远程](options-remote.md)** — 从手机控制 CDO、向另一台 CDO 发送下载、aria2 RPC。
- **[主题](themes.md)** — 内置外观（Classic、Native、High contrast、Metro、Adwaita、Breeze、Luna、Aero、Aqua、Emerald），以及如何在文本文件中制作自己的主题。
- **[语言](languages.md)** — 87 种界面语言、数字和日期、从右到左的布局，以及如何帮助翻译。
- **[便携模式](portable.md)** — 从文件夹或 U 盘运行 CDO，无需安装。
- **[Windows 7](windows-7.md)** — 适用于 Windows 7 SP1 的版本：其文件、所需组件以及不同之处。
- **[键盘快捷键](keyboard-shortcuts.md)** — 主窗口响应的所有按键，以及屏幕阅读器。
- **[命令行与自动化](command-line.md)** — IDM 的命令行开关、`chiefdownloadofficer-cli` 工具，以及其他程序可使用的自动化 API。
- **[将 CDO 用作 aria2 RPC 服务器](aria2-rpc.md)** — AriaNg、为 aria2 制作的浏览器扩展、NAS 工具和脚本可通过 aria2 的 JSON-RPC 把下载发送给 CDO。
- **[AI 助手（MCP）](ai-assistants.md)** — 让 Claude、Cursor、VS Code 或其他 MCP 助手列出、添加、暂停和移除下载。

## 教程 {#tutorials}

- **[下载文件](guide-first-download.md)** — 复制链接、添加、打开文件。
- **[接收浏览器下载](guide-catch-browser-downloads.md)** — 设置扩展，让点击的下载交给 CDO。
- **[夜间下载](guide-download-overnight.md)** — 把文件加入队列，让计划任务在夜间启动。
- **[续传中断的下载](guide-resume-broken-download.md)** — 连接中断、崩溃或链接过期后继续。
- **[为其他操作保留一些带宽](guide-keep-speed-for-everything-else.md)** — 限制 CDO，让浏览和通话保持流畅。
- **[从页面下载视频](guide-video-from-page.md)** — 选择画质并保存视频。
- **[用 U 盘携带 CDO](guide-usb-stick.md)** — 便携版，下载保存到 U 盘。
- **[在长列表中查找下载](guide-find-in-long-list.md)** — 查找、查找下一个和列筛选。

## 操作指南

- **[按任务分类的全部操作指南](how-to.md)** — 人们常问的问题，每个都配有图片和分步解答：
  - [不再接收某个站点的下载](guide-stop-catching-downloads.md) — 某个站点、某种文件类型、某个浏览器或某次点击留给浏览器。
  - [不再接收磁力链接](guide-stop-magnet-links.md) — 把磁力链接和 `.torrent` 文件交给其他程序。
  - [隐藏“下载视频”按钮](guide-hide-video-button.md) — 在所有位置、某个站点上，或改小。
  - [不弹窗口直接开始下载](guide-skip-download-windows.md) — 不显示下载文件信息、进度窗口或下载完成窗口；以及为什么在点击开始下载前就开始了。
  - [停止种子做种](guide-stop-seeding.md) — 种子完成后停止分享，或限制分享。
  - [只下载种子中的部分文件](guide-torrent-some-files.md) — 取消勾选不需要的文件。
  - [种子与 Windows 防火墙](guide-torrent-firewall.md) — CDO 为什么会询问，以及每个回答的作用。
  - [YouTube 视频无法下载](guide-youtube-video-fails.md) — 更新 yt-dlp、添加 Node.js、提供登录信息。
  - [需要登录的视频](guide-video-signed-in.md) — 使用浏览器的 Cookie 或 Cookie 文件。
  - [视频画质、MKV 或仅音频](guide-video-quality-format.md) — 1080p、4K、MP3、MKV。
  - [视频字幕](guide-video-subtitles.md) — 随视频一起、嵌入视频中，或单独下载。
  - [更多连接，更快下载](guide-more-connections.md) — 针对所有下载、单个正在运行的下载或单个服务器。
  - [使用代理或 VPN](guide-use-proxy.md) — HTTP、SOCKS5、Tor，以及把 VPN 适配器用作断网开关。
  - [下载完成后关机](guide-shut-down-when-done.md) — 完成后关闭计算机或退出 CDO。
  - [一次下载一个文件](guide-one-download-at-a-time.md) — 一个接一个运行的队列。
  - [更改下载文件夹](guide-change-download-folder.md) — 每个类别的文件夹、全部使用一个文件夹、自建类别。
  - [所有类别放在一个文件夹内](guide-change-download-folder.md#one-parent-folder) — 设置“常规”的文件夹，各类别的文件夹随之变化。
  - [重命名或移动下载](guide-rename-or-move-download.md) — 开始前、完成后或中途停止时。
  - [一次下载多个链接](guide-download-many-links.md) — 复制的链接、文本文件、整个页面、编号文件。
  - [重复的下载](guide-duplicate-downloads.md) — CDO 如何处理已有的链接。
  - [删除下载及其文件](guide-delete-download-and-file.md) — 连同文件删除，或只从列表中移除。
  - [不让 CDO 随 Windows 启动](guide-start-with-windows.md) — 或让它随 Windows 启动。
  - [用 X 关闭 CDO](guide-close-or-keep-running.md) — 退出、继续驻留在托盘中，或最小化到任务栏。
  - [CDO 不接收下载](guide-cdo-not-catching-downloads.md) — 依次检查的内容。
  - [“此站点只允许浏览器访问”](guide-site-lets-only-browsers-through.md) — Alt+单击，或使用站点规则。
  - [整个播放列表或频道](guide-video-playlist.md) — 所有视频、统一画质、编号名称。
  - [重试失败的下载](guide-retry-failed-downloads.md) — 自动重新开始，以及卡在 99% 的下载。
  - [下载错误是什么意思](guide-download-error-messages.md) — 403 Forbidden、404、链接过期、服务器繁忙、驱动器缺失。
  - [自动解压压缩包](guide-extract-archives.md) — ZIP、RAR、7z 及其密码。
  - [把下载发送到手机](guide-send-to-phone.md) — 或从手机浏览器控制 CDO。
  - [把 CDO 迁移到新计算机](guide-move-to-new-computer.md) — 列表和设置，或仅设置。
  - [更新 CDO](guide-update-cdo.md) — 立即更新，以及当前版本。
  - [语言和深色模式](guide-change-language.md) — 语言、深色模式、主题和界面大小。

## 帮助

- **[崩溃报告](crash-reports.md)** — CDO 意外关闭或停止响应时崩溃报告窗口显示什么、报告包含什么，以及如何发送。
- **[疑难解答](troubleshooting.md)** — 下载失败、浏览器未交出下载或计划未启动时检查什么。
- **[浏览器与 CDO 未连接](browser-help.md)** — 扩展上红色 **!** 的含义，逐一说明原因及修复方法。
- **[发布版本](https://github.com/PointersMZX/chiefdownloadofficer/releases)** — 下载最新版本。
- **[给 CDO 评分](https://chiefdownloadofficer.com/#rate)** — 在网站主页或下载页面给出一到五星；再次评分可修改或移除评分。
- **[报告问题](https://github.com/PointersMZX/chiefdownloadofficer/issues/new/choose)** — 或使用 CDO 中的**帮助 → 报告问题**，它会自动填入你的版本、系统以及 CDO 的安装方式。

---

> 除特别说明外，这些文档中的截图显示的是 Windows 和浅色主题；网站上每张截图旁都有对应的深色版本。CDO 跟随系统的深色模式：当 Windows（或桌面环境）设为深色时，CDO 也是深色的。
