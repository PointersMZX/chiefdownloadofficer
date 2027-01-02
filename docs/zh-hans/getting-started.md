# 入门

[← 返回文档目录](README.md)

CDO 运行于 Windows 10 和 Windows 11（x64、ARM64 和 32 位），以及 64 位 Linux（x86-64 和 ARM64）：参见 [在 Linux 上](#on-linux)。macOS 的构建版本是新的：参见 [在 Mac 上](#on-a-mac)。

## 选择下载 {#choose-a-download}

每个版本都在 [Releases](https://github.com/PointersMZX/chiefdownloadofficer/releases) 页面。Windows 有三个文件：

| 文件 | 说明 |
|---|---|
| `ChiefDownloadOfficer-<version>-setup.exe` | 安装程序。除非有理由不用，否则选择这个。它可以设置浏览器集成，并用 CDO 打开 `.torrent` 文件和磁力链接。 |
| `ChiefDownloadOfficer-<version>-portable.zip` | 便携副本。下载列表和设置保存在程序旁边的 `data` 文件夹中，不会写入注册表。浏览器集成需要安装程序。参见 [便携模式](portable.md)。 |
| `ChiefDownloadOfficer-<version>-x64.zip` | 相同的程序，不带安装程序。它像已安装副本一样把数据保存在 `%APPDATA%\chiefdownloadofficer`。 |

这三个文件适用于 Intel 或 AMD 处理器上的 64 位 Windows（x64），即常见的 PC。从版本 0.6.0 起，每个文件还另外提供两种 PC 版本，名称中带有处理器：

| 文件 | 适用 |
|---|---|
| `...-setup-arm64.exe`、`...-portable-arm64.zip`、`...-arm64.zip` | **Windows on ARM**（搭载 Snapdragon 或其他 ARM 处理器的 PC）。在 Windows 11 上，x64 文件也能在其中运行，由 Windows 翻译，速度较慢。在 x64 版本上安装 ARM64 安装程序会替换它；列表和设置会保留，因为它们保存在用户配置文件中，而不是随程序保存。 |
| `...-setup-x86.exe`、`...-portable-x86.zip`、`...-x86.zip` | **32 位 Windows 10。**不确定是哪种？**设置 → 系统 → 关于 → 系统类型** 会说明。CDO 自己的 ffmpeg 在这里也随附，与 64 位 Windows 一样（[视频](video.md#yt-dlp-and-ffmpeg)）。 |
| `...-setup-win7-x64.exe`、`...-setup-win7-x86.exe` 及其压缩包 | **Windows 7 SP1**，64 位和 32 位，从版本 0.6.0 起（0.5.2 中没有）：单独的构建，在 Windows 7 虚拟机上测试过，尚未在真实 Windows 7 PC 上测试。参见 [Windows 7](windows-7.md) 了解它需要什么以及有何不同。 |

**帮助 → 检查更新...** 会把每个副本更新为其自身处理器对应的文件。

作为最后一步，安装程序会检查 CDO 能否在此 PC 上运行。如果缺少 CDO 需要的 Microsoft 组件（Visual C++ Redistributable），它会说明并提供从 Microsoft 下载并安装，然后再次检查；也可以不安装继续。如果 CDO 找不到绘制窗口的方式（显卡驱动程序缺失或太旧），安装程序会说明该怎么做。参见 [安装程序或 CDO 无法启动](troubleshooting.md#the-setup-or-cdo-wont-start)。

### 使用 WinGet {#with-winget}

CDO 也包含在 [WinGet](https://learn.microsoft.com/windows/package-manager/winget/) 中，即 Windows 的包管理器。在终端中，第一行安装 CDO，第二行把它更新到最新版本：

```
winget install AhmedNefzaoui.ChiefDownloadOfficer
winget upgrade AhmedNefzaoui.ChiefDownloadOfficer
```

WinGet 会下载安装程序并安装 CDO，无需回答安装程序的问题。

### 在 Linux 上 {#on-linux}

CDO 运行在带桌面会话的 64 位 Linux 上。它在 Ubuntu 24.04、Debian 12 和 Fedora 上测试过，使用 GNOME、KDE Plasma、Xfce 和 Cinnamon，在 X11 和 Wayland 会话中均可。选择以下文件之一（到版本 0.2.4 为止，名称以 `-experimental` 结尾，例如 `...-linux-x86_64-experimental.deb`）。从版本 0.6.0 起，每个文件还提供 64 位 ARM 电脑版本，以 `arm64` 代替 `x86_64`（`...-linux-arm64.deb`）；它们在 GitHub 的 ARM 机器上构建和测试。在 ARM 上，CDO 不会自己下载 gallery-dl（其作者没有为其构建版本）：请用系统的软件包或 pip 安装它。

| 文件 | 说明 |
|---|---|
| `...-linux-x86_64.deb` | 适用于 Ubuntu、Debian、Mint 和 Pop!_OS：`sudo apt install ./<file>.deb`。它带有 CDO 需要的库。 |
| `...-linux-x86_64.rpm` | 适用于 Fedora、openSUSE 和 RHEL：`sudo dnf install ./<file>.rpm`。它带有 CDO 需要的库。 |
| `...-linux-x86_64.AppImage` | 可在大多数发行版上运行：使其可执行（`chmod +x`）并运行。它会就地自我更新（**帮助 → 检查更新...**）。 |
| `...-linux-x86_64.tar.gz` | 普通程序，适用于任何发行版。 |

![CDO 在 Ubuntu 24.04 的 GNOME 桌面上的主窗口：类别和下载列表，每个下载任务都带有桌面为其类型显示的图标](../images/main-linux.webp)
*Ubuntu 的 GNOME 桌面上的 CDO，带有桌面自己的文件图标。*

浏览器集成由 CDO 在每次启动时自行设置（会找到当时安装的浏览器）；按 [浏览器集成](browser-integration.md) 添加扩展。以 Snap 安装的 Firefox（Ubuntu 的）在允许后可以访问 CDO；其他 Snap 和 Flatpak 浏览器则不能（参见 [Flatpak 和 Snap 浏览器](browser-help.md#linux-sandbox)）。托盘图标、深色模式支持和开机启动在 GNOME（Ubuntu 的）、KDE Plasma、Xfce 和 Cinnamon 上可用。正在进行的下载会在能够显示进度的程序坞中显示进度，例如 Ubuntu Dock 和 KDE Plasma 的任务管理器，与 Windows 任务栏一样（[更多](download-list.md#progress-on-the-taskbar-and-the-dock)）。

![Linux 上提供浏览器扩展的窗口：Google Chrome 和 Mozilla Firefox，各自带有添加扩展按钮](../images/browser-offer-linux.webp)
*CDO 找到已安装的浏览器，并为每个提供其扩展。*

在 Wayland 会话中，窗口通过 XWayland 或 Wayland 运行（见下文）。在 Linux 上尚未完成：屏幕阅读器（Orca）无法读取 CDO 的窗口；以 Flatpak 安装的浏览器无法访问 CDO（来自 Flathub 的 Firefox 可能通过桌面像 Snap 那样做到，但尚未验证）；**查看 → 绘制方式 → Vulkan** 只是一个选项，OpenGL 仍是默认值。

在 Wayland 会话中，CDO 启动时会选择其窗口系统，无论以何种方式启动（菜单项、浏览器的辅助程序、会话的自启动）都一样。在 X11 程序显示正常的地方，其窗口通过 XWayland 运行：X11 让 CDO 可以在通知区域隐藏其窗口，并且在那里菜单或下拉列表是独立的窗口，可以自由地超出 CDO 的窗口打开（在 Wayland 上它们绘制在窗口内点击处，比窗口高的部分会被窗口边缘截断）。这些地方是 GNOME 和 KDE Plasma（它们会告诉 X11 程序屏幕缩放），以及屏幕未缩放的所有桌面。在缩放屏幕上，如果没有程序告诉 X11 程序缩放比例（Hyprland、labwc、sway 和其他 wlroots 合成器），合成器会把 CDO 的窗口放大导致模糊，因此 CDO 在那里使用 Wayland 自己的窗口。**查看 → 窗口系统** 可以选择 **X11 (XWayland)** 或 **Wayland**，从下次启动起对 CDO 的所有启动方式生效（**自动** 回到 CDO 的选择）；`CDO_WAYLAND=1` 或 `CDO_WAYLAND=0` 决定单次启动。如果系统缺少 X11 窗口需要的库（例如 libxkbcommon-x11，.deb 和 .rpm 带有它，但 AppImage 和 tar.gz 无法包含），CDO 会改用 Wayland 打开；如果没有任何可用的窗口系统，它会说明缺少什么以及安装它的命令。

窗口与本帮助中描述的一样，使用桌面的字体、文件图标和标题栏：

- ![Linux 上的添加 URL，带有地址框](../images/add-url-linux.webp)
  *添加 URL。*
- ![Linux 上下载任务的进度窗口：速度、剩余时间和连接](../images/progress-linux.webp)
  *下载任务的进度。*
- ![Linux 上的添加种子，带有种子的文件](../images/add-torrent-linux.webp)
  *添加种子。*
- ![Linux 上的计划任务](../images/scheduler-linux.webp)
  *计划任务。*
- ![Linux 上位于连接页面的选项](../images/options-linux.webp)
  *选项。*

以及在检查过的其他桌面：

- ![KDE Plasma 上的 CDO 主窗口](../images/kde-main-linux.webp)
  *KDE Plasma。*
- ![Cinnamon 上的 CDO 主窗口](../images/cinnamon-main-linux.webp)
  *Cinnamon。*
- ![Xfce 上的 CDO 主窗口](../images/xfce-main-linux.webp)
  *Xfce。*

#### 在 Linux 上卸载 {#uninstall-linux}

`sudo apt remove chiefdownloadofficer`（或 `sudo dnf remove chiefdownloadofficer`）会移除程序，以及告诉浏览器 CDO 的辅助程序位置的小文件：.deb 和 .rpm 会为所有用户安装它们（在 `/etc` 和 `/usr/lib` 中），适用于 Chrome、Chromium、Edge、Brave、Vivaldi、Helium 和 Firefox（也包括 Snap 版），因此 CDO 不会在主文件夹中写入这些文件。对于 AppImage 或 tar.gz，删除文件或文件夹即可。

CDO 在主文件夹中保留的内容会保留下来，与任何软件包一样：列表和设置（`~/.local/share/chiefdownloadofficer`）、AppImage 和 tar.gz 的浏览器文件，以及只从那里读取这些文件的浏览器（Opera、Helium、Thorium，以及 Firefox 的衍生版本：Zen、LibreWolf、Floorp、Waterfox）的文件。软件包无法移除这些：它从不触碰主文件夹。没有 CDO 时它们指向无效位置，因此扩展会提示无法访问 CDO。要同时移除它们，请在每个使用过 CDO 的用户下，在卸载**之前**运行：

```sh
chiefdownloadofficer-nmhost --unregister
```

（从 AppImage 运行时：`~/.local/share/chiefdownloadofficer/browser-host/chiefdownloadofficer-nmhost --unregister`。）
已经卸载了？这也会移除相同的文件：

```sh
find ~/.mozilla ~/.librewolf ~/.config -name com.chiefdownloadofficer.host.json -delete 2>/dev/null
```

### 在 Mac 上 {#on-a-mac}

macOS 构建版本是新的：我自己还没有在 Mac 上试过，因此您会是最早的一批用户。无论结果好坏，都
[告诉我情况如何](https://github.com/PointersMZX/chiefdownloadofficer/issues/new/choose)。

| 文件 | 说明 |
|---|---|
| `...-macos-arm64.dmg` | 适用于搭载 Apple 芯片的 Mac（M1 或更新：**Apple 菜单 → 关于本机** 会显示 *芯片*）。打开它并把 Chief Download Officer 拖到“应用程序”。因为应用未经 Apple 公证，macOS 会在首次启动前询问：右键单击它并选择 **打开**（macOS 15 及更高版本：**系统设置 → 隐私与安全性 → 仍要打开**）。 |
| `...-macos-x86_64.dmg` | 同上，适用于搭载 Intel 处理器的 Mac（关于本机显示 *处理器*）。 |

到版本 0.5.2 为止，它们的名称以 `-experimental` 结尾。

浏览器集成由 CDO 在每次启动时自行设置（会找到当时安装的浏览器）；按 [浏览器集成](browser-integration.md) 添加扩展。

## 使用安装程序安装

1. 运行 `ChiefDownloadOfficer-<version>-setup.exe`。
2. 选择语言。Windows 的显示语言已预先选中。安装程序提供 CDO 拥有的所有语言，CDO 会以所选语言启动。
3. 选择仅为您安装还是为电脑上的所有用户安装。仅为您安装不需要管理员权限，会安装到 `%LOCALAPPDATA%\Programs\Chief Download Officer`。为所有人安装会安装到 `Program Files`。
4. 选择安装程序要执行的操作：
   - **设置浏览器集成（Chrome、Edge、Brave、Firefox）**
   - **用 Chief Download Officer 打开 .torrent 文件和磁力链接**
   - **Windows 启动时启动 Chief Download Officer**
   - **创建桌面快捷方式**（默认关闭，勾选后开启）
5. 点击 **安装**，然后点击 **完成** 启动 CDO。

如果 CDO 已在运行，安装程序会先要求它保存并关闭。要更新，使用 **帮助 → 检查更新... → 立即更新**，或运行新版本的安装程序（或用 [WinGet](#with-winget) 更新）；列表和设置会保留。

浏览器集成还需要在每个浏览器中多一步：添加扩展。在 Firefox 中，点击 [其 addons.mozilla.org 页面](https://addons.mozilla.org/firefox/addon/mister-download-manager/)上的 **添加到 Firefox**；在 Chrome、Edge、Brave、Opera 和 Vivaldi 中，点击 [其 Chrome 应用商店页面](https://chromewebstore.google.com/detail/mister-download-manager/ejoleppdfgjdndddcjoehopknmlglojp)上的 **添加到 Chrome**。[浏览器集成](browser-integration.md) 说明了方法。

### 卸载

在 Windows 的 **设置 → 应用** 中卸载 CDO。卸载程序会询问是否同时删除下载列表和设置。下载的文件绝不会被触碰。

## 使用压缩包副本

1. 把文件解压到可写入的文件夹（不要直接解压到 `Program Files`）。
2. 运行 `chiefdownloadofficer.exe`。

压缩包包含与安装程序相同的程序：应用、`chiefdownloadofficer-cli.exe`（从命令行下载；参见 [命令行和自动化](command-line.md)）以及 `extension` 文件夹。

## 首次启动和语言

首次启动时，CDO 会打开一个 **欢迎使用 Chief Download Officer** 窗口，逐步介绍它需要的内容：步骤名称显示在顶部，**上一步** 和 **下一步** 在步骤间切换，最后一步的 **完成** 会关闭它。每一步都可以点击 **下一步** 跳过而不做任何操作，**关闭** 或窗口的 × 可在任何步骤结束设置，设置完成或关闭后不会再出现：其中的所有内容仍保留在菜单中。不需要的步骤会被省略。

1. **语言。**
   - **通过安装程序安装：**CDO 会以安装程序中选择的语言启动，此步骤会被省略。
   - **其他情况：**显示语言列表，每种语言带有其旗帜和自己的名称。点击您的语言：窗口会立即切换，阿拉伯语、希伯来语、波斯语和乌尔都语为从右到左。

   随时可以在 **查看 → 语言** 中更改。更多内容见 [语言](languages.md)。

   ![首次启动设置在语言步骤：每种语言带有其旗帜、自身名称和英语名称](../images/help/first-language.webp)
   *选择语言。查看 → 语言 可稍后更改。*

2. **视频助手**（见下文）。
3. **浏览器扩展**：CDO 找到的每个浏览器及其 **添加扩展** 按钮，如 [浏览器集成](browser-integration.md#set-it-up) 所述。当某个浏览器的扩展已经能访问 CDO 时，或在便携副本中，此步骤会被省略。

## 视频助手

安装程序的第二步提供 CDO 的免费视频助手：**yt-dlp**（在页面上找到视频）、**ffmpeg**（合并视频画面和声音；在 Windows、Linux 和 macOS 上使用 CDO 自己的构建；在 Windows 上它随 CDO 一起提供，已经存在；系统自带的也算），以及 **Node.js**（YouTube 需要，当电脑没有 JavaScript 运行时时）。每一项都会说明是否已存在；不存在的有自己的 **安装** 按钮，**是，下载（推荐）** 会获取所有缺少的。它们在后台下载，约 100 MB，仅一次，每个都在其行中显示进度，关闭窗口也会继续。在按下某个按钮之前不会下载任何内容。**下一步** 会把它们留到以后：第一次需要时视频窗口会提供。全部存在时该步骤会被省略。更多内容见 [视频](video.md)。

![安装程序的视频助手步骤：yt-dlp 和 ffmpeg，各自带有安装按钮，以及是，下载（推荐）](../images/help/first-helpers.webp)
*安装其中一个，或一次下载全部；下一步会把它们留到以后。*

## 主窗口 {#the-main-window}

![主窗口：菜单栏、工具栏、左侧类别和右侧下载列表](../images/help/main-window.webp)
*1 菜单栏，2 工具栏，3 类别，4 下载列表。*

从上到下：

- **菜单栏。**
  - **任务** —— 添加下载任务、种子、磁力链接、批量下载和从页面下载视频；**种子设置**；**链接抓取器**；**RSS 源**；显示拖放目标；导入和导出列表；退出。
  - **文件** —— 选中的下载任务：**停止下载**、**移除**、**立即下载**、**重新下载**。
  - **下载** —— **全部暂停**、**全部停止**、**删除所有已完成**、**删除缺失任务**、**查找**、**计划任务**、队列、**限速器** 和 **选项**。
  - **查看** —— 显示或隐藏类别、**迷你模式**（[运行中下载任务的小窗口](#mini-mode)）、排序列表（**整理文件**）、**深色模式支持**、**始终深色**、**主题**、**界面大小**（所有窗口放大，100% 到 200%；也可用 **Ctrl +**、**Ctrl −** 和 **Ctrl 0**）、**字体**（界面自己的字体文件和文字大小，独立于 **界面大小**）、**文本**（Windows：平滑或经典字母）、**绘制方式**（OpenGL，或 Windows 上的 Direct3D、Linux 上的 Vulkan、macOS 上的 Metal；Windows 和 Linux 上的 **软件**，用于绘制 CDO 有误的显卡驱动程序）以及 **语言**。
  - **更新** —— **检查更新...** 会向 GitHub 询问更新的版本。
  - **关于** —— **关于 Chief Download Officer** 会打开“关于”窗口：当前版本、主页和 CDO 的简短说明。
- **工具栏。** **添加 URL**、**添加种子**、**续传**、**停止**、**全部停止**、**删除**、**删除已完成**、**删除缺失任务**、**选项**、**计划任务**、**启动队列**、**停止队列**。**添加种子**、**启动队列** 和 **停止队列** 旁的小箭头会打开更多选择。
- **类别**（左侧）。选择列表显示的内容：**所有下载任务**、**未完成**、**已完成** 和 **队列**，各自带有其类别。拖动窗格与列表之间的空隙可加宽窗格。
- **下载列表**（右侧）。每个下载任务一行。参见 [下载列表](download-list.md)。

## 深色模式 {#dark-mode}

CDO 跟随系统：当 Windows（或 Linux 和 macOS 上桌面的浅色/深色偏好）设置为深色模式时，CDO 也会如此。要让 CDO 始终保持浅色而不论系统如何，关闭 **查看 → 深色模式支持**。要让 CDO 始终保持深色而不论系统如何，例如在报告没有偏好的桌面上，开启 **查看 → 始终深色**。

![打开的查看菜单，带有深色模式支持和始终深色](../images/help/view-dark-mode.webp)
*1 深色模式支持跟随系统；2 始终深色让 CDO 保持深色。*

## 主题 {#themes}

**查看 → 主题** 会立即更改 CDO 的外观，同时保持布局：

- **经典**：CDO 自己的外观，默认。
- **原生**：系统的颜色。Windows 的强调色（设置 → 个性化 → 颜色）以及开启时的对比度主题；Linux 上桌面的强调色和更高对比度设置（GNOME 47 及更高版本、KDE Plasma）；macOS 上的强调色。更改它们时会跟随。
- **高对比度**：黑白、明亮的强调色、绘制每条边缘、文字对比度 7:1 或更高。
- **Metro**：Windows 8 的扁平外观：直角、扁平按钮和框、标题居中的彩色标题栏（在 Windows 上由 CDO 绘制），以及单色图标（Microsoft 的 Fluent UI System Icons）。
- **Adwaita**：GNOME 的外观：圆角、扁平灰色按钮、圆角焦点环、GNOME 的复选框、粗体标题和圆形按钮的标题栏（在 Windows 上由 CDO 绘制），以及 GNOME 的 Adwaita 图标，文件和类别为彩色，工具栏为单色。
- **Breeze**：KDE Plasma 的外观：圆角、指针悬停或获得焦点时边缘采用强调色的按钮和框、KDE 的复选框和焦点框、标题居中且按钮为圆形的 KDE 标题栏（在 Windows 上由 CDO 绘制），以及 KDE 的 Breeze 图标。
- **Luna**：Windows XP 的外观：从白色渐变的按钮、指针悬停时带橙色光晕、绿色勾选标记、方形文本框、绿色块状进度条、粗体标题的深蓝色标题栏（在 Windows 上由 CDO 绘制），以及以该风格为 CDO 绘制的彩色图标。
- **Aero**：Windows 7 的外观：指针悬停时变为浅蓝色的光泽按钮、安静的复选框、光泽绿色进度条、标题带柔和光晕的玻璃标题栏（在 Windows 上），以及以该风格为 CDO 绘制的光泽图标。
- **Aqua**：Mac OS X 的外观：两端圆润的凝胶按钮（默认按钮为蓝色）、光泽复选框、蓝色焦点环、蓝色凝胶进度条、带小圆形按钮的灰色标题栏（在 Windows 上），以及以该风格为 CDO 绘制的图标。
- **Emerald**：白色画布配一种近黑色墨色，以及用于结构的中性灰色阶梯，翠绿色填充始终搭配近黑色文字而不是白色，每个控件 6 点圆角，以及 Metro 的单色图标。

![打开的查看 → 主题菜单：经典、原生、高对比度、Metro、Adwaita、Breeze、Luna、Aero、Aqua 和 Emerald，以及打开主题文件夹](../images/help/view-theme.webp)
*查看 → 主题 会立即切换，同时保持布局。*

- ![经典主题中主窗口的工具栏和类别](../images/help/theme-classic.webp)
  *经典*
- ![高对比度主题中主窗口的工具栏和类别](../images/help/theme-high-contrast.webp)
  *高对比度*
- ![Adwaita 主题中主窗口的工具栏和类别](../images/help/theme-adwaita.webp)
  *Adwaita*
- ![Breeze 主题中主窗口的工具栏和类别](../images/help/theme-breeze.webp)
  *Breeze*

每个主题都有浅色和深色两面：**深色模式支持** 和 **始终深色** 像以前一样在两者间选择。放入主题文件夹（**查看 → 主题 → 打开主题文件夹**）的主题文件也会列在那里，Base16 和 pywal 配色方案也是如此（**查看 → 主题 → 添加主题文件…**；**pywal** 随 `wal` 运行而跟随）：[主题](themes.md) 说明了该文件夹在哪里、主题文件包含什么（`inherits`、颜色、尺寸、控件形状、图标）、配色方案的颜色如何使用，以及如何制作和分享主题。

## 托盘图标 {#the-tray-icon}

关闭主窗口不会退出 CDO。它会隐藏在通知区域，下载任务、队列和计划继续运行。要让关闭即退出（随后可以删除便携副本的文件夹），取消勾选 **选项 → 常规 → 关闭窗口时保持运行**。如果完全没有 CDO 的图标——不在通知区域，也不在 ^ 隐藏图标之后——窗口会改为最小化到任务栏，因此下载继续，也有办法回到窗口。位于 ^ 之后的图标可以点击以恢复窗口，再次启动 CDO 也总能恢复。在 macOS 上 Dock 图标默认保持可见。要同时隐藏它，启用 **选项 → 常规 → 关闭主窗口时隐藏 Dock 图标**。重新打开主窗口会恢复 Dock 图标。如果 macOS 无法放置菜单栏图标，Dock 会提供回到窗口的方式。**Cmd+Q** 退出 CDO。

在 macOS 上，**选项 → 常规 → 开机时运行 Chief Download Officer** 会在登录时在菜单栏中启动 CDO，主窗口隐藏。关闭该选项可跳过登录时启动。

在 macOS 上，右键单击菜单栏图标并选择 **打开 Chief Download Officer** 或某个正在运行的下载任务。每个下载任务显示其文件名，并在总大小已知时显示百分比。选择下载任务会打开其进度窗口，如果已关闭主窗口则保持隐藏。根据完成对话框和延后设置，下载完成也可能出现在那里。

在 Linux 上这需要托盘，大多数桌面都有（KDE Plasma、Xfce、Cinnamon、Ubuntu 的 GNOME 或带 AppIndicator 扩展的 GNOME、waybar 的托盘）。在没有托盘的桌面（某些平铺窗口管理器）上，关闭窗口会退出 CDO，因为没有地方可以恢复它。

在 KDE Plasma 和 GNOME 上，图标会采用面板的颜色，深色面板上为浅色，浅色面板上为深色，与那里的其他图标一样。它随 .deb 和 .rpm 软件包提供。AppImage、tar.gz（直到把其 `chiefdownloadofficer-symbolic.svg` 复制到 `~/.local/share/icons/hicolor/scalable/apps/`）、Flatpak 和其他桌面显示 CDO 的彩色图标。

![Ubuntu 的 GNOME 顶部栏中的 CDO 图标，菜单已打开：打开 Chief Download Officer、添加新下载任务、添加批量下载、正在进行的下载任务、限速器、计划任务、主队列、选项和退出](../images/tray-linux.webp)
*Ubuntu 的 GNOME 上的托盘图标菜单。*

- 单击托盘图标查看正在下载的内容：图标上方的小面板会列出每个运行中的下载任务及其进度条、进度（份额、已下载/总大小）、速度和剩余时间，旁边有进度窗口的 **暂停**（之后为 **续传**；录制直播时为 **停止并保存**）和 **取消**。底部的 **打开 Chief Download Officer** 会恢复窗口。其 **×**、**Esc**、点击别处或再次单击图标会关闭它。
- 双击托盘图标会直接恢复窗口（Windows）。
- 右键单击可打开 **迷你模式**（见下文）、**添加新下载任务**、**添加批量下载**、**正在进行的下载任务**、**限速器**、**计划任务**、主下载队列、**选项** 和 **退出**。
- 在 Windows 和 Linux 上，**正在进行的下载任务** 会列出运行中的下载任务。在 macOS 上它们位于菜单顶部。选择其中一个可查看其进度窗口。
- **选项 → 常规 → 单击通知区域图标时显示下载** 在 CDO 的新副本中默认勾选。取消勾选后，单击图标会恢复窗口（或在其位于前台时隐藏它），与面板出现之前一样。在面板出现之前设置过的 CDO 会保留那种单击行为：勾选它即可使用面板。
- 在 Linux 上，面板取决于桌面的托盘。KDE Plasma 和 Xfce 会把单击发送给 CDO，因此面板会在图标旁打开。GNOME 的 AppIndicator 扩展可能改为在左键单击时打开图标菜单，或不发送点击位置：面板随后会在屏幕右上角、GNOME 顶部栏下方打开。在原生 Wayland 会话中，合成器决定面板的位置，并且可能不给它焦点，因此在那里点击别处不会关闭它：使用其 **×** 或再次单击图标。如果面板不适合您的桌面，取消勾选上述选项。

当 **选项 → 常规** 中的 **最小化到通知区域** 开启时，最小化也会把主窗口隐藏到那里。它默认开启；托盘没有图标时，最小化会把窗口发送到任务栏。

下载任务的进度窗口也可以最小化到那里，使用其最小化按钮或 **隐藏到通知区域** 按钮：一个带向下箭头指向角落的短横线。

在 Windows 上，该按钮位于窗口标题栏中，最小化按钮的左侧，也位于标题栏菜单中（Alt+Space）。在 Linux 和 macOS 上，它位于标签页行的末尾。

要恢复窗口，双击列表中的下载任务，在 macOS 菜单栏中选择其名称，或在 Windows 和 Linux 上在 **正在进行的下载任务** 下选择它。

要退出，选择 **任务 → 退出**，在 macOS 上按 **Cmd+Q**，或在托盘菜单中选择 **退出**。

## 迷你模式 {#mini-mode}

迷你模式是运行中下载任务的小窗口，主窗口隐藏在通知区域时仍然保持打开。通过 **查看 → 迷你模式** 或托盘图标菜单中的 **迷你模式**（macOS 上是菜单栏图标）打开。它不替代主窗口：两者可以同时打开，隐藏主窗口时迷你模式仍保持打开。

- 每个运行中的下载任务有一行，显示其名称、进度条、进度（份额、已下载/总大小）、速度和剩余时间，旁边有 **暂停**（之后为 **续传**）和 **取消**。在那里暂停的下载任务会留在列表中，显示 **续传**，直到被续传、取消或完成。行会随着下载任务的开始和停止而添加和移除；运行中的任务超过窗口容量时，下方的行会说明还有多少个。
- 底部的 **打开 Chief Download Officer** 会恢复主窗口。迷你模式保持打开。
- 拖动标题栏可移动它，拖动右下角可放大或缩小。CDO 会记住其位置、大小以及是否打开，供下次启动使用。
- 它始终保持在其他窗口之上。要让其他窗口可以覆盖它，取消勾选其菜单中的 **置顶**：右键单击它，或点击其 **⋯** 按钮。托盘图标菜单中的 **迷你模式** 随后会把它带到前面。
- 其 **×** 或菜单中的 **关闭迷你模式** 会关闭它。CDO 会在原处继续运行（主窗口隐藏时位于通知区域）。**查看 → 迷你模式** 也会关闭它。

托盘图标的面板（单击图标）和迷你模式列出相同的行。面板在图标上方打开，点击别处后立即关闭；迷你模式是一个窗口，会一直保持到手动关闭。

在原生 Wayland 会话中的 Linux 上，合成器决定窗口位置，因此迷你模式会打开在合成器放置的位置，而不是上次离开的位置（大小会被记住）。迷你模式不属于 Android 应用。

## 更新和关于菜单 {#help-menu}

- **更新 → 检查更新...** 立即检查；**每次启动时检查更新** 在该窗口中（[更新](troubleshooting.md#updates)）。
- **关于 → 关于 Chief Download Officer** 会打开“关于”窗口：当前版本、主页和 CDO 的简短说明。

## CDO 数据存放位置

下载列表和设置位于 `%APPDATA%\chiefdownloadofficer`（`downloads.json`）；Linux 上位于 `~/.local/share/chiefdownloadofficer`，Mac 上位于 `~/Library/Application Support/chiefdownloadofficer`。便携副本则把它们保存在其 `data` 文件夹中。下载的文件会进入 **下载** 文件夹，按类别分到各自的文件夹；可以在 **选项 → 保存到** 中更改。

已安装的桌面应用会在首次启动时以及添加类别时准备缺失的类别文件夹，而不等待下载。它会遵循 **选项 → 保存到** 中配置的文件夹，包括自定义类别，并跳过已删除的类别。现有文件会保留。如果某个文件夹无法创建，CDO 会报告一次错误（例如驱动器未连接），而不会在每次启动时重复报告；其他类别仍会准备，下载任务在保存时也会创建其文件夹。从较早版本更新不会创建任何内容：只有首次启动会。便携副本、无界面运行和 Android 仍会在下载需要时创建文件夹。

## 下一步

- [下载第一个文件 →](guide-first-download.md)
- [将浏览器下载发送到 CDO →](browser-integration.md)
- [了解下载列表 →](download-list.md)
