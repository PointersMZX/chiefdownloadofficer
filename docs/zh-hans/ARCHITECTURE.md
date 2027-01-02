# 架构

Chief Download Officer 各部分如何协同工作。

## Crate

| 路径 | Crate | 作用 |
|---|---|---|
| `crates/engine` | `cdo-engine` | 通过 HTTP(S) 或 FTP(S) 下载单个文件：探测、分段规划器、连接工作线程、续传状态、按主机限制、限速器、校验和、代理脚本 |
| `crates/app` | `cdo-app` | 桌面应用（`chiefdownloadofficer.exe`，egui）：列表、类别、队列、计划任务、对话框、托盘、设置 |
| `crates/cli` | `cdo-cli` | 带进度的无界面下载（`get`、`resume`）、视频、种子以及自动化 API 的命令：应用的程序运行的库（`chiefdownloadofficer --cli …`），以及一个用相同参数、终端和退出码启动它的小启动器 `chiefdownloadofficer-cli` |
| `crates/mcp` | `cdo-mcp` | MCP 服务器（`chiefdownloadofficer-mcp`）：AI 助手通过自动化 API 列出、添加并控制正在运行的应用的下载任务 |
| `crates/remote` | `cdo-remote` | 远程控制（#141）：本地网络中已配对的手机或电脑使用的 HTTPS 服务器（其页面、配对码、设备令牌、自签名证书）；每个请求都变成应用应答的自动化 API 命令 |
| `crates/aria2` | `cdo-aria2` | aria2 的 JSON-RPC（#2171）：在 127.0.0.1 上通过 HTTP 和 WebSocket 提供 `/jsonrpc`（在允许时也包括远程控制的本地网络地址）；每次调用都会检查（`token:` 密钥、`Host`、`Origin`），并作为 `cdo_ipc::aria2::Ask` 询问应用；以及列表变化的通知 |
| `crates/nmhost` | `cdo-nmhost` | 浏览器的原生消息传递主机：接收扩展捕获的下载任务并交给应用 |
| `crates/ipc` | `cdo-ipc` | 单实例通道（受令牌保护的本地套接字）、数据文件夹、应用与主机共享的捕获规则，以及应用与命令行共享的站点规则（#1778：User-Agent、请求头、连接数、类浏览器连接，以及 #1960 的按站点模式的代理） |
| `crates/debrid` | `cdo-debrid` | Debrid 账户（#44）：服务的官方 API（Real-Debrid、AllDebrid、Premiumize、TorBox、Mega-Debrid）把文件托管站的链接变成引擎直接下载的直链 |
| `crates/cnl` | `cdo-cnl` | Click'n'Load 2（#37）：监听 127.0.0.1:9666 的监听器，把链接站点的帖子读入供链接抓取器使用的包，并限制接受的内容 |
| `crates/extract` | `cdo-extract` | 压缩包解压（#37）：进程内的 zip、tar、gz 和 xz；7z 和 RAR 通过已安装的 7-Zip 作为独立程序运行；需要时通过 HatchZip 就地解压。压缩包测试（`check.rs`，#1661）：`7z t`，不依赖它的进程内 ZIP 检查，以及把 ZIP 的损坏条目标记在文件中 |
| `crates/geo` | `cdo-geo` | 下载任务服务器所在位置（#140）：由 DB-IP 的 Lite 数据构建的 IP 到国家范围表（`tools/geo/build.py`），仅在本电脑上查找，以及国家旗帜 |
| `crates/tools` | `cdo-tools` | 通过 yt-dlp 和 ffmpeg 处理视频页面，通过 gallery-dl 处理图片图库（作为独立程序运行）；选择网络适配器时，它们的连接经过 CDO 在 127.0.0.1 上的代理并绑定到该适配器（`relay.rs`）；每个都在可写入的文件夹中运行，也包括其 TEMP（`workdir.rs`） |
| `crates/crash` | `cdo-crash` | 崩溃和冻结报告：监视进程、进程外 minidump、符号化堆栈、报告文本和发布日志（[crash-reports.md](crash-reports.md)） |
| `crates/torrent` | `cdo-torrent` | 通过 librqbit 支持 BitTorrent 和磁力链接 |
| `crates/labserver` | `cdo-labserver` | 带有请求日志和故障注入的 HTTP Range 服务器，以及带有自身故障的 FTP/FTPS 服务器，用于测试和基准测试 |
| `extension/` | — | Chromium（MV3）和 Firefox 扩展 |
| `docs/` | — | 用户指南和教程、本文件、基准数据；网站把指南作为帮助页面，帮助菜单会打开它 |
| `changes/` | — | 下一个版本的更新日志条目，每个更改一个文件（CONTRIBUTING.md）；`tools/release/changelog.py` 把它们放入 CHANGELOG.md 的 `[Unreleased]` 中供读取，发布时再移入对应章节 |
| `website/` | — | chiefdownloadofficer.com 自己的页面（主页、下载、功能、主题、常见问题）；`tools/website/build.py` 添加来自 `docs/` 的帮助内容和来自 CHANGELOG 的新闻，共 22 种语言，并由 GitHub Pages 发布 |

