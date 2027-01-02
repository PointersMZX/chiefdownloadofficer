# 命令行与自动化

[← 返回文档目录](README.md)

CDO 可在三种方式下不使用窗口运行：

- **应用自身的命令行**，与 IDM 的开关相同：从脚本、批处理文件或其他程序将下载交给正在运行的应用。
- **`chiefdownloadofficer-cli`**，独立的命令行工具：在终端中下载文件、视频和种子，显示进度，无需应用。
- **自动化 API**：其他程序列出正在运行的应用的下载（JSON 格式），并通过受令牌保护的本地通道暂停、启动、移除或删除它们。AI 助手通过 CDO 的 MCP 服务器使用它：见 [AI 助手](ai-assistants.md)。
- **aria2 的 RPC**：为 aria2 制作的程序（AriaNg、浏览器扩展、NAS 工具、脚本）使用 aria2 自己的 JSON-RPC 调用将下载发送给 CDO：见 [将 CDO 用作 aria2 RPC 服务器](aria2-rpc.md)。

要在家庭服务器或 NAS 上无窗口运行整个应用，见 [在服务器上运行 CDO](server.md)（`chiefdownloadofficer --headless`）；要从手机控制它，见 [从手机控制 CDO](remote-control.md)。

示例使用 Windows 的路径；在 macOS 和 Linux 上，程序名称相同，但不带 `.exe`。

## 应用的命令行 {#the-apps-command-line}

```
chiefdownloadofficer.exe /d URL [/p folder] [/f name] [/a] [/n] [/s]
```

| 开关 | 作用 |
|---|---|
| `/d URL` | 要下载的地址。 |
| `/p folder` | 保存到此文件夹（否则使用 **选项 → 保存到** 中该类别的文件夹）。 |
| `/f name` | 以此名称保存。 |
| `/a` | 添加到主下载队列但不启动。 |
| `/n` | 静默：不显示 **下载文件信息** 窗口，立即开始下载（配合 `/a` 时加入队列）。 |
| `/s` | 启动主下载队列。 |
| `/exit` | 保存并关闭正在运行的应用（安装程序在升级前使用）。 |
| `/startup` | 在通知区域启动，窗口隐藏：登录时 **开机时运行 Chief Download Officer** 以此方式启动 CDO。在没有通知区域显示 CDO 图标的环境（某些 Linux 桌面）中，CDO 以最小化方式启动。正在运行的 CDO 保持不变。 |
| *`.torrent` 文件或 `magnet:` 链接* | 在 **添加种子** 中打开（Windows 在 CDO 打开种子时传入的内容）。 |

开关可以以 `/` 或 `-` 开头，不区分大小写。如果 CDO 正在运行，命令会交给它；否则 CDO 会启动并执行命令。例如：

```
chiefdownloadofficer.exe /d https://example.com/files/report.pdf /p D:\Reports /n
chiefdownloadofficer.exe /d https://example.com/big.iso /a
chiefdownloadofficer.exe /s
```

### 检查 CDO 能否在此运行 {#check-that-cdo-can-run-here}

```
chiefdownloadofficer.exe --self-check
```

检查 CDO 在这台计算机上运行所需的组件，不打开窗口，也不读取或写入 CDO 的数据文件夹；安装程序将其作为最后一步运行。它会为程序输出一行，然后为每项检查输出一行文字，并以一个代码结束：

```
cdo-self-check/1 code=0 missing= runtime=ok libraries=skipped renderer=ok helpers=skipped
```

| 代码 | 含义 |
|---|---|
| `0` | CDO 所需的一切都在。 |
| `10` | `runtime`：缺少 Microsoft 的 Visual C++ 运行时（Windows）。 |
| `11` | `libraries`：缺少 CDO 窗口所需的库（Linux；错误输出中的行会指明是哪个）。 |
| `12` | `renderer`：CDO 找不到绘制窗口的方式（Windows：Direct3D 12，在显卡上或 Microsoft 的软件渲染器上）。 |
| `13` | `helpers`：CDO 的辅助程序文件夹无法使用。仅在 CDO 启动时检查（它会在自己的窗口中说明），因此 `--self-check` 总是显示 `skipped`。 |
| `20` | 某项检查未能在时限内完成；不知道缺少什么。 |

