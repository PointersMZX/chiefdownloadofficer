# 浏览器和 CDO 没有连接

[← 返回文档目录](README.md)

当浏览器无法把下载任务交给 CDO 时，它会自己保留该下载，因此不会有内容丢失。此时扩展的工具栏按钮会显示一个红色的 **!**。点击它可以查看出了什么问题，然后点击 **如何修复** 会带你跳到下面相应的小节。

要检查 CDO 这一侧，请在 CDO 中打开 **选项 → 常规**，然后点击 **测试浏览器集成...**。它会检查浏览器集成是否已开启、这是否是已安装的副本、浏览器能否找到 CDO，以及哪些浏览器的扩展已经连接；**如何修复** 会打开第一个检查失败的小节。

## CDO 未安装，或浏览器集成未设置 {#not-installed}

浏览器找不到它要通信的那个小型辅助程序。该程序会在安装 CDO 时注册。

1. 用[下载页面](https://chiefdownloadofficer.com/download.html)上的安装程序安装 CDO，并保持勾选 **设置浏览器集成**。
2. 已经安装过了？打开 CDO，然后依次进入 **选项 → 常规 → 测试浏览器集成**，如果它提示可以设置，就点击 **立即设置**。
3. 便携版副本无法连接：它不会向自己的文件夹之外写入任何内容。请使用已安装的副本实现浏览器集成。参见[便携模式](portable.md)。
4. **从 zip 内部启动了 CDO？** WinRAR、7-Zip 和 Windows 本身会先把程序解压到临时文件夹再运行，运行结束后再删除该临时文件夹。以这种方式运行的副本无法连接（**测试浏览器集成** 会提示 **此副本从一个临时文件夹运行，该文件夹将在程序退出后删除**）：请先把它解压到自己的文件夹。旧版本的 CDO 确实会从这里设置浏览器集成，导致浏览器一直在寻找一个已经不存在的副本（**浏览器已设置为已删除的副本**）。启动一次已安装且已更新的 CDO：它会自动收回浏览器集成。
5. **Edge（或其他浏览器）提示“Specified native messaging host not found”，但注册表项看起来没问题？** 在 64 位 Windows 上，浏览器会先读取注册表的 32 位部分（`HKLM\Software\WOW6432Node\…`），然后才读取你在 `HKLM\Software\…` 下找到的项，并采用那里的第一个项，即使它指向一个已经不存在的副本。**测试浏览器集成** 会显示 **存在旧的注册表项：** 并给出该项：点击 **立即设置** 为你的账户创建一个自己的项，浏览器会优先读取它。当该旧项指向不存在的路径时，CDO 也会在启动时自动这样做，而面向所有用户的安装程序会将其移除。
6. 在 Linux 和 macOS 上，CDO 每次启动时都会自行设置浏览器集成：启动一次 CDO 即可。如果设置失败，**测试浏览器集成** 会说明原因，例如 **浏览器启动的帮助程序缺失**：点击 **立即设置** 会把它放回去。
7. 设置完成后重启浏览器。
8. **Zen、Helium、Brave Origin 或其他基于 Firefox 或 Chromium 的浏览器，且是你在 Linux 或 macOS 上唯一的浏览器？** 旧版本的 CDO 只会为它认识的浏览器设置浏览器集成；当前版本还认识 Brave Origin 以及 Brave、Chrome、Edge 的 Beta、Dev 和 Nightly 版本。请更新 CDO 并启动一次。
9. **Linux 上的 AppImage：** AppImage 退出后其文件就会消失，所以 CDO 会把辅助程序的副本保存在自己的数据文件夹（`~/.local/share/chiefdownloadofficer/browser-host`）中，并让浏览器指向那里。移动或重命名 AppImage 后，或 AppImage 管理器（Gear Lever、AppImageLauncher 等）移动了它之后，启动一次 CDO，让辅助程序知道该从哪里启动它。
10. **Windows 上的 Zen：** Zen 1.21.15b 及更高版本自身有一个缺陷，导致加载项无法访问其辅助程序（[zen-browser/desktop#15432](https://github.com/zen-browser/desktop/issues/15432)），任何使用辅助程序的加载项都会受影响。在 Zen 修复之前，Zen 1.21.14b 可以正常工作。

## CDO 未及时启动 {#not-running}

当 CDO 没有运行时，浏览器会为每次下载启动它并等待它。这次它等待了约 20 秒后放弃。

- 自己启动 CDO，然后重试下载。
- 首次启动、磁盘较慢或杀毒软件正在扫描 CDO 时都可能耗时这么久。下次通常会很快。
- 如果使用了 VPN 或代理程序，请允许连接到 `127.0.0.1`（你自己的计算机）：浏览器的辅助程序通过该地址访问 CDO。
- 如果 CDO 始终打不开，参见[安装程序或 CDO 无法启动](troubleshooting.md)。

## 与 CDO 的连接失败 {#host-failed}

浏览器启动了 CDO 的辅助程序，但它在回应之前就停止了。通常的安全软件造成的。

- 在杀毒软件或反恶意软件程序中允许 `chiefdownloadofficer-nmhost.exe`（位于 CDO 的文件夹中）。
- 重新安装 CDO 以恢复其文件。
- 在 Linux 上，如果 Firefox 或 Chromium 是以 Snap 安装的，参见 [Flatpak 和 Snap 浏览器](#linux-sandbox)。
- 在 Linux 上卸载了 CDO？.deb 和 .rpm 会一并删除其浏览器文件；AppImage 和 tar.gz 的文件会留在你的主文件夹中：[移除它们](getting-started.md#uninstall-linux)，扩展也要移除。

## CDO 不接受这个扩展副本 {#forbidden}

CDO 的辅助程序只服务于它自己的扩展。浏览器提示这个副本不是它认识的。

- **CDO 0.2.x 配 Chrome 应用商店中的扩展？** 商店中的副本需要更新的 CDO：0.2.x 只认识自己文件夹中的副本。请通过 **帮助 → 检查更新...** 更新 CDO。在此之前，移除商店中的副本，改为加载 CDO 文件夹中的副本（`extension\chromium`，参见[浏览器集成](browser-integration.md#chrome-edge-brave-opera-and-vivaldi)）。
- **安装了两份副本？** 打开浏览器的扩展页面（`chrome://extensions`、`edge://extensions`、`brave://extensions`），只保留一个 **Chief Download Officer**。
- **从别处来的副本？** 移除它，然后按 CDO 的 **将 Chief Download Officer 添加到您的浏览器** 窗口所示添加扩展（参见[浏览器集成](browser-integration.md)）。
- **较旧的 CDO？** 更新 CDO：较新的扩展可能有一个旧辅助程序不认识的 ID。

## 扩展比 CDO 新 {#update-app}

下载仍然可以正常进行，但扩展的部分功能需要更新的 CDO。请通过 CDO 中的 **帮助 → 检查更新...** 更新它。

如果 CDO 显示已是最新版本，你无需做任何事。扩展会通过其商店自行更新，可能会暂时领先于应用一段时间。一切照常工作，该提示会在下一个 CDO 版本中消失。

## 下载详情过大 {#too-large}

下载会把其站点的 Cookie（以及表单数据）带到 CDO。有些站点设置的 Cookie 太多，加起来超过了 CDO 接受浏览器数据的上限（1 MB）。这次浏览器保留了该下载。退出该站点再重新登录通常能减少 Cookie。

**下载所有链接** 和 **下载选中的链接** 会把长链接列表按每批最多 1 MB 分块发送，因此包含数万个链接的页面也能完整到达链接抓取器。单个链接若超过该大小，没有服务器能接受，因此无法发送：它会被跳过，其余链接仍会到达链接抓取器，并且本页面会打开说明这一点。当某个站点仅 Cookie 就占满 1 MB 时，任何链接都无法与之一起发送：请像上面那样退出该站点再重新登录。

## CDO 已连接，下载仍留在浏览器中 {#options}

扩展已连接，但 CDO 自己的设置让这次下载留给了浏览器。请在 CDO 中检查：

1. **选项 → 常规 → 使用高级浏览器集成** 已开启，并且在 **从以下浏览器捕获下载** 下勾选了你的浏览器。
2. 该文件的类型列在 **选项 → 文件类型** 中。
3. 该站点不在 **不从以下站点自动开始下载** 中，地址也不在 **不从以下地址自动开始下载** 中。
4. 文件不小于 **选项 → 文件类型** 中的 **不下载小于以下大小的文件**。
5. 对于 `.torrent` 文件：**任务 → 种子设置** 中的 **使用 Chief Download Officer 打开磁力链接和 .torrent 文件**（或 **将 .torrent 链接作为普通文件下载**）已开启。

另外检查扩展的工具栏按钮：如果 **接管此浏览器的下载任务** 处于关闭状态，所有内容都会留在浏览器中。

## 浏览器直接打开 PDF 和音乐，而不是发送给 CDO {#opened}

当这些文件类型列在 **选项 → 文件类型** 中，且 **选项 → 常规 → 按键...** 中勾选了 **同时下载浏览器会打开的文件** 时，CDO 也会接管浏览器会自行显示或播放的文件类型（PDF、MP3，也包括页面框架中的）。这需要 Chromium 浏览器（Chrome、Edge、Brave、Opera、Vivaldi）128 或更高版本，或者 Firefox。CDO 排除的站点中的内容仍会在浏览器中打开。点击链接时按住 **Alt**（Mac 上为 **Option**），即可把它留给浏览器：扩展会像普通点击一样处理它（浏览器打开或下载它，站点的机器人检查会先在标签页中运行），而不是采用浏览器自己的 Alt+点击行为——在 Chromium 浏览器和 Safari 中，后者会保存链接而不打开它。

## Chrome、Edge 或 Brave 的 YouTube 页面上没有下载视频按钮 {#store-youtube}

Chrome 应用商店中的扩展副本在 0.5.1 版本之前，在 YouTube 上不显示 **下载视频** 按钮。从 0.5.1 起会显示。你的浏览器会自行更新扩展；想更快获得，可以打开它的扩展页面并在那里更新。

没有按钮也始终可以保存视频：在 CDO 中打开 **任务 → 从页面下载视频**，粘贴视频的地址。

## 扩展无法读取此站点 {#site-access}

在 Chrome、Edge 和 Brave 中，你可以把扩展限制为只在某些站点生效（右键点击其工具栏按钮 → **此扩展程序可以读取和更改网站数据**）。在它无权读取的站点上，扩展无法传递你的登录状态，因此会把下载留给浏览器。选择 **在所有网站上**，让 CDO 可以在所有地方接管下载。

## 弹窗提示此副本是手动加载的 {#loaded-by-hand}

通过 **加载已解压的扩展程序**（Chrome、Edge、Brave、Opera、Vivaldi）或 **临时载入附加组件**（Firefox）加载的副本不会自行更新，其工具栏按钮的弹窗会说明这一点，并附有浏览器商店的链接。请从该链接添加扩展，然后在浏览器的扩展页面（`chrome://extensions`、`edge://extensions`、`about:addons`……）中移除手动加载的副本，以免浏览器同时运行两个。商店中的副本是同一个扩展，浏览器会保持它更新。

## Firefox 重启后忘记扩展 {#firefox-temporary}

通过 **临时载入附加组件**（在 `about:debugging` 中）加载的加载项会在 Firefox 关闭时被移除。请移除它，改为从[它在 addons.mozilla.org 上的页面](https://addons.mozilla.org/firefox/addon/mister-download-manager/)安装加载项：Firefox 会保留并更新它。

## Linux：Flatpak 和 Snap 浏览器 {#linux-sandbox}

以 Flatpak 或 Snap 安装的浏览器运行在沙箱中，由沙箱决定它们能否访问 CDO。

- **以 Snap 安装的 Firefox**（Ubuntu 自带的 Firefox）通过桌面门户访问 CDO，桌面门户会读取你主文件夹中的浏览器文件，以及 .deb 或 .rpm 为所有用户安装的文件。扩展第一次调用 CDO 时，桌面会询问 **允许 Firefox 启动 WebExtension 后端吗？**（针对 Chief Download Officer）：选择 **允许**。在选择了 **不允许** 之后，扩展会提示连接失败，桌面也不会再次询问；要再次被询问，请在终端中运行以下命令，然后再次使用扩展：

  `gdbus call --session --dest org.freedesktop.impl.portal.PermissionStore --object-path /org/freedesktop/impl/portal/PermissionStore --method org.freedesktop.impl.portal.PermissionStore.Delete webextensions com.chiefdownloadofficer.host`
- **以 Snap 安装的 Chromium**（Ubuntu 的 Chromium）会在其沙箱内启动 CDO 的辅助程序，而在那里它无法访问 CDO，所以 CDO 不会在 **将 Chief Download Officer 添加到您的浏览器** 中列出它。请使用 Firefox，或使用 Google Chrome 自己的 `.deb`。
- **Flatpak 浏览器**（例如 Zen 的 `app.zen_browser.zen`）无法启动 CDO 的辅助程序，所以 CDO 也不会列出它们。请通过发行版的软件包（或浏览器厂商自己的 `.deb`、`.rpm`、tarball 或 AppImage）安装浏览器，以使用浏览器集成。

## 下一步

- [浏览器集成 →](browser-integration.md)
- [故障排除 →](troubleshooting.md)
- [返回文档目录 →](README.md)