依赖关系指向内部：`app`、`cli`、`mcp`、`nmhost` 和 `remote` 使用 `engine` 和 `ipc`；引擎对 UI 一无所知。应用只通过引擎的事件（进度、分段表快照、完成、失败）观察引擎。

## 引擎

```
Download
 ├─ probe()              size, resumable?, validators (ETag / Last-Modified), file name
 ├─ Planner (pure)       segment table: equal parts for the first connections (a resume on
 │                       more connections cuts what is left into equal parts too), then, when
 │                       a connection is free, the part that would finish last is split by
 │                       speed so both end together (unless its connection finishes it within
 │                       ~4 first-byte times), or,
 │                       with nothing to split, a quiet connection's last part is taken over
 │                       (planner.rs, tested by random simulation)
 ├─ Worker × N           one HTTP/1.1 connection each, reused across segments; ones far
 │                       slower than the others, and ones quiet for 2 s while others
 │                       receive, reconnect; free ones wait for work until the file is complete
 │    └─ writes at its offset into <name>.mdm.part (created sparse)
 ├─ HostLimits           learns how many connections each server accepts
 ├─ Limiter (shared)     per-download and global token buckets
 ├─ State                segment table saved atomically (craft-atomic) for crash-safe resume
 └─ events → channel     Progress, Done, Failed
```

当每个分段都完成后，会按预期大小检查部分文件并重命名为正式文件；文件日期可以跟随服务器的日期。

既没有大小也没有范围的响应会在一个连接上按顺序写入（`single_stream`），并且可能永远不会结束（网络电台、摄像头画面：`Snapshot::endless`）。`Download::keep` 会在当前位置结束它，已到达的内容会像服务器在那里结束一样被完成（#1780）；只有进度窗口的“停止并保存”会调用它（`App::keep_by_hand`、`Job::keep`）。其他所有停止都会取消它，就像服务器无法续传的任何下载一样。

这种自行结束的响应（干净关闭或其最后一块）可能已被代理或服务器的时间限制截断（#2222）：`check_end` 会再次请求从最后一个到达字节之后的字节（`end_says`）。超过已到达大小的大小会以 `ShortBody` 失败：206 的 Content-Range，或仅在两个响应携带相同强 ETag 或 Last-Modified 时的 200 Content-Length（200 是重新发送的文件，动态生成的文件长度可能不同）。相同的大小会完成它；没有可依据的内容则以 `Outcome::size_unchecked` 完成，并在日志中写一行。表单（POST）不会再次请求，用“停止并保存”保留的响应也不会。