缺少多项时，代码按此顺序取第一项的代码，而行中会全部列出（`missing=runtime,renderer`）。每项检查显示 `ok`、`missing`、`unknown` 或 `skipped`（不需要，或该系统上无法检查）。完全无法启动的程序无法应答：Windows 随后会以自己的代码结束它，例如 `0xC0000135`（找不到库）或 `0xC000007B`（库不正确），安装程序将其视为缺少运行时。

CDO 的窗口是窗口化程序：在 PowerShell 中，`.\chiefdownloadofficer.exe --self-check | Out-Host; $LASTEXITCODE` 会等待它并显示代码。用于测试时，`CDO_SELF_CHECK_TEST=renderer`（上述任意名称，逗号分隔）会让这些检查报告缺失，`CDO_SELF_CHECK_TEST=cannot-start` 会让程序像 Windows 加载器结束无法启动的程序那样结束；只有 `--self-check` 会读取它。

## chiefdownloadofficer-cli

它随 CDO 的每个下载一同提供，位于应用旁边（安装程序将其放入 CDO 的文件夹）。它独立工作：除 `status` 和 `api` 外，无需应用运行。

其下载的出口与应用相同：经由 **选项 → 代理/SOCKS**（不使用代理、**使用系统设置**（Windows 上为 Windows 自身的设置；其他平台上还包括 `HTTPS_PROXY` / `HTTP_PROXY` / `ALL_PROXY` 变量）以及系统的自动配置脚本、在命令启动前获取的自动配置脚本，或带登录信息的手动代理）及其 **网络适配器**，并使用 **选项 → 连接** 中的 DNS。这涵盖 `get`、`resume`、视频、播放列表和图库命令（yt-dlp 和 gallery-dl 也一样）、`install-*` 命令，以及在种子设置中开启 **使用代理** 时的种子。对于单次运行，`--proxy` 代替选项中的代理：`none`（直连，yt-dlp 和 gallery-dl 也一样，无论系统代理如何）、`system`，或代理地址 `http://127.0.0.1:7890`、`https://…`、`socks5://…`、`socks5h://…`（由代理解析站点名称）、`socks4://…`、`socks4a://…`。密码绝不会在命令行上提供，因为其他程序可以读到它：在地址中写入用户名（`socks5://ann@127.0.0.1:1080`），并将密码放入 `CDO_PROXY_PASSWORD` 环境变量。`get` 和 `resume` 还有 `--dns` 和 `--adapter`，`video-get` 和 `gallery-get` 有 `--adapter`（`any` 表示不使用），用于相同的目的。

