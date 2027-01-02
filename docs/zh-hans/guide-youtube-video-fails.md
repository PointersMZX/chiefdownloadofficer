# 为什么 CDO 无法下载 YouTube 视频？

[← 返回文档目录](README.md)

最常见的原因是站点发生了变化，而读取视频页面的辅助程序 yt-dlp 需要更新到最新版本。CDO 会自行更新它，并在视频失败后用更新的版本再试一次；要立即检查，打开 **任务 → 从页面下载视频**，点击 **帮助程序...**，再点击 **检查更新**。YouTube 还需要 JavaScript 运行时（Node.js），部分视频还需要你登录。

## 1. 阅读消息

将鼠标指向列表中该下载的 **状态**，或打开其进度窗口：其中会显示 yt-dlp 的消息。常见的有：

| 消息内容 | 该怎么做 |
|---|---|
| *Unable to extract*、*HTTP Error 403*、*Requested format is not available* | 更新 yt-dlp（第 2 步）。 |
| *YouTube needs a JavaScript runtime to list its video qualities* | 安装 Node.js（第 3 步）。 |
| **此视频需要登录**，或 YouTube 的 *Sign in to confirm you're not a bot* | 传递你的登录状态（第 4 步）。 |
| **此页面上没有可下载的视频** | 检查地址是否为视频自身的页面，而不是频道或搜索结果。 |

## 2. 更新 yt-dlp {#2-update-yt-dlp}

1. 打开 **任务 → 从页面下载视频**。
2. 点击 **帮助程序...**。
3. 点击 **检查更新**。每个帮助程序随后会显示 *已是最新版本*，或下载其更新版本。帮助程序行中的 **更新** 会立即获取其最新版本。
4. 再次尝试该视频。

![从页面下载视频，帮助程序... 按钮被圈出](../images/help/howto-video-helpers-update.webp)
*帮助程序... 会打开帮助程序窗口，其中有检查更新。*

CDO 也会自行执行此操作：它会在启动几秒后以及每隔几小时检查 yt-dlp，当视频因通常意味着 yt-dlp 过期的错误而失败时，它会立即查找更新版本并再次尝试该视频一次。同一窗口中的 **自动保持 CDO 帮助程序为最新版本** 用于开启或关闭此功能。

如果你通过 **使用其他程序...** 选择了自己的 yt-dlp 副本，CDO 不会更新它：运行 `yt-dlp -U`，或使用包管理器更新，或点击 **使用 CDO 自带的副本** 让 CDO 保持其为最新版本。

## 3. 安装 JavaScript 运行时

YouTube 把大部分视频画质隐藏在一些小谜题后面，yt-dlp 需要 JavaScript 运行时来解开它们。没有运行时，画质列表会很短，或者查找失败。点击 CDO 消息旁的 **安装 Node.js**，或在 **帮助程序...** 窗口中点击它。计算机上已有的 Node.js、Deno、QuickJS 或 Bun 也可以使用。

## 4. 传递你的登录状态

部分视频只有登录后才能播放（年龄限制视频或会员专享视频，以及 YouTube 的机器人检查）。使用浏览器中视频上方的 **下载视频** 按钮：它会传递你的登录状态。或者让 yt-dlp 读取浏览器的 Cookie：参见[如何下载需要登录的视频？](guide-video-signed-in.md)。

## 仍然不行？

- 受 DRM 保护的视频（大多数付费流媒体服务）无法下载，CDO 也不会尝试。
- 如果 yt-dlp 本身无法安装或更新（例如网络阻止了 GitHub），参见[为什么安装 yt-dlp 会超时？](https://chiefdownloadofficer.com/faq/helper-install-timeout.html)。
- 使用 **帮助 → 报告问题**，并附上页面的地址。

## 后续步骤

- [如果视频无法下载：所有消息 →](video.md#if-a-video-wont-download)
- [如何选择视频的画质、MKV 或仅声音？ →](guide-video-quality-format.md)
- [从页面下载视频 →](guide-video-from-page.md)
- [所有操作指南 →](how-to.md)