压缩包测试发现损坏且能够定位（ZIP 的条目，#1661：应用的 `archtest.rs`）的已完成文件会再次变成部分文件（`repair.rs`）：其最后的续传状态由被要求保留它的下载交回（`Options::keep_state`、`Snapshot::kept`），仅剩损坏的范围需要获取，每个范围提前几个字节开始以进行重叠检查，并写回该状态，文件则重命名为其部分文件。续传它是普通的续传：使用相同验证器的 `If-Range`、重叠检查、摘要；服务器上发生变化的文件会以 `FileChanged` 失败。

下载任务的第一个请求（`get`）会自行跟随重定向和指向文件的页面（等待页面的刷新）。链接不是文件地址的站点在 `sites/` 中有对应模块（Google Drive：`sites/gdrive.rs`，其共享文件夹的页面在那里读取并由 `hub.rs` 列出；MediaFire：`sites/mediafire.rs`；Rapidgator：`sites/rapidgator.rs`；LuluStream：`sites/lulustream.rs`；WeTransfer：`sites/wetransfer.rs`，其传输页面和下载按钮地址由其 API 转换为文件的签名地址，`download::wetransfer_file`）：它把链接转换为文件的地址，读取站点自己的页面（确认表单、下载按钮、错误页面），命名其拒绝（`Error::Refused`），以及文件地址过期时给出新地址的页面（`sites::origin`，当连接遇到过期地址时再次询问，每次过期最多一次，并且对随后拒绝的地址绝不立即再次询问；Rapidgator 的页面是下载来源的浏览器标签页，`Options::page`），并带有无需网络的纯函数测试。只有在表单被提交后才会提供文件的页面（LuluStream 的画质页面）用 `PageSays::Form` 说明这一点：`get` 只在其下一个请求中提交该表单的字段（`application/x-www-form-urlencoded`），并把响应作为页面读取；以表单再次响应的站点会在短暂且递增的暂停后再次提交（`FORM_REPOST_PAUSE`），最多 `MAX_FORM_POSTS` 次，然后以站点的名义拒绝（`sites::form_refused`）。实验服务器在端到端测试中用真实主机名模拟这样的站点（`labserver/src/drive.rs`、`labserver/src/mediafire.rs`、`labserver/src/rapidgator.rs`、`labserver/src/lulustream.rs`、`labserver/src/wetransfer.rs`）。

FTP 和 FTPS（`ftp.rs`）使用相同的规划器、工作线程和状态：一个分段是在控制会话上执行 `REST` + `RETR`，而不是带范围的 `GET`，`SIZE` 和 `MDTM` 代替请求头，会话按下载任务池化并在分段间复用。

交给链接抓取器的文件夹（#1774，`folder.rs`）会连同子文件夹一起按广度优先读取：FTP 文件夹通过 `MLSD`，否则通过 `LIST`（`ftp::Lister`，每个文件夹一个会话），Web 服务器的列表页面（“Index of”，通过标题识别）按 `page_links` 读取页面的方式处理。条目是文件夹中的一个名称，按名称匹配：指向别处的链接（另一主机、上级文件夹、带查询、更深路径）或不是普通名称的名称都不算条目，FTP 的符号链接不会被跟随。请求的深度（最多 `MAX_DEPTH`）、`MAX_FOLDERS`、`MAX_FILES` 和每个列表的大小会加以限制。应用会把每个文件夹的文件做成一个包，其文件夹是下载文件夹下的树结构（`grabber.rs`）；实验服务器通过 HTTP 和 FTP 提供虚构的树、恶意树和巨大的树（`labserver/src/tree.rs`），用于端到端测试。