| 命令 | 作用 |
|---|---|
| `get URL [-o folder\|file] [-c connections] [-H "Header: value"]... [-r referer] [--user-agent agent] [--cookie cookie] [--checksum hash] [--dns choice] [--adapter name] [--proxy proxy] [--mirror URL]...` | 下载一个文件，最多 8 个连接（`-c`，1 到 128），并显示进度。`Ctrl+C` 暂停；`resume` 继续。`-r` 设置引用页面地址（Referer 标头），`--user-agent` 设置请求的 User-Agent（此时只发送该值；不指定时，CDO 以默认浏览器身份请求，若站点的机器人检查拒绝该身份且以浏览器方式连接也被拒绝，则会再以自己的名义尝试一次），`--cookie` 设置 Cookie 标头（命令行上的 Cookie 会进入 shell 历史；用 `-` 从标准输入读取）。`--checksum` 校验完成的文件：十六进制 MD5、SHA-1、SHA-256、SHA-512 或 CRC32，可带名称（`sha256:…`）；不匹配的文件会失败。不指定时，会校验服务器发送的校验和，不匹配的文件会保留并输出一行 `warning:`（见 [验证校验和](download-list.md#verify-checksum)）。`--dns` 选择 DNS 而不是选项中的：`system`；服务及其询问方式 `cloudflare-https`、`quad9-tls`、`google-plain`、`adguard-https`、`nextdns-tls`；DNS 服务器地址 `9.9.9.9,149.112.112.112`；或 DNS-over-HTTPS 地址。它绝不会回退到系统的 DNS。`--adapter` 让所有连接通过一个网络适配器而不是选项中的（`any` 表示不使用），按名称（`Ethernet`、`wg0`）或其地址指定；未连接时不发送任何内容，下载失败。`--proxy` 在此次运行中代替选项中的代理（见上文）。`--mirror` 提供同一文件的其他地址（数量不限）：一旦确认是同一文件，分块也会来自它，它不会获得下载的 Cookie、Referer 或标头，失败的镜像会被丢弃而下载继续（[镜像](connections-and-speed.md#mirrors)）；以 `Mirror` 开头的行会说明每个镜像的作用，结束时 `get` 会说明各镜像提供了多少。应用的 [站点规则](connections-and-speed.md#site-rules) 也适用于该地址（其标头、User-Agent、类浏览器连接、连接数和代理），在命令行未提供相同设置时生效：`--proxy` 排在每条规则的代理之前。文件托管站中由 debrid 账户（**选项 → 账户**）支持的链接会经由该账户，与应用中相同，`get` 会输出 `through Real-Debrid`；`--direct` 直接下载该地址（[Debrid 服务账户](debrid.md)）。 |
| `resume file.mdm.json [-c connections] [-H ...] [-r referer] [--user-agent agent] [--cookie cookie] [--checksum hash] [--dns choice] [--adapter name] [--proxy proxy] [--direct]` | 从旁边的 `.mdm.json` 文件继续暂停或中断的下载。`-r`、`--user-agent` 和 `--cookie` 设置额外标头（`-` 从标准输入读取 Cookie）。`--checksum` 为此次运行校验完成的文件。`--dns`、`--adapter` 和 `--proxy` 设置连接的 DNS、网络适配器和代理，与 `get` 相同，应用的站点规则也如 `get` 一样适用。经由 debrid 账户时与 `get` 相同：旧链接过期时服务会给出新链接；`--direct` 直接从该地址继续。 |
| `install-gallery-dl` | 安装或更新 gallery-dl，用于图片库：其校验和列表与作者的签名密钥核对，程序与该列表核对（Windows 和 Linux x86-64；其他平台自行安装）。 |
| `gallery-get URL [-o folder] [--limit N] [--adapter name]` | 将图片库的图片（Wikimedia Commons 分类、Flickr 相册……）下载到 `-o` 下以图片库命名的文件夹；`--limit` 最多获取指定数量，即站点列出的前若干个。再次运行时只获取新增的。CDO 自己的下载器会获取 gallery-dl 列出的图片，每次 4 张。`--adapter` 将连接（CDO 的和 gallery-dl 的）通过一个网络适配器，与 `get` 相同。 |
| `video-info URL` | 页面中的视频（YouTube、Vimeo……），以及可选的画质。 |
| `playlist-info URL [--from N] [--count N]` | 播放列表或频道的视频，每个一行，按列出顺序：其序号、时长、标题和地址。然后是列出的数量，以及 yt-dlp 给出的最后一条警告（列表不完整时会说明原因：yt-dlp 放弃了站点的下一页）。 |
| `playlist-get URL [-f selector] [-o folder] [-c pieces] [--split-chapters] [--subs langs] [--auto-subs] [--embed-subs] [--container mp4\|mkv] [--from N] [--count N] [--name-template T]` | 依次下载播放列表或频道的视频，保存到 `-o` 下以列表命名的文件夹。`-f` 为所有视频指定同一画质，与 `video-get` 相同（默认各视频的最佳画质；`bv*[height<=720]+ba/b[height<=720]` = 最高 720p；`bv[vcodec^=avc]+ba[acodec^=mp4a]/b[vcodec^=avc][acodec^=mp4a]` = 最兼容，H.264 加 AAC；`ba` = 原始声音；`mp3:320`、`opus:`、`flac:` 与 `video-get` 相同）。`-c`、`--split-chapters`、`--subs`、`--auto-subs`、`--embed-subs` 和 `--container` 与 `video-get` 相同，对每个视频生效（没有所请求语言的视频会不保存字幕；纯音频没有字幕）。`--name-template "{number} - {title}"` 按模板为每个视频命名，与窗口中的 **文件名** 相同（[播放列表的文件名](video.md#playlist-file-names)）；默认使用其标题。 |
| `video-get URL [-f selector \| -q height\|compatible] [-o folder] [-c pieces] [--subs langs] [--auto-subs] [--embed-subs] [--split-chapters] [--container mp4\|mkv] [--adapter name]` | 下载视频。未指定 `-f` 或 `-q` 时，使用最佳画质，即下载视频窗口的初始选择：有 ffmpeg 时为最佳画面与最佳声音合并（画面和声音分开的站点，如 Bilibili，需要 ffmpeg 才能下载视频），否则为同时包含两者的最佳文件。`-q 1080`（或 `720p`）选择该高度，或页面提供的最近且更低的高度（否则为最近的更高高度），并说明。`-q compatible` 选择最兼容的画质，与窗口的 **最兼容（H.264 + AAC）** 相同：最佳 H.264 画面配 AAC 声音，MP4 可在任何编辑器、电视和手机上播放；没有的页面会说明（不做转换）。`-f` 使用 `video-info` 中画质的选择器（`b` = 最佳单文件；`ba` = 站点提供的纯音频，不转换；`mp3:320`、`mp3:256`、`mp3:192` 或 `mp3:128` = 该比特率的 MP3 音频，`mp3:0` 为最佳可变比特率；`opus:` = Opus；`flac:` = FLAC，无损但不会优于站点的声音；转换需要 ffmpeg；`subs:` = 仅字幕，即 `--subs` 指定的字幕，不含视频，与窗口的 **仅字幕** 相同）。`-c`：CDO 自己的下载器以此连接数获取 yt-dlp 找到的每个流（默认 8，1 到 128），分片的流（HLS、DASH）同时下载此数量的分片。`--subs` 在旁边保存字幕：`video-info` 中的语言代码（`en,fr`），或 `all` 表示上传者提供的全部；`--auto-subs` 改用站点的自动字幕；`--embed-subs` 将其嵌入视频（需要 ffmpeg，MP4 或 MKV）。有 ffmpeg 时，视频的章节也会写入文件，与下载视频的 **嵌入章节** 相同。`--split-chapters` 将视频拆分为编号的章节文件，不重新编码，放在主视频旁边。`--container mkv` 将视频保存为 MKV，与窗口中的文件类型相同：每个流原样复制进去，保留其音轨和字幕轨，不重新编码（需要 ffmpeg；没有时命令会停止并说明）；`mp4` 为默认，与之前相同。纯音频和仅字幕保留各自的文件。`--adapter` 将下载的连接以及 yt-dlp 的（和 ffmpeg 的）通过一个网络适配器，与 `get` 相同；未连接时不会开始。页面的格式都不匹配时，错误会列出其提供的格式，与 `video-info` 相同。 |
| `update-helpers` | 立即检查 CDO 自己的辅助程序（yt-dlp、ffmpeg、gallery-dl、Node.js）是否有新版本，安装它们（每个都按其首次安装的方式校验），并输出其版本。正在被下载使用的辅助程序会在该下载结束后切换到新版本。在帮助程序中自行选择的程序以及系统的程序由你自行更新。 |
| `install-ytdlp`, `install-ffmpeg`, `install-js-runtime` | 安装或更新视频所需的辅助程序：yt-dlp（用其签名密钥校验）、ffmpeg（CDO 自己的精简版本，适用于 x64、ARM64 和 32 位 Windows，以及 x64 和 ARM64 的 Linux 和 macOS，名称在 CDO 已签名的已校验构建列表中；在 Windows 上，会先放置 CDO 的安装程序或 zip 自带的副本，无需下载；在 Flatpak 中 CDO 使用其运行时的版本）以及 CDO 自己的 JavaScript 运行时，yt-dlp 需要它来获取 YouTube 的画质：Node.js 最新的 LTS 版本（其校验和列表用 Node.js 发布者的密钥校验；Windows、Linux 和 macOS）。计算机上已有的运行时，或在帮助程序中选择的运行时，仍会优先使用，命令会说明。其旧名称 `install-deno` 效果相同。 |
| `torrent-info SOURCE` | 种子的名称、文件（编号）和大小；`SOURCE` 是磁力链接或 `.torrent` 文件。 |
| `torrent-get SOURCE [-o folder] [--files 0,2] [--use-existing]` | 下载种子，或只下载其中部分文件。如果部分文件已在文件夹中，会停止并列出它们；`--use-existing` 则使用它们（匹配的保留，其余下载）。在种子设置中开启 **将此公共列表中的 Tracker 添加到公共种子** 时，公开种子也会获得该列表的跟踪器，与应用中相同。在种子设置的 **自己的跟踪器...** 窗口中列出的跟踪器也会以相同方式添加到新的公开种子。 |
| `torrent-create PATH -o file.torrent` | 创建文件或文件夹的 `.torrent`，文件夹的文件按名称列出（节点通过 DHT 找到它）。 |
| `status [--id N] [-s status] [--search text] [-c category] [-q queue] [-l limit]` (or `list`) | 正在运行的应用的下载，JSON 格式，带有其 id（自动化 API 必须开启）。可选参数按 id、状态、搜索字符串、类别或队列过滤，或限制数量。 |
| `pause ID...`, `start ID...` | 在正在运行的应用中暂停正在下载的，或启动（续传）已停止、排队或失败的下载。 |
| `remove ID...`, `delete ID...` | 从正在运行的应用的列表中移除下载：`remove` 保留文件，`delete` 也删除文件。正在下载的会先暂停（`pause`）。 |
| `add URL [-o folder] [-f name] [-c category] [-q queue] [--checksum hash] [-r referer] [--user-agent agent] [--cookie cookie] [--private] [-l] [-s]` | 将下载交给正在运行的应用。`-o` 设置文件夹，`-f` 设置文件名，`-c` 设置类别，`-q` 设置队列，`--checksum` 设置所需的哈希，`-r` 设置引用页面地址（Referer 标头），`--user-agent` 设置请求的 User-Agent，`--cookie` 设置 Cookie 标头（命令行上的 Cookie 会进入 shell 历史；用 `-` 从标准输入读取），`--private` 将其标记为隐私窗口的下载（与普通窗口的下载分开保留，仅在 **选项 → 常规 → 将隐私窗口下载保留在列表中** 开启时保存到列表，默认开启），`-l` 将其加入队列但不启动，`-s` 跳过下载文件信息对话框。成功时输出 `{"id": N}`。 |
| `start-queue [name] [-q name]`, `stop-queue [name] [-q name]` | 在正在运行的应用中启动或停止下载队列（自动化 API）。省略时启动或停止主队列。 |
| `pair` | 显示新代码，用于将手机或远程浏览器与正在运行的应用的远程控制配对：其网址、配对码和二维码。 |
| `devices`, `pair-with ADDRESS CODE`, `send DEVICE [ID...] [--url URL]`, `unpair DEVICE` | 发送到设备（自动化 API）：正在运行的应用发送到的 CDO，以及网络上找到的 CDO；用其显示的代码与另一个 CDO 的远程控制配对；发送列表中的下载（已完成的发送其文件）或一个地址；在双方取消配对。见 [将下载发送到手机或其他计算机](remote-control.md#send-downloads-to-a-phone-or-another-computer)。 |
| `api on`, `api off` | 开启或关闭正在运行的应用的自动化 API。 |

`chiefdownloadofficer-cli help <command>` 显示每个选项。失败的命令（应用未运行、应答错误、下载中断）以代码 1 退出。例如：

```
chiefdownloadofficer-cli get https://example.com/big.iso -o D:\Downloads -c 16 --checksum sha256:9f86d0…
chiefdownloadofficer-cli video-get "https://www.youtube.com/watch?v=aqz-KE-bpKQ" -q 720
chiefdownloadofficer-cli torrent-get "magnet:?xt=urn:btih:…" --files 0
```

### 供脚本和程序使用的 JSON

使用 `--json`（放在命令之前或之后）时，每个命令输出 JSON 而不是文本，每行一个对象，供脚本和 AI 代理读取：

| 命令 | 输出 |
|---|---|
| `get`, `resume` | 下载经由 debrid 账户时先输出 `{"event": "through", "service"}`，然后每半秒输出一行 `{"event": "progress", "downloaded", "size", "speed", "connections", "segments"}`，最后输出 `{"event": "done", "path", "size", "seconds"}`（文件与服务器发送的校验和不匹配而被保留时带 `"warning"`；服务器从未说明文件大小、再次询问也没有时带 `"size_unchecked"`，此时无法检查是否全部到达）；使用 `--mirror` 时，在检查、使用或丢弃镜像时输出 `{"event": "mirror", "text"}` 行，并在 `done` 之前输出 `{"event": "sources", "own", "mirrors": [{"url", "bytes", "state"}]}`；`Ctrl+C` 后输出 `{"event": "paused", "state"}`（`state` 即 `resume` 接受的文件）。 |
| `video-get` | 未指定 `-f` 时先输出 `{"event": "quality", "label", "format", "height", "asked", "nearest"}`：所选画质，`asked` 为 `-q` 的高度（`-q compatible` 时为 `"compatible"`，否则为 `null`），`nearest` 表示该高度未被提供。然后输出 `{"event": "progress", "downloaded", "size", "speed"}` 行，`{"event": "note", "text"}` 表示下载日志的内容（服务器未提供某画质，改用最近的较低画质），最后输出 `{"event": "done", "path", "subtitles", "subtitle_problems"}`：旁边保存的字幕文件，以及站点拒绝的语言（`{"code", "name", "reason", "beside"}`；`beside`：它们在第二次尝试时获取，位于视频旁边而不是其中）。 |
| `torrent-get` | `{"event": "progress", "phase", "downloaded", "size", "speed", "peers", "peers_seen"}` 行，然后 `{"event": "done", "path", "size"}`，或使用 `--seconds` 时 `{"event": "stopped", "downloaded", "seconds"}`。 |
| `video-info` | `{"title", "choices": [{"label", "format", "size", "approx", "height", "fps", "codec", "range"}], "subtitles": [{"code", "name", "automatic"}], "declared"}`；`declared` 是页面声称关于的视频的地址（当查询的是该视频而不是其 HTML 中的第一个播放器时，适用于 yt-dlp 没有自身读取器的站点），否则为 `null`；选项的 `format` 是 `video-get -f` 接受的内容（正是据此计算大小的格式，如 `401+251`，这些不存在时取相同编解码器和高度的最近格式，再取任意编解码器），`approx` 表示其 `size` 是估计值，`codec` 为 `AV1`、`VP9`、`H.264`…，`range` 为 `HDR`（或与 HDR 选项并列的 `SDR`）；字幕的 `code` 是 `--subs` 接受的内容。 |
| `torrent-info` | `{"name", "info_hash", "size", "files": [{"index", "size", "path"}]}`。 |
| `torrent-create` | `{"info_hash", "path"}`。 |
| `install-ytdlp`, `install-ffmpeg`, `install-js-runtime` | `{"tool", "version", "path"}`；`install-js-runtime` 还会添加 `used`，即 yt-dlp 使用的运行时（`{"runtime", "version", "path"}`）。 |
| `update-helpers` | 每个辅助程序一行 `{"tool", "status", "version"}`；`status` 为 `up-to-date`、`updated`、`ready`（在其下载结束后使用）、`skipped`（从最新版本回退）、`not-ours`、`busy` 或 `failed`（带 `error`）。 |
| `status`, `pause`, `start`, `remove`, `delete`, `start-queue`, `stop-queue`, `add`, `pair`, `devices`, `pair-with`, `send`, `unpair`, `api` | 应用的应答，本身即为 JSON（见下文）。 |

大小以字节为单位（未知时为 `null`），速度以字节每秒为单位。失败时输出 `{"error": "…"}` 并以代码 1 退出；`video-get` 找不到页面中可下载的格式时，错误会附带 `"choices"`（与 `video-info` 相同）和 `"formats"`（yt-dlp 自己的：`{"id", "ext", "height", "video", "audio"}`）。例如：

```
chiefdownloadofficer-cli --json get https://example.com/big.iso -o D:\Downloads
{"event":"progress","downloaded":4194304,"size":1073741824,"speed":52428800,"connections":8,"segments":8}
…
{"event":"done","path":"D:\\Downloads\\big.iso","size":1073741824,"seconds":20.4}
```

## 自动化 API {#the-automation-api}

其他程序可以询问正在运行的应用正在下载什么，并暂停、启动、移除或删除下载。该 API **默认关闭**；用 `chiefdownloadofficer-cli api on` 开启（用 `api off` 关闭）。

### 程序如何与 CDO 通信

1. 运行时，CDO 在 `127.0.0.1`（仅本机）的一个端口上侦听，并将端口和密钥令牌写入数据文件夹中的 `ipc.json`：
   - Windows：`%APPDATA%\chiefdownloadofficer\ipc.json`
   - macOS：`~/Library/Application Support/chiefdownloadofficer/ipc.json`
   - Linux：`~/.local/share/chiefdownloadofficer/ipc.json`
   - [便携版](portable.md)：程序旁的 `data\ipc.json`。

   令牌在每次启动时都会变化；只有能读取数据文件夹的程序（即本机的程序）才能使用它。
2. 连接到该端口并发送一行 JSON：令牌和命令的字段，例如 `{"token": "<token>", "query": "list"}`。
3. CDO 以一行应答：命令返回 `ok`，问题返回 JSON 对象。

### 它理解的内容

| 字段（`token` 之外） | 应答 |
|---|---|
| `{"query": "list"}` | 每个下载和总速度：`{"downloads": [{"id", "file", "url", "path", "status", "size", "downloaded", "speed", "added", "category", "error"}], "speed": bytes per second, "queues": [{"name", "running", "ids"}], "categories": [{"key", "name"}], "free": bytes}`。`status` 为 `Queued`、`Downloading`、`Stopped`、`Complete` 或 `Error`；`size` 在未知时为 `null`；`error`（失败原因）仅对处于 `Error` 的下载存在；`category` 是类别的 `key`；`free` 是下载位置所在磁盘的可用空间（未知时为 `null`）。仅在 API 开启时可用。 |
| `{"action": "pause", "ids": [3, 4]}` | 按 id 操作下载：`"pause"`、`"start"`、`"remove"`（保留文件）或 `"delete"`（也删除文件）。应答 `{"done": [3], "skipped": [{"id": 4, "why": "not running"}]}`；正在下载的必须先暂停才能移除或删除。对正在做种的已完成种子使用 `"pause"` 会停止其做种，与 **停止** 相同。仅在 API 开启时可用。 |
| `{"action": "start_queue", "queue": "Main download queue"}` | 启动（或用 `"stop_queue"` 停止）该名称的队列（名称来自列表的 `queues`；默认为主下载队列）。应答 `{"done": [], "skipped": []}`，或 `{"error": …, "code": "unknown-queue"}`。仅在 API 开启时可用。 |
| `{"api": true}` / `{"api": false}` | 开启或关闭 API：`{"api": true}`。 |
| `{"url": "https://…", "dir": "D:\\Files", "name": "a.zip", "silent": true}` | 添加下载，与命令行的 `/d /p /f /n` 相同（`"later": true` 相当于 `/a`）；返回 `ok`。`"category"`（列表 `categories` 中的 key）将其放入该类别的文件夹，而不是其类型对应的文件夹；`"queue"`（队列名称）与 `"later"` 一起时为其等待的队列。API 关闭时也可用，与命令行相同。 |
| `{"start_queue": true}` | 启动主下载队列；返回 `ok`。 |

未知的问题或操作会应答 `{"error": "…"}`，API 关闭时的问题也一样（此时带 `"code": "api-off"`，供程序检查：错误文本可能变化）。令牌错误时会应答 `denied`。当 CDO 已同时处理到上限的请求数时，会应答 `busy`：未执行任何操作，稍后可再次发送该行。

命令（应答 `ok`）可以携带自定义的 `"id"`：字母、数字和 `-`，最多 64 个，每个命令各不相同。如果应答没有返回（连接关闭，或等待超时），用相同的 `id` 再次发送同一行：无论有多少行到达，CDO 只执行一次，并对每一行应答 `ok`。没有 `id` 时，每行都是新命令。程序的第二次启动（`chiefdownloadofficer.exe /d …`、`/exit`）会自动这样做。

每个请求和应答都在 JSON Schema 中逐字段描述：[automation-api.schema.json](../automation-api.schema.json)（也位于 `https://chiefdownloadofficer.com/automation-api.schema.json`）。它由应用应答所依据的代码生成，因此始终保持准确；程序可用它检查发送和读取的内容，或据此生成类型。

### 示例

PowerShell（Windows）：

```powershell
$ep = Get-Content "$env:APPDATA\chiefdownloadofficer\ipc.json" | ConvertFrom-Json
$client = New-Object Net.Sockets.TcpClient("127.0.0.1", $ep.port)
$stream = $client.GetStream()
$writer = New-Object IO.StreamWriter($stream); $reader = New-Object IO.StreamReader($stream)
$writer.WriteLine((@{ token = $ep.token; query = "list" } | ConvertTo-Json -Compress))
$writer.Flush()
$reader.ReadLine() | ConvertFrom-Json | Select-Object -ExpandProperty downloads | Format-Table file, status, downloaded, size
$client.Close()
```

Python：

```python
import json, os, socket

ipc = os.path.join(os.environ["APPDATA"], "chiefdownloadofficer", "ipc.json")  # see above elsewhere
ep = json.load(open(ipc))
with socket.create_connection(("127.0.0.1", ep["port"])) as s:
    s.sendall((json.dumps({"token": ep["token"], "query": "list"}) + "\n").encode())
    answer = json.loads(s.makefile().readline())
for d in answer["downloads"]:
    print(d["file"], d["status"], d["downloaded"], d["size"])
```

要改为添加下载，发送 `{"token": "…", "url": "https://example.com/a.zip", "silent": true}`。
