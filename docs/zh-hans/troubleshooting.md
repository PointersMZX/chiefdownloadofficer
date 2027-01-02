# 故障排除

[← 返回文档目录](README.md)

## 先查看发生了什么

每个下载都会保留其近期事件的日志：重试、重定向、服务器的响应和错误。

- 将鼠标悬停在列表中该下载的 **状态** 上可查看。
- 或打开其进度窗口（双击未完成的下载）。连接表会显示每个连接正在做什么，失败时还会显示 **正在重试** 及原因。
- **文件属性**（**Alt+Enter**）会显示 **上次尝试** 及其 **结果**。

## 下载显示“错误” {#a-download-says-error}

1. 查看原因（将鼠标悬停在 **状态** 上）。[下载错误是什么意思？](guide-download-error-messages.md)解释了常见的错误：403 Forbidden、404 Not Found、链接过期、服务器繁忙、驱动器不存在。
2. 选中该下载并单击 **续传**。许多错误只是服务器或连接暂时出了问题。
3. 如果链接已过期（对于需要登录的站点或含有时效的链接很常见），请获取新链接：右键单击 → **刷新下载地址**，然后在浏览器中重新开始下载，CDO 会把新地址交给等待中的下载并继续（Rapidgator 下载会自行等待：只需在浏览器中重新开始即可）。参见[续传中断的下载](guide-resume-broken-download.md)。
4. 如果显示 **文件已在服务器上更改**，说明文件已不是 CDO 开始时的那个。右键单击 → **重新下载** 从头开始。
5. 如果显示 **Google Drive 现在无法提供此文件**，说明已达到 Drive 对该文件的下载限制。参见 [Google Drive 链接](adding-downloads.md#google-drive-links)。
6. 如果显示 **此站点仅允许浏览器通过**，说明站点的机器人检查（例如 Cloudflare 的检查）拒绝了 CDO。CDO 已经再试过一次：一次以浏览器的方式连接并使用浏览器在该站点的 Cookie，一次以自身名义（有些检查会放行声明自己身份的程序），但站点仍要求在浏览器中完成检查。单击链接时按住 **Alt**（Mac 上为 **Option**）：浏览器会在选项卡中打开它，在页面里完成站点的检查（“请稍候...”，有时是一个需要勾选的方框），并保留随后开始的下载。单击后的一分钟内，CDO 不会介入该下载。参见[浏览器集成](browser-integration.md#keys-to-force-or-prevent-capture)。
7. 如果显示 **站点发送的是网页而不是文件**，说明链接指向了站点自己的页面：文件托管商的倒计时、验证码、需要按下的 **下载** 按钮，或登录页面。CDO 绝不会把该页面保存为文件。在下载的进度窗口中单击 **在浏览器中打开**（或自行打开链接），在那里完成操作，当浏览器开始真正的下载时，CDO 的扩展会把它交给 CDO。没有扩展时，就让浏览器下载。

## CDO 无法连接，但浏览器可以 {#cant-connect}

当网页能正常打开而下载失败并显示 **无法连接到服务器**（或服务器没有响应）时，通常是本机上的某个程序在阻止 CDO——一个对它来说较新的程序。CDO 会自行判断原因，并在名为 **CDO 无法连接的原因** 的窗口中提示一次，给出针对该程序的步骤；失败下载的原因中也会简短说明。它只检查本机，不会向任何地方发送数据：

- **安全程序或防火墙阻止了 CDO。** 当系统本身拒绝 CDO 的连接时，CDO 可以确定；当服务器只是没有响应时，它会将过滤传出连接的安全程序列为可能的原因。它知道 Windows 上 Windows 安全中心、Avast、AVG、Kaspersky、ESET、Norton、Bitdefender 和 McAfee，macOS 上 Little Snitch 和 LuLu，以及 Linux 上 OpenSnitch 和 ufw 的步骤；其他程序则会提示在哪里查找。macOS 自带的防火墙只过滤传入连接，因此不会阻止 CDO。
- **Windows 防火墙规则阻止了 CDO。** 单击 **解除阻止**：在 Windows 请求许可后，CDO 只关闭阻止其自身程序的规则，不会改动其他规则（它们仍会列在 Windows Defender 防火墙 → 高级设置 → 出站规则中，但处于关闭状态）。**防火墙设置** 会打开 Windows 的 **允许应用通过防火墙** 页面。
- **代理没有响应**：**选项 → 代理/SOCKS** 中设置的代理，或系统代理。
- **选项 → 连接 → DNS** 中选择的 DNS 没有响应，而系统 DNS 有响应。
- **已连接 VPN** 且服务器停止响应：暂时关闭它，看看是否是原因。
- **安全连接失败**，因为杀毒软件读取 HTTPS 连接：将 CDO 添加到其网页或 HTTPS 扫描的例外中。

为了不让一个失效的服务器就归咎于杀毒软件，CDO 会等待第二个服务器也失败（或自身的更新检查失败）后才给出可能的原因；系统本身的拒绝则会立即指出。问题解决后，选中失败的下载并单击 **续传**。

## 下载显示“已损坏”

压缩包测试发现其中有些文件无法完整读出（[测试压缩包](link-grabber.md#testing-archives)）：将鼠标悬停在 **状态** 上可查看是哪些。

1. 右键单击 → **重新下载**（或 **损坏的压缩包** 窗口中的 **重新下载**）会从头重新下载。
2. ZIP 的损坏部分被 CDO 重新下载后仍然损坏，或 7z、RAR 在 **重新下载** 后再次损坏，则很可能服务器上的文件本身就损坏了：请向站点索取另一份副本。
3. 要手动再次测试，右键单击 → **测试压缩包**。

## 下载重新开始而不是续传

- 查看进度窗口中的 **续传能力**。**否** 表示服务器无法分块发送文件，因此 CDO 无法稍后继续。
- 有些服务器每次都会为同一文件报告新的日期。勾选 **选项 → 下载 → 续传时忽略文件修改时间的变化**。

## 下载速度慢

- 检查限速器是否已关闭：**下载 → 限速器 → 关闭**。还要查看 **下载 → 限速器 → 设置... → 将所有下载任务的总速度限制为**，即使限速器关闭，该项也会生效。
- 检查该下载进度窗口中的 **限速器** 选项卡。
- 检查 **选项 → 连接**。较低的 **默认最大连接数** 或针对该服务器的例外意味着连接更少。标记为 **（自动）** 的行是拒绝了更多连接的服务器；CDO 在那里无法做更多。
- 检查计划任务中的 **下载限制**。达到限制时，下载会等待并显示 **等待中：已达到下载限制（计划任务）**。

## 浏览器不把下载发送给 CDO {#the-browser-doesnt-send-downloads-to-cdo}

1. CDO 是否通过安装程序安装，并勾选了 **设置浏览器集成**？便携版无法接收浏览器下载。请再次运行安装程序以添加。
2. 扩展是否已加载并启用？在浏览器的扩展页面中查找 **Chief Download Officer**。在 Firefox 中，请从 addons.mozilla.org 安装：临时附加组件在重启后会消失。参见[浏览器集成](browser-integration.md)。
3. **选项 → 常规 → 使用高级浏览器集成** 是否开启，并且你的浏览器已在 **从以下浏览器捕获下载** 下勾选？
4. 文件类型是否在 **选项 → 文件类型** 中？只有列出的类型会被自动接管。右键菜单中的 **使用 Chief Download Officer 下载** 可以接管任何链接。
5. 站点是否在 **以下站点不自动开始下载** 中？

如果这些都无济于事，浏览器会保留下载，因此不会丢失任何内容。扩展的工具栏按钮会说明为什么无法连接 CDO；参见[浏览器和 CDO 没有连接](browser-help.md)。

## 计划任务没有启动队列 {#the-scheduler-didnt-start-the-queue}

- 到点时 CDO 必须正在运行。关闭窗口没问题（它会留在托盘中）；**任务 → 退出** 则不行。
- 设置时间后是否单击了 **应用**？
- **每日** 仅在勾选的日期启动。**仅运行一次，时间：** 仅在指定日期启动。
- 处于睡眠状态的计算机在唤醒前不会运行任何内容，除非队列勾选了 **唤醒计算机以运行此队列**（在 Windows 上需要电源计划中的 **允许唤醒计时器**；未开启时计划任务会提示）。参见[唤醒计算机以运行队列](queues-and-scheduler.md#wake-the-computer-to-run-a-queue)。

## 视频无法下载

参见[视频无法下载时](video.md#if-a-video-wont-download)。

## CDO 将内容保存到了其他文件夹 {#helpers-folder}

当 CDO 无法写入其预期的位置时，它不会直接报错停止。它会按顺序尝试一小串通常可写的位置，用实际的测试写入检查每一个，使用第一个可行的位置，并告诉内容去了哪里：

- **其帮助程序**（yt-dlp、ffmpeg 等，通常位于[其数据文件夹](#where-your-data-is)中的 `tools`）：用户自己的应用程序文件夹（Windows 上为 `%LOCALAPPDATA%\chiefdownloadofficer\tools`，然后是 `%APPDATA%`；Linux 上为 `~/.local/share/chiefdownloadofficer/tools`；Mac 上为 `~/Library/Application Support/chiefdownloadofficer/tools`），然后是系统的临时文件夹。CDO 会记住可行的文件夹并继续使用它。每次启动时都会先尝试自己的文件夹，一旦能再次写入就会恢复使用。
- **下载** 在尚未保存任何内容之前，如果其文件夹无法写入（没有权限、驱动器只读），会尝试 `Downloads\Chief Download Officer`，然后是 `Documents`。只有该下载会移动。提示窗口提供 **以后一直使用此文件夹**（该下载的类别从此保存到那里）、**更改...**（为此下载选择其他文件夹）和 **打开文件夹**。已不存在的驱动器或网络共享不算无法写入的文件夹：该下载会像以前一样等待它。
- **便携版** 的 `data` 文件夹只读时（写保护的 U 盘，或位于 Program Files 中的副本）：其列表和设置会保存到已安装版本的位置（`%APPDATA%\chiefdownloadofficer`），并且 CDO 在每次启动时都会提示，直到该文件夹可以再次写入。请将副本移到可写的文件夹，或关闭 U 盘的写保护。

日志每次都会记录哪个文件夹无法写入以及原因。

### 所有位置都不可用时

只有当帮助程序的所有位置都失败时，CDO 才会显示说明原因的窗口，其中有 **重新检查**、**打开文件夹** 和 **帮助**：

- **无法在那里保存文件：** 文件夹只读、属于其他用户，或其驱动器已满或不存在。请为用户授予写入权限（Windows：文件夹的 **属性 → 安全**；Linux 或 macOS：`chmod u+w`）或释放一些空间，然后选择 **重新检查**。
- **程序无法在那里运行（Linux、macOS）：** 该驱动器以 `noexec` 挂载。请去掉 `noexec` 重新挂载，或将 CDO 的数据文件夹放到其他驱动器上启动（`CDO_DATA_DIR=/path/to/folder`）。
- **CDO 找不到数据文件夹：** 系统没有指定程序数据的文件夹（用户文件夹缺失或不可写）。

**不再显示此信息** 会让该问题不再弹出窗口；CDO 仍会检查并把结果写入日志，如果文件夹恢复正常后又出问题，窗口会再次出现。

## 磁力链接需要很长时间 {#a-magnet-link-takes-a-long-time}

磁力链接必须先向其他对等节点获取种子的文件列表。这可能需要一两分钟，对等节点较少的种子则更久。如果约三分钟内无人响应，CDO 会放弃；请稍后再试，或者如果站点提供 `.torrent` 文件，就使用它。

## CDO 占用大量内存

任务管理器会显示几个数值，它们的含义各不相同：

- **内存**（在“进程”选项卡上）是 CDO 独自占用的内存，即其*专用工作集*。窗口打开且没有下载时约为 70 MB。
- **工作集**（在“详细信息”选项卡中添加该列）还包括与其他程序共享的内存。CDO 使用显卡绘制窗口，因此显卡驱动的内存也计入其中，总计约 120 MB。
- **提交大小** 是 CDO 预留的内存，无论是否正在使用。

关闭到通知区域后，CDO 会把内存归还给 Windows：**内存** 在几秒内降到 10 MB 以下，并在等待期间保持较低。下载、队列和计划任务照常运行。所有语言的列表（**查看 → 语言**）在打开时会加载每种文字所需的字体；关闭时 CDO 会释放它们。

## 文字太小或模糊 {#the-text-is-too-small-or-blurry}

CDO 沿用 Internet Download Manager 的紧凑尺寸。在大尺寸或高分辨率屏幕上，可选择 **查看 → 界面大小**（110 %、115 %、120 %、125 %、150 %、175 % 或 200 %），或在任意 CDO 窗口中按 **Ctrl +** 和 **Ctrl −**，与浏览器一样；**Ctrl 0** 恢复为 100 %。所有窗口立即跟随，CDO 下次启动时也使用该大小。它叠加在 Windows 自身的显示缩放（**设置 → 系统 → 显示 → 缩放**）之上。

如果只是文字太小，**查看 → 字体** 下的尺寸可单独放大（或缩小）界面文字：从主题尺寸的 75 % 到 150 %。窗口保持紧凑布局，因此不会有内容被挤出屏幕；文字只是在同一位置变大。**查看 → 字体** 还可以用你自己的字体文件（**选择字体文件...**，TrueType、OpenType 或字体集合文件）绘制所有窗口的文字，**系统字体** 则恢复为 Segoe UI（Windows）或计算机自带的字体。正在使用某个文件时，其名称会在菜单中显示为已勾选，因此总能知道当前启用的是哪个。两种选择都会保存供下次启动使用。如果所选文件被移动或删除，CDO 会使用系统字体绘制，直到选择其他字体。

在该大小下大于屏幕的窗口（例如 1366 × 768 屏幕上 200 % 的选项窗口）会按屏幕允许的最大尺寸打开，其余部分可滚动：使用滚动条、鼠标滚轮，或按 **Tab** 切换到下一个控件。

CDO 会告知 Windows 它按每个显示器自身的缩放绘制，因此 Windows 不会拉伸窗口导致模糊，并且 Windows 字体会按整像素网格对齐绘制。如果文字仍然模糊，请在[报告问题](https://github.com/PointersMZX/chiefdownloadofficer/issues)时告诉我们屏幕分辨率和 Windows 显示缩放。

## 窗口卡住或绘制错误 {#the-window-freezes-or-draws-wrongly}

在 Windows 上，CDO 使用 Direct3D 12 绘制窗口；在 Linux 和 macOS 上使用 OpenGL，或在选择时使用 Vulkan（Linux）或 Metal（macOS）。显卡驱动仍可能出问题：窗口停滞数秒、黑屏或空白、闪烁，或显示错误的颜色或色块。请尝试另一种方式：选择 **查看 → 绘制方式 → OpenGL**（或 **Direct3D**、**Vulkan**、**Metal**），然后退出 CDO（**任务 → 退出**）并重新启动。选择原来的方式也同样切回。

![查看 → 绘制方式已打开：OpenGL 和 Direct3D](../images/help/draw-with.webp)
*查看 → 绘制方式：另一种绘制方式。*

- 如果 Direct3D、Vulkan 或 Metal 无法在显卡上启动（没有驱动，某些虚拟机），或其第一个窗口没有在其自身的 10 秒内显示（CDO 加载列表和图标的时间不计入，无论计算机启动后有多慢），CDO 会改用 OpenGL 绘制，**查看 → 绘制方式** 会说明这一点及原因。再次选择它会在下次启动时重试。
- 在 Linux 上，Vulkan 需要显卡的 Vulkan 驱动：AMD 和 Intel 使用 Mesa 的（Ubuntu 和 Debian 上为 `mesa-vulkan-drivers`，Arch 上为 `vulkan-radeon` 或 `vulkan-intel`），NVIDIA 使用其自家驱动。
- 如果两者都无法启动，CDO 会使用软件渲染器绘制（Windows 上为 Microsoft 的，Linux 上为 Mesa 的），这样窗口仍能打开（远程桌面、没有显卡驱动的虚拟机）。它可以工作，但窗口变化时会让处理器更忙。
- **选择软件绘制。** 当需要时，会使用同样的软件渲染器绘制。如果 CDO 的窗口显示 **拉伸的彩色三角形、图标变成平面方块或文字变成黑色色块**，说明显卡驱动在未失败的情况下绘制错误，而 CDO 无法察觉。选择 **查看 → 绘制方式 → 软件**，退出 CDO（**任务 → 退出**）并重新启动：由处理器而不是显卡绘制窗口。在 Windows 上，如果已下载 Mesa 的 llvmpipe（见下文）则使用它，否则使用 Microsoft 的 WARP；在 Linux 上为 Mesa 的 lavapipe（Ubuntu 和 Debian 上为 `mesa-vulkan-drivers`，Arch 上为 `vulkan-swrast`）。这会让处理器更忙，因此在更新显卡驱动后请重新选择 **OpenGL** 或 **Direct3D**。软件启动失败或崩溃会被记住，下次启动按常规方式绘制（**此处未能启动软件渲染器：由显卡绘制**）；再次选择 **软件** 会重试。macOS 没有软件选项：其窗口始终使用 Mac 自身的图形绘制。
- 如果窗口无法看清到足以打开该菜单，请使用 `--software-drawing` 启动一次 CDO：在 Windows 上按 **Win+R** 并运行 `"%LOCALAPPDATA%\Programs\Chief Download Officer\chiefdownloadofficer.exe" --software-drawing`（安装程序的文件夹；否则使用便携版自己的 `chiefdownloadofficer.exe`）；在 Linux 上在终端运行 `chiefdownloadofficer --software-drawing`。这样启动会按 **软件** 方式绘制，之后 **查看 → 绘制方式 → 软件** 会保持该方式。如果 CDO 在通知区域中，请先退出。
- 在 Windows 上，Microsoft 的软件渲染器（WARP）比 Mesa 的（llvmpipe）让处理器忙得多，窗口越大越明显。无论因缺少显卡驱动还是因为选择了 **软件** 而由 WARP 绘制，CDO 都会提供一次下载 llvmpipe 的机会（64 位 Windows 上约 15 MB，32 位上约 13 MB，是 CDO 在 GitHub 上基于 pal1000 的 mesa-dist-win 自行构建的 Mesa），**查看 → 绘制方式 → 下载 Mesa 软件渲染器（llvmpipe）...** 也可随时提供。只有按下 **下载** 后才会下载；它会像 ffmpeg 一样对照 CDO 签名的已检查构建列表进行校验，并保存在 CDO 的数据文件夹（`tools\mesa`）中。CDO 从下次启动起优先使用它而不是 WARP，**查看 → 绘制方式** 会显示 **软件（llvmpipe）**（选择了 **软件** 时：**由软件（llvmpipe）绘制**）。如果它在那里无法启动或绘制，CDO 会记住并再次使用 WARP（**此处未能启动软件（llvmpipe）：由 WARP 绘制**）；更新的 llvmpipe 会再次尝试。要停止使用它，退出 CDO 并删除 `tools\mesa` 文件夹。
- 在 Windows 上，当显卡不支持 Direct3D 12 且 OpenGL 失败时，CDO 从下次启动起使用 Direct3D 通过 Microsoft 的软件渲染器（WARP）绘制，**查看 → 绘制方式** 会说明原因：OpenGL 无法启动、版本太旧无法绘制 CDO（低于 3.0，例如 Intel 最早的 HD Graphics，其 OpenGL 2.1 会把 CDO 的窗口画成一团糟）、其第一个窗口未在 10 秒内显示、OpenGL 显示一帧时 CDO 在显卡驱动内卡住（较旧的 Intel HD Graphics 和 AMD Radeon 显卡驱动曾如此），或 CDO 在其内部崩溃（**OpenGL 在此处的驱动内崩溃**）。在那里选择 **OpenGL** 会重试；更新显卡驱动也会重试。
- 如果 CDO 运行时显卡被重置（驱动更新，或驱动自行重置，某些较旧的 Radeon 显卡使用 Direct3D 12 时会这样），CDO 会自行重新启动。10 分钟内丢失两次，它会回退到 OpenGL，**查看 → 绘制方式** 会说明原因。如果 CDO 重新启动时显卡尚未恢复，该次启动会改用其他方式绘制（OpenGL 或 WARP），下次启动会再次尝试显卡。
- 从显卡厂商网站（Intel、AMD 或 NVIDIA）更新显卡驱动可以解决其中许多问题。
- 如果冻结报告中显示窗口线程在显卡驱动内显示一帧时卡住（Intel 为 `ig4icd64.dll` 或 `ig9icd64.dll`，NVIDIA 为 `nvoglv64.dll`，AMD 为 `atio6axx.dll`，位于 `opengl32.dll` 下），说明是驱动的 OpenGL 卡住，而不是 CDO：在 Windows 上选择 **查看 → 绘制方式 → Direct3D**（默认），重启 CDO，并更新显卡驱动。如果 **绘制方式** 中显示 Direct3D 在那里无法启动，其下方的行会说明原因；CDO 随后会记住该冻结并在下次启动时改用 WARP 绘制。
- 如果 CDO 使用 OpenGL 绘制时崩溃报告的崩溃线程位于显卡驱动内，情况相同：即上述驱动名称，或线程上只有 `d3d11.dll` 而没有任何 CDO 的代码（配备两块显卡的笔记本电脑上，NVIDIA 驱动会通过 Direct3D 11 显示 OpenGL 帧）。在 Windows 上，CDO 会记住并在下次启动时改用 Direct3D 12 绘制，显卡不支持时则使用 WARP；更新显卡驱动仍是根本的解决办法。
- 冻结或崩溃报告会在靠近顶部的 `Drawing with:` 行说明当时使用哪种方式绘制、在哪块显卡和驱动上，以及为何使用该方式（用户选择、默认，或另一种失败）；报告问题请附上该行。冻结报告还会说明 CDO 当时是忙碌、等待，还是几乎没运行（计算机太忙而无法运行它）；参见[崩溃报告](crash-reports.md)。

## 安装程序或 CDO 无法启动 {#the-setup-or-cdo-wont-start}

- 如果 Windows 显示 **Windows 已保护你的电脑**，请单击 **更多信息**，确认文件是来自 [Releases](https://github.com/PointersMZX/chiefdownloadofficer/releases) 页面的 `ChiefDownloadOfficer-<version>-setup.exe`，然后单击 **仍要运行**。
- **安装程序提示缺少 Microsoft 组件：** CDO 需要 Microsoft Visual C++ 可再发行组件，但 Windows 无法加载它（缺失或损坏，例如本应为 64 位却安装了 32 位版本）。选择 **下载并安装**：安装程序会从 Microsoft 下载、检查文件是否由 Microsoft 签名、运行它（Windows 会请求许可）并再次检查。离线时，请从 Microsoft 自行安装（[x64](https://aka.ms/vc14/vc_redist.x64.exe)、[ARM64](https://aka.ms/vc14/vc_redist.arm64.exe)、[32 位](https://aka.ms/vc14/vc_redist.x86.exe)）；如果它提示已安装，请选择 **修复**。从版本 0.6.0 起，CDO 的程序自身内置了该运行时，因此这种情况很少见。
- **安装程序提示显卡驱动可能缺失或过旧：** CDO 找不到使用 Direct3D 12 绘制窗口的方法。它启动时仍会尝试 OpenGL。请通过 Windows 更新或从电脑或显卡厂商（Intel、AMD 或 NVIDIA）更新显卡驱动；参见[窗口卡住或绘制错误](#the-window-freezes-or-draws-wrongly)。
- 要自行运行同样的检查，参见[检查 CDO 能否在此处运行](command-line.md#check-that-cdo-can-run-here)。
- CDO 只能运行一个实例。再次启动会将正在运行的窗口置于最前。如果没有出现任何内容，请在通知区域中查找 CDO 的图标。
- **Linux，AppImage 或 tar.gz：** 如果系统缺少 CDO 窗口所需的库（例如 `libxkbcommon-x11`），CDO 会在终端和消息框中指出该库，并给出安装命令（`sudo apt install libxkbcommon-x11-0` 或发行版对应的命令）。.deb 和 .rpm 自带这些库。在 Wayland 会话中，CDO 会在 Wayland 上打开窗口。
- **Linux，首次启动较慢：** CDO 在启动时会一次性查找系统所有文字的字体（fontconfig）；在繁忙的计算机上首次启动可能多花几秒。如果某些文字或符号显示为方框，请安装发行版的 Noto 字体。

## 杀毒软件或 VirusTotal 报告 CDO {#antivirus}

这很可能是误报。有些杀毒程序会凭经验猜测判断不认识的程序，而不是基于已知病毒：`Malware.AI`、`Gen:`、`ML` 或 `Heur` 等检测名称就表示这种猜测。它们最常标记的是很少有人运行过的新下载、来自小项目、没有发行者签名；CDO 的安装程序尚未进行代码签名。在 VirusTotal 上，少数引擎标记新的安装程序而大多数引擎保持干净，通常是误报的迹象。

**确认副本是我们的：**

1. 只从 [chiefdownloadofficer.com](https://chiefdownloadofficer.com/download.html) 或 [GitHub Releases](https://github.com/PointersMZX/chiefdownloadofficer/releases) 下载 CDO。
2. 获取文件的 SHA-256 校验和，用已下载文件的名称替换 `<file>`：在 Windows 上，在 PowerShell 中运行 `Get-FileHash <file>`；在 Linux 上运行 `sha256sum <file>`；在 macOS 上运行 `shasum -a 256 <file>`。
3. 与对应版本 `SHA256SUMS.txt` 中该文件的行进行比对（大小写无关）。为确保列表本身是我们的，请用 CDO 的发布密钥检查其签名 `SHA256SUMS.txt.sig`：参见[检查下载](https://chiefdownloadofficer.com/download.html#check-your-download)。

如果一致，那就是我们发布的文件。每个版本都由 GitHub Actions 在 GitHub 的服务器上根据[公开源代码](https://github.com/PointersMZX/chiefdownloadofficer)构建，[每次构建的日志](https://github.com/PointersMZX/chiefdownloadofficer/actions)都可查看，因此任何人都可以阅读其中包含的内容并重新构建。

**然后：**

- 将文件作为误报报告给杀毒软件：[Microsoft Defender](https://www.microsoft.com/en-us/wdsi/filesubmission)、[Malwarebytes](https://help.malwarebytes.com/hc/en-us/articles/31589211404571-Report-a-false-positive-to-Malwarebytes-Support)、[Avast](https://www.avast.com/report-false-positive)、[AVG](https://www.avg.com/en-ww/report-false-positive)、[Bitdefender](https://www.bitdefender.com/consumer/support/answer/29358/)、[Kaspersky](https://support.kaspersky.com/1870)、[ESET](https://support.eset.com/en/kb141)。
- [在 GitHub 上告诉我们](https://github.com/PointersMZX/chiefdownloadofficer/issues)是哪个杀毒软件、检测名称和文件，以便我们也进行报告。
- 如果杀毒软件隔离了 CDO，请将其恢复并为其文件夹添加例外。

如果校验和不匹配，或副本来自其他地方，请不要运行它：删除它并[告诉我们](https://github.com/PointersMZX/chiefdownloadofficer/issues)。

## HTTPS 下载失败并提示“没有证书”（Linux）

最小化的 Linux 系统（常见于 AppImage、tar.gz 或从源代码构建）可能没有 CA 证书，而 CDO 需要它们来验证安全服务器。普通 `http://` 和 `ftp://` 下载仍可正常工作；每个 `https://` 或 `ftps://` 下载会立即停止，提示计算机没有可用于验证服务器的证书。安装 `ca-certificates` 包（`sudo apt install ca-certificates`、`sudo dnf install ca-certificates`），然后续传下载。.deb 和 .rpm 已自带该包。

## HTTPS 下载失败并提示“不受信任”或“未知颁发者”

CDO 验证安全服务器证书的方式与浏览器相同：使用系统受信任的证书（Windows、macOS 或 Linux 的 CA 包），以及 Mozilla 的证书（Firefox 所携带的）。在 Windows 上，只有当 Windows 自身的证书无法补全证书链时才使用 Mozilla 的；在 macOS 和 Linux 上，它们会添加到系统证书中。长时间未更新的 Windows 10 或 11 只会在某个站点首次需要时从 Windows 更新获取其信任的根证书，在代理后面这可能失败：此时 CDO 会参照 Firefox 的列表，因此这样的站点仍可下载。一个后果是：从系统证书存储中删除或标记为不信任的根证书，如果 Mozilla 的列表中有它，CDO 仍会信任它，正如 Firefox 信任它一样。

如果站点仍然提示*不受信任（自签名或来自未知颁发者）*，说明其证书并非来自任何浏览器信任的颁发者。在公司或学校网络中，检查 HTTPS 的代理或杀毒软件会显示自己的证书而不是站点的证书：当它安装在系统证书存储中时，CDO 会信任它，与 Edge 和 Chrome 一样（Firefox 有单独的设置）。在 Edge 中打开该站点（在 Windows 上）会显示与 CDO 看到的相同证书。

## 数据存放位置 {#where-your-data-is}

- 安装版或普通 zip：`%APPDATA%\chiefdownloadofficer`。列表和设置位于 `downloads.json`。
- 便携版：`chiefdownloadofficer.exe` 旁边的 `data` 文件夹。
- Linux：`~/.local/share/chiefdownloadofficer`；Mac：`~/Library/Application Support/chiefdownloadofficer`。
- 密码（站点登录、代理、debrid 账户）保存在系统钥匙串中，而不是 `downloads.json`；参见[选项 → 站点登录](options-sites-logins.md#where-passwords-are-kept)。

要备份列表，请退出 CDO（**任务 → 退出**）并复制 `downloads.json`。

回退到旧版本：CDO 0.5.2 及更早版本无法读取包含其后新增内容的列表（例如它们不认识的服务 debrid 账户）。它们会把列表放在一边（`downloads.json.corrupt-<number>.bak`）并启动一个空列表。本版本会保留一份旧版本从不触碰的自身列表副本（`downloads.json.newest.bak`）。当它在无法读取其列表的旧版本之后再次启动时，会恢复该列表（包括设置）（或者，如果中间版本如 0.6.0 之后继续使用了该列表，则恢复那个版本留下的列表），加入旧版本在此期间添加的下载，并把旧版本的列表保留在旁边（`downloads.json.older-<number>.bak`，保留最新三个）。如果旧版本是在它能读取的更早列表副本基础上继续使用的，在那里删除的下载仍保持删除。0.6.0 的列表没有这样的副本：如果旧版本放在一边的副本在最近 30 天内，其下载会从该副本恢复（设置保持为当前状态）。旧版本能够读取并继续使用的列表会按该版本离开时的样子保留，其中删除的下载仍然不存在。

旧版本会从系统钥匙串中移除其列表未提到的密码和密钥，因此在回退到它之后，站点登录、代理和 debrid 账户的密码可能需要重新输入。

要以空列表重新开始，请退出 CDO 并删除 `downloads.json` 以及旁边的每个 `downloads.json.*.bak`，包括 `downloads.json.newest.bak`：只要其中任何一个存在，CDO 就会从中恢复列表。

## 更新 {#updates}

**帮助 → 检查更新...** 会告诉是否有新版本以及更新内容。该窗口中的 **每次启动时检查更新** 可让 CDO 自行检查：启动后几秒，以及运行期间每天一次。有新版本时，其窗口会置于最前。

有新版本时，**立即更新** 会下载、校验、安装并重启 CDO；列表、设置和下载保持不变：

| 安装方式 | 立即更新会做什么 |
|---|---|
| Windows，安装程序 | 静默运行新的安装程序。为所有用户安装时会请求管理员权限。 |
| Windows，便携版或普通 zip | 替换其文件夹中的程序（便携版的 `data` 文件夹会保留）。 |
| Mac | 替换“应用程序”中的应用。 |
| Linux，AppImage 或 .tar.gz | 替换 AppImage，或其文件夹中的程序。 |
| Linux，.deb 或 .rpm | 在系统的软件包安装程序中打开已校验的包，它会要求输入密码。 |
| Linux，其他包管理器的包（pacman 等） | 不做任何操作：窗口会说明，系统的更新会带来新版本。 |

只有当版本的校验和列表由 CDO 的发布密钥签名且文件与之匹配时，CDO 才会安装更新；其他情况都会被拒绝，**下载** 会改为打开 [Releases](https://github.com/PointersMZX/chiefdownloadofficer/releases) 页面。这种方式从版本 0.2.1 开始提供：更早的版本会打开 Releases 页面。

CDO 会向 GitHub 的 API 询问最新版本（CDO 和 yt-dlp 的）。GitHub 对每个互联网地址每小时只回答 60 次这样的请求，因此在许多人共享的网络中（把许多客户放在同一地址后的移动或家庭宽带运营商、校园、办公室），其他人可能会用完配额。此时 CDO 会改为读取 GitHub 的普通发布页面，并对下载内容进行同样的校验。如果 GitHub 也拒绝这些请求，窗口会显示 **api.github.com 拒绝了请求（403 Forbidden）：你的网络目前请求过多**：请一小时后再试，或换一个网络。

AppImage 也可以通过 AppImage 工具（AppImageLauncher、Gear Lever、AppImageUpdate）更新：它带有更新地址，每个版本都有对应的 `.AppImage.zsync` 文件，因此这些工具只下载发生变化的部分。这从 0.2.4 之后的版本的 AppImage 开始提供。

**帮助 → 关于 Chief Download Officer** 会显示当前版本。

![关于 Chief Download Officer：版本、许可证和链接](../images/help/about-updates.webp)
*帮助 → 关于：当前版本。*

## 报告问题 {#reporting-a-problem}

选择 **帮助 → 报告问题**。它会打开 GitHub 上的错误报告表单，并自动填入 CDO 版本、系统及版本、CDO 的安装方式和界面语言。请描述发生了什么、期望的结果以及复现步骤。如果是下载问题，请在可以分享的情况下附上地址，以及 **状态** 下显示的原因。

也可以[自行打开表单](https://github.com/PointersMZX/chiefdownloadofficer/issues/new?template=bug.yml)；它要求的细节相同。

## 后续步骤

- [续传中断的下载 →](guide-resume-broken-download.md)
- [浏览器集成 →](browser-integration.md)
- [返回文档目录 →](README.md)