交给链接抓取器的 Hugging Face 模型或数据集（或其某个版本下的文件夹）以及 GitHub 发布或标签（#1772，`hub.rs`）通过站点的公开 API 列出：首先把修订变成其提交，然后逐页读取树（仅通过同一 API 的 `Link: rel="next"`），每个条目的路径只有在它是所请求文件夹内由普通名称组成的相对路径时才会被采用（`hub::relative_path`：没有 `..`、绝对路径、驱动器或设备名），并按名称匹配；文件的地址由仓库、提交和这些名称构建，绝不取自响应。每个文件保留其大小和站点发布的 SHA-256（LFS 文件的、发布资源的 `digest`），它成为下载任务的校验和。应用会创建一个包，其文件夹是下载文件夹下地址的路径，每个文件位于其中的各自文件夹内（`Imported::within`），默认不勾选；站点登录中为 `huggingface.co` 设置的密码仅作为访问令牌（`Authorization: Bearer`）发送给 Hugging Face 自己的主机。实验服务器模拟两个 API（`labserver/src/hub.rs`）：页面、受限仓库、恶意路径、错误摘要和速率限制。

服务器上 ZIP 内的文件（#1775，`remotezip.rs`）从 ZIP 末尾的目录表读取：下载文件信息的一次查找（`look`：最后 `TAIL` 字节，用于判断服务器是否发送分段，并保存大多数压缩包的目录表）使预览成为可能，Zip 预览（`zippreview.rs`）则列出该表（`list`：当 ZIP64 记录和目录表不在末尾时请求它们）。解析器是作用于字节的纯函数，并经过模糊测试（`fuzz/fuzz_targets/zip_directory.rs`）：目录表最多 `MAX_DIRECTORY` 字节和 `MAX_ENTRIES` 个条目，每个名称最多 `MAX_NAME`，ZIP64 的字段在其扩展字段内读取，每个条目的数据位于目录表之前且与其他条目不重叠（重叠条目会使压缩包被拒绝），不是普通相对路径的名称会被排除。选中的文件是一个下载任务（`Item::zip`、`Job::Zip`）：`Fetch` 再次请求目录表，然后在一个范围请求中请求每个文件的本地头和数据（使用压缩包验证器的 `If-Range`），解包存储和 Deflate 数据，计数并用目录表中的 CRC-32 校验，然后把字节交给解压的写入器（`cdo_extract::put_file`：与其他解压条目相同的路径检查和暂存文件夹）。实验服务器提供虚构的 ZIP（`labserver/src/zip.rs`）：ZIP64、恶意压缩包、重叠条目、过大的目录表，以及其中任意一种不带范围的版本。

## 应用

一个按固定像素坐标绘制的 egui 窗口，加上每个对话框一个独立的立即模式视口。`app.rs` 保存状态（下载任务、队列、设置、列表选区），并把菜单、工具栏、按键和 IPC 命令转换为操作。每个对话框是独立模块，并返回一个 `Outcome`（打开、关闭、带值完成）。仅限 Windows 的调用局限在 `win32.rs` 中，Linux 和 macOS 的对应调用局限在 `unix.rs` 中（从会话开始，到浏览器主机、声音、在文件夹中显示、崩溃处理器）；其他所有文件都是安全、可移植的 Rust。字体来自系统：Windows 的 Fonts 文件夹、macOS 的系统字体、Linux 上的 fontconfig（`theme.rs`）。界面语言的文字字体在启动时加载；其他文字系统的文本在第一次显示时获得其字体：从 CDO 为每种文字系统准备的系统字体列表中获取（列表中第一个包含该字形的文件；在 Windows 上，按界面语言顺序排列的一份汉字列表，`theme::han_files`，适用于启动时加载的字体、之后找到的字体以及 DirectWrite 的字体），然后，在 Windows 和 macOS 上，对列表中没有命名的字体使用系统自己的回退字体（DirectWrite 的、CoreText 的，通过 fontique：`egui_system_font_provider`）；Linux 则向 fontconfig 询问任何字形。在 Windows 上，拉丁文、希腊文、西里尔文和单码点 CJK 文本由 DirectWrite 绘制（`win32.rs`，通过 egui 的字形光栅化钩子）：查看 → 文本 → 平滑 使用其自然模式，按请求的大小抗锯齿并以四分之一像素定位，使用字体自身的步进宽度；经典（默认）使用 GDI 经典模式，因此每个字母经过微调的轮廓与整数像素宽度会一起呈现。CJK 使用界面语言的系统字体；组合标记、多码点簇和缺失字形以及其他文字系统仍由 egui 处理。

