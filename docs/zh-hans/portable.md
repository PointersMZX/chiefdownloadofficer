# 便携模式

[← 返回文档目录](README.md)

CDO 的便携版副本可以从任何文件夹运行，包括 U 盘，无需安装任何东西。

## 工作原理

`ChiefDownloadOfficer-<version>-portable.zip` 包含与安装程序相同的程序，以及 `chiefdownloadofficer.exe` 旁边名为 `data` 的文件夹。当该文件夹存在且 CDO 可以写入它时，CDO 就处于便携模式：

- 下载列表、设置、视频和图库的帮助程序（yt-dlp、ffmpeg、gallery-dl；zip 自带的 ffmpeg 位于其 `ffmpeg` 文件夹中，会在首次启动时放到那里）、种子数据、你的[主题文件](themes.md)（`data\themes`）和日志都保存在 `data` 中，而不是你的 Windows 配置文件中。
- 密码（站点登录、代理的密码、debrid 账户）也保存在 `data` 中，而不是 Windows 凭据管理器中。它们会为你的 Windows 账户加密：在另一台计算机或其他账户上，需要重新输入（并重新登录 debrid 账户）。
- 不会向注册表写入任何内容。

删除 `data` 文件夹（或使其只读），同一个副本就会像普通 zip 版一样工作：它把数据保存在 `%APPDATA%\chiefdownloadofficer` 中。

## 设置

1. 从 [Releases](https://github.com/PointersMZX/chiefdownloadofficer/releases) 下载 `ChiefDownloadOfficer-<version>-portable.zip`。
2. 把它解压到你希望 CDO 所在的位置，例如 U 盘上的 `E:\CDO`。
3. 从那里运行 `chiefdownloadofficer.exe`。

首次启动时 CDO 会询问语言；参见[语言](languages.md)。

## 有何不同

- **下载仍会保存到计算机的“下载”文件夹**，除非你更改它。要把下载留在 CDO 旁边，请在 **选项 → 保存到** 中设置每个类别的文件夹。[把 CDO 装在 U 盘上携带](guide-usb-stick.md) 说明了怎么做。
- **选项 → 常规** 中的 **开机时运行 Chief Download Officer** 是灰色的：随 Windows 启动需要注册表。
- **浏览器集成需要安装程序。** 浏览器通过注册表找到 CDO 的辅助程序，因此便携版副本无法接管浏览器的下载。请改用 **添加 URL**、剪贴板或拖放目标（参见[添加下载](adding-downloads.md)）。
- **任务 → 种子设置 → 使用 Chief Download Officer 打开磁力链接和 .torrent 文件** 确实会写入注册表，且仅针对你的 Windows 账户。要保持便携版副本不写注册表，请让它保持关闭。

## 在计算机之间移动

列表会保存每个下载的完整文件夹路径。如果 Windows 在另一台计算机上给 U 盘分配了不同的驱动器号，请检查 **选项 → 保存到**，并预期保存在旧驱动器号下的下载在驱动器号再次匹配之前会显示为缺失。当 CDO 即将保存到不存在的文件夹时，它会询问是否创建它。

在拔出 U 盘之前，请用 **任务 → 退出** 退出 CDO，以便它保存列表。

## 下一步

- [教程：把 CDO 装在 U 盘上携带 →](guide-usb-stick.md)
- [入门指南 →](getting-started.md)
- [选项 → 保存到 →](options-save-to.md)
