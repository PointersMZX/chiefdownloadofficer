# 如何把 CDO 更新到最新版本？

[← 返回文档目录](README.md)

选择 **帮助 → 检查更新...**。当有新版本时，窗口会说明其中的新内容，**立即更新** 会下载它、检查它、将其放到位并重启 CDO。你的列表、设置和下载都保持不变。同一窗口中的 **每次启动时检查更新** 可让 CDO 自行检查。

## 步骤

1. 在 CDO 的主窗口中，选择 **帮助 → 检查更新...**。
2. 如果有新版本，阅读新内容，然后点击 **立即更新**。
3. CDO 下载新版本、检查它并重启。

![检查更新，此处已是最新版本，每次启动时检查更新被圈出](../images/help/howto-update.webp)
*此处显示已是最新版本；有新版本时，此窗口会显示立即更新。*

CDO 只安装由 CDO 的发布密钥签名且文件匹配的更新；其他任何内容都会被拒绝，**下载** 会改为打开 [Releases](https://github.com/PointersMZX/chiefdownloadofficer/releases) 页面。

## 根据安装方式，“立即更新”会做什么

| 你的安装方式 | “立即更新”会做什么 |
|---|---|
| Windows，安装程序 | 运行新的安装程序，不显示其窗口。为所有用户的安装会请求管理员权限。 |
| Windows，便携版或普通 zip | 替换文件夹中的程序（便携版的 `data` 文件夹会保留）。 |
| Mac | 替换“应用程序”中的应用。 |
| Linux，AppImage 或 .tar.gz | 替换 AppImage，或替换文件夹中的程序。 |
| Linux，.deb 或 .rpm | 在系统的包安装器中打开已检查的包，安装器会要求输入密码。 |
| Linux，其他包管理器的包 | 不执行任何操作：窗口会说明这一点，由系统的更新带来新版本。 |

## 我使用的是哪个版本？

**帮助 → 关于 Chief Download Officer** 会显示它。

## “来自你网络的请求过多”

CDO 向 GitHub 询问最新版本，而 GitHub 对每个互联网地址每小时只回答有限次这样的询问。在许多人共享的网络上，其他人可能把这些次数用完；CDO 此时会改为读取 GitHub 的发布页面。如果 GitHub 也拒绝了这些请求，在一小时后重试，或换一个网络。

## 更新视频辅助程序

yt-dlp、ffmpeg 以及 CDO 下载的其他辅助程序会独立于 CDO 自行保持最新：参见[为什么 CDO 无法下载 YouTube 视频？](guide-youtube-video-fails.md#2-update-yt-dlp)。

## 后续步骤

- [更新，详细说明 →](troubleshooting.md#updates)
- [如何把 CDO 迁移到新计算机？ →](guide-move-to-new-computer.md)
- [发布版本和变更内容 →](https://github.com/PointersMZX/chiefdownloadofficer/releases)
- [所有操作指南 →](how-to.md)