### 主题

控件绘制时使用的每种颜色和尺寸都来自当前主题（#45）。主题是一套浅色和深色调色板、度量、控件样式和图标样式（`palette.rs`）：

- **调色板角色。**`palette.rs` 为每个角色声明稳定的键（`"button.hot"`、`"list.row"`、`"caption"`……）、描述以及经典外观的浅色和深色值，直接写出（经典外观不是派生出来的）。共享绘制器（`winui.rs`、`chrome.rs`、`list.rs`、`scrollbar.rs`）通过 `theme::colors()` 和 `theme::metrics()` 读取它们，并据此决定每个控件的状态；任何绘制代码都不持有自己的颜色。
- **派生调色板。**`derive.rs` 从几个种子（背景、表面、文字、强调色……）生成整套调色板，在 OKLab 中混合其他每个角色，并保持 WCAG 对比度（文字 4.5:1，边缘 3:1）；高对比度会在此基础上加强每条边缘。`native.rs` 用系统的强调色和对比度生成原生主题的种子（Windows 的设置、Linux 上的 freedesktop portal、macOS 的强调色）。
- **控件样式。**`palette::Controls` 命名每个控件的形状（文本框、复选框、按钮、进度条、滚动条、焦点标记、标题栏）；样式主题（Metro、Adwaita、Breeze、Luna、Aero、Aqua、Emerald）选择各自的形状，在 Windows 上 CDO 随后自行绘制标题栏（`caption.*` 角色）。
- **主题文件。**`themefile.rs` 从数据文件夹的 `themes` 中读取 TOML 或 JSON（一个文件，或 `<id>/theme.toml` 及其旁边的图标）。文件只命名它更改的内容；其余来自它 `inherits` 的主题（内置主题的 id 或另一个文件，默认为经典外观），沿着一条拒绝循环的继承链。未知键是警告而不是错误。内置样式主题也是这样的文件，随程序携带（`crates/app/assets/themes`）。
- **图标集。**`themeicons.rs` 按用途绘制主题的图标（按用途命名：`tb-add-url`、`cat-music`……，16、24、32 和 48 px 的 SVG 或 PNG，`-symbolic` 图标以文字颜色着色），代替经典外观自己的图标；集合缺少的需求保留经典图标。

窗口把控件放在哪里仍由其布局决定。文件名之前的图标（`fileicons.rs`）也是如此：Windows 外壳的系统图像列表、macOS 访达的（NSWorkspace）、Linux 桌面的图标主题（`xdgicons.rs`，shared-mime-info 和 Icon Theme Specification）。每种类型每个像素大小查找一次，在后台线程上进行。系统图标就绪之前以及系统没有图标的地方，使用 Tango 的图标（随附）作为替代。

### 绘制

窗口使用 OpenGL（eframe 的 glow）或通过 eframe 的 wgpu 使用系统自己的图形 API 绘制，且只用该后端：Windows 上的 Direct3D 12（那里的默认值）、Linux 上的 Vulkan、macOS 上的 Metal（那里的可选值；在真实显卡尝试之前，OpenGL 仍是它们的默认值，#206）。查看 → 绘制方式 从中选择一个，从下次启动起生效。所有系统上使用同一条代码路径（`crates/app/src/renderer.rs`）：所选方式无法启动时，会尝试另一个，因此窗口总能打开。使用系统 API 的受监视启动会留下一个标记，直到绘制第一帧：在此之前结束的启动（驱动程序内崩溃）、10 秒内没有出现第一帧的启动（CDO 随后以 OpenGL 重新启动），或 10 分钟内两次丢失显卡，都会连同原因被记住，并在菜单中显示。当处理器被其他程序占满时，该等待时间按六分之一计算（最多一分钟），此时延迟到达的第一帧会在下次启动时重试，而不是被跳过一周（#2729：在 64 个繁忙线程旁，健康显卡的 Direct3D 12 耗时超过 10 秒）。在显卡丢失后 10 分钟内无法启动的方式不会被记住：其驱动程序可能仍在重置（#1974：Direct3D 12 此时只能找到 WARP），因此下次启动会再次尝试它。使用 OpenGL 时，eframe 无法绘制的窗口（无法使其上下文成为当前、无法显示其帧）会被跳过，并在 100 毫秒后再次绘制；绘制持续失败数秒的窗口也被视为设备丢失（CDO 重新启动；10 分钟内两次，则在 Windows 上记住 OpenGL 会失败）。wgpu-core 有时会直接解包驱动程序的某些结果，而不是调用设备丢失回调（#2128：Direct3D 12 的 DXGI_ERROR_DEVICE_REMOVED 上的 `PendingWrites::activate`）：panic 钩子（`crash.rs`）会把来自 wgpu 自身代码的此类 panic 交给同样的丢失处理（`renderer::lost_panic`），因此它会重新启动 CDO，而不是以报告结束它。在 Windows 上，冻结或崩溃的报告显示窗口或崩溃线程位于 OpenGL 驱动内时，也会由崩溃报告窗口（`crashui.rs`）根据堆栈中的模块记住（#847、#1659）。
该分支的 eframe 通过其视口钩子（`gl_paint_failed`，#1448）告知 CDO。

查看 → 界面大小（`scale.rs`，#262）是 egui 在显示器自身缩放之上的缩放系数：每个窗口以点为单位布局，因此会按该倍数放大打开；大于屏幕的窗口会滚动。

查看 → 字体（`theme.rs`，#1489）是另一回事：界面文字绘制使用的字体文件（`settings.json` 中的 `interface_font`；除非另行选择，否则为系统自带的 Segoe UI）和 `interface_text_size`，即文字按主题大小的百分比绘制。`theme::font_size` 是尺寸的唯一来源，对 egui 的文本样式和自定义绘制的 Win32 控件（`winui::tahoma`）都一样；布局自身的测量不会改变，因此在窗口紧张时文字可能溢出，但不会有任何移动。在 Windows 上，DirectWrite 光栅化器（`win32::classic_text`）也会绘制所选文件，字体变化时会重建字形图集。

### 数据

下载列表和设置会原子地保存到数据文件夹（`downloads.json`）：Windows 上为 `%APPDATA%\chiefdownloadofficer\`，Linux 上为 `~/.local/share/chiefdownloadofficer`，macOS 上为 `~/Library/Application Support/chiefdownloadofficer`，便携副本旁的 `data` 文件夹，或 `CDO_DATA_DIR`（`cdo_ipc::data_dir`）。浏览器主机会读取同一个文件来获取捕获规则，因此选项中的更改会应用于下一个捕获的下载任务。

登录密钥（debrid 账户、站点登录和代理的密码）保存在系统的钥匙串中（`secrets.rs`，#44）：Windows 凭据管理器（`win32.rs`）、Linux 上的 Secret Service 或 macOS 钥匙串（`unix.rs`）。设置会在其位置保留一个 `keychain:<service>/<scope>/<key>` 引用，只有在钥匙串确认密钥后才会写入；没有钥匙串（或钥匙串已锁定且从未为 CDO 解锁）时，密钥像以前一样留在设置中。

下载任务的服务器位置（#140）是其连接的地址所在国家，在本电脑上的 `cdo-geo` 表中查找（`countries.rs` 用界面语言命名它）；发布任务会从当月数据重新构建该表（`tools/geo/build.py --release`）。

## 浏览器集成

```
page ──► extension ──native messaging──► cdo-nmhost ──ipc──► app
```

扩展会向主机询问要接管哪些文件类型，对照它们检查每个下载任务，并且只有在应用接受之后才取消浏览器的下载；否则浏览器会保留它，扩展会说明原因。

发送给主机的消息最大 1 MB（`cdo_ipc::MAX_MESSAGE`；主机拒绝更大的消息，浏览器也允许主机最多返回这么多）。超过此限制的页面链接会分成多部分，每部分按浏览器写入时的最宽形式计量（`background.js` 中的 `wireSize`），并携带页面的来源和 Cookie 及其位置（`cdo_ipc::LinksPart`）；主机在每部分到达时交出它，应用会保存它们（`linkparts.rs`）直到最后一部分到达，然后以完整列表打开链接抓取器。

工具栏按钮的弹出窗口会列出 CDO 最新的下载任务（#1496）。它打开期间，`background.js` 保持一个到主机的原生端口（`connectNative`：一个辅助进程，而不是每个问题一个），并每秒询问 `{"recent": …}`；主机会询问正在运行的应用（`cdo_ipc::RecentAsk`），应用用 `cdo_ipc::api::RecentAnswer` 回答：符合搜索和筛选条件的最新下载任务、每个筛选器的数量，以及弹出窗口缺少的文件类型的系统图标（`fileicons.rs`，PNG `data:` 地址，每种类型每个大小一次），全部在 512 KB 以内。弹出窗口的按钮发送 `{"downloadAct": …}`（`cdo_ipc::RecentAct`）：应用打开文件或其文件夹，把文件放到剪贴板或打开分享面板（`fileclip.rs`，各系统自己的调用在 `win32.rs` 和 `unix.rs` 中）。两个问题都不会启动应用。工具栏按钮的运行中下载数量来自同样的回答，在有下载运行时进行监视。当下载任务发送到另一个 CDO 时，列表来自其远程控制（`api/list`），在 `background.js` 中裁剪为相同的视图。

主机只服务 CDO 自己的扩展。其 ID 集中在一处，`cdo_ipc::extension`（`crates/ipc/src/extension.rs`）：解包副本的（`UNPACKED_ID`，来自清单的公钥）、Chrome 应用商店的（`STORE_ID`，用商店自己的密钥签名：`pack.ps1` 会在商店副本中去掉清单的密钥）、Firefox 附加组件的（`FIREFOX_ID`）及其 addons.mozilla.org 页面；Edge 和 Opera 商店的 ID 是占位符，在扩展上架那里之前绝不会被服务。主机用这些 ID 写入每个浏览器的清单，应用会先提供商店副本（添加到 Chrome、添加到 Firefox），然后才是解包副本。

## 远程控制

```
phone ──HTTPS (paired token)──► cdo-remote ──ipc::Sink──► app (answer, remote_add)
```

`--headless`（`headless.rs`，#157）在没有 eframe 的情况下运行同一个 `App`：循环在裸 `egui::Context` 上调用其 `tick`（`logic` 每帧运行的内容），由命令通道唤醒，绝不调用其 `ui`；命令的添加方式与远程控制添加命令相同（没有窗口）。`Dockerfile` 和 `docker/`（Compose、Unraid 模板）在服务器上运行它（[server.md](server.md)）。

服务器运行在应用的 Tokio 运行时上，每个本地网络地址一个监听器。每个请求都会检查（`Host`、`Origin`、令牌），转换为标记为 `remote` 的 `cdo_ipc::Command`（任何请求行都无法设置该字段），并通过与命令行相同的通道交给应用；应用在下一帧回答，就像回答自动化 API 一样。其页面内置于程序中（`crates/remote/web`），其文本来自应用的目录（`remote.rs`）。

## aria2 RPC

```
AriaNg, an add-on, a script ──JSON-RPC (token:<secret>)──► cdo-aria2 ──ipc::Sink──► app (aria2.rs)
```

为 aria2 编写的程序（#2171）像调用 aria2 一样调用 `/jsonrpc`（其手册中的 RPC 接口，而不是其代码）。`rpc.rs` 读取请求或批次，检查每次调用的密钥（`system.multicall` 中的每次调用也检查），读取每个方法的参数和 aria2 的选项（`options.rs`），并通过命令通道询问应用：按 GID 的 `Ask::List`（每个下载任务以 aria2 看到的形式，一个 `Snapshot`）、`Ask::Add`、`Ask::Act` 和 `Ask::Change`。应用根据自己的列表回答（`crates/app/src/aria2.rs`，`app` 的子模块）：添加会像远程控制那样经过 `push_item` 和 `start`，并把请求自己的设置放在 `Item::own` 中；种子通过与已配对设备相同的查找方式处理。下载任务的 GID 会随它保存（`Item::aria2`），或由其 id 生成。已移除下载任务的结果和正在查找的种子会保存在内存中，与 aria2 保存其结果一样。

`http.rs` 在读取每个请求之前检查：代次（重启、新密钥会关闭已打开的内容）、`Host`（远程控制的 `host_allowed`，防止 DNS 重绑定）、发送者（没有 `Origin`、扩展的或服务器自己的；其他站点的页面只有在用户允许页面时才允许，并且为其提供 CORS），以及密钥错误后调用者的节奏。WebSocket 以相同方式回答调用并传递通知：打开期间，服务器每秒请求列表（变化后立即请求），`notify.rs` 说明变化了什么。在测试和测试副本中它限制在 127.0.0.1，与远程控制一样（`cdo_remote::may_bind`）。

## 翻译

UI 显示的每个文本都经过 `crate::i18n`（craft-i18n 目录，`i18n/<locale>.tsv`）。`tools/i18n/extract.py` 从源码重建 `i18n/en.tsv`，为翻译者提供每个文本的注释（它是什么、在哪里显示、其占位符）。`tools/i18n/translate.py` 填充其他目录缺少的内容（标记为 `#, machine` 的行），遵循每种语言的风格指南（`i18n/style/`）和术语表；经过人工审核的行绝不会被替换，CI（`reviewed_guard.py`）会让删除此类行的更改失败。目录会构建进程序，每种语言单独压缩（`crates/app/build.rs`）；CDO 只解包界面语言，选择其他语言时再解包另一种（`i18n.rs`）。网站有自己的目录（`i18n/site/`、`tools/website/translate_site.py`）。

## 图片

帮助页面的图片（`docs/images/help/`）来自一个列表 `tools/shots/shots.toml`：`tools/shots/make.py` 在测试实例中通过 CDO 自己的 `/show <window>` 命令行在屏幕外打开每个窗口，根据窗口的无障碍树裁剪并注释，并写出无损 WebP；`make.py check`（CI）保持列表、页面和文件同步。发布的图片在 GitHub 的 Windows 运行器上生成（`docs-shots.yml`）。

## 贡献者

`tools/contributors.py` 从 GitHub 的公开 API 读取谁创建了拉取请求和问题以及谁发表了评论（维护者、Claude 和机器人除外），用于每个感谢他们的地方：网站主页、`/contributors.html` 和新闻页面上的每个版本（`build.py`，每次构建时）、每个版本的说明（`release.yml`，自上一个版本以来活跃的人）以及 README（每次准备发布时运行 `python tools/contributors.py readme`：其圆形照片提交在 `art/contributors/` 中，因为 GitHub 无法在 README 中把图片变圆）。

## 测试与基准

`cargo test` 运行单元测试以及针对 `cdo-labserver` 的端到端下载，带有注入的故障（缓慢、断开和被拒绝的连接、没有范围的服务器、变化的文件）。`tools/bench` 运行发布的比较速度；其原始数据在 `docs/bench/` 中。
