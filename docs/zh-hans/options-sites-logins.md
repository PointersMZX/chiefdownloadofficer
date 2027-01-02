# 选项：站点登录

[← 返回选项](options.md)

**选项**的**站点登录**页面保存需要登录的站点的用户名和密码、站点要求登录时视频使用的 Cookie、你自己的 yt-dlp 设置，以及你选择信任的站点证书。打开**下载 → 选项**，点击**站点登录**选项卡（位于第二行选项卡）。

![选项的站点登录页面：带用户名的站点列表](../images/help/options-logins.webp)
*站点登录：每个站点一个用户名和密码。*

## 保存站点的密码 {#logins}

列表**服务器/站点的用户名和密码** 显示每个**站点/路径**、其**用户**和**密码**（显示为星号）。CDO 会在来自该站点的每个下载中使用该站点的登录信息。

1. 点击**新建**。
2. 输入**站点/路径**：站点（`files.example.com`），如果登录只适用于其中一部分，请带上路径（`files.example.com/team/`）。
3. 输入**用户**和**密码**，点击**确定**。

**编辑**和**移除**修改或删除所选行。在**添加 URL** 中输入的登录（**使用身份验证**）对该次下载优先。

对于 `huggingface.co`，密码是你的 Hugging Face 访问令牌，用于受限模型和数据集：CDO 会把它作为令牌发送，且只发送给 Hugging Face（用户名可任意填写；参见[模型、数据集和发布](link-grabber.md#models-datasets-and-releases)）。

![选项，站点登录：登录信息列表及其“新建”“编辑”“移除”按钮](../images/help/logins-new.webp)
*新建用于添加站点的用户名和密码。*

## CDO 保存密码的位置 {#where-passwords-are-kept}

密码（包括这里的、代理的、站点规则的以及 debrid 账户的）保存在系统的钥匙串中：Windows 凭据管理器、Linux 的密钥环（Secret Service：GNOME Keyring、KeePassXC 等）或 macOS 钥匙串；CDO 的设置中只保存引用。已锁定的密钥环不会为 CDO 解锁：此时密码保存在 CDO 的设置中，在 Windows 上为你的 Windows 账户加密，在其他系统上只有你能读取。本页面上有一行文字说明它们当前的位置。[便携版](portable.md)把它们保存在自己的设置中。它们绝不会出现在[导出的设置文件](options.md#export-and-import-settings)中。

## 下载需要登录的视频 {#cookies-for-video-sites}

**视频网站的 Cookie** 用于只有登录后才能播放的视频（YouTube 的“Sign in to confirm you're not a bot”、仅会员可看的视频）：

- **关闭**（默认）：只有在使用视频上方的按钮时，yt-dlp 才会从浏览器扩展获取 Cookie。
- **来自浏览器**：yt-dlp 会为此计算机上所选的浏览器（Firefox、Chrome、Edge、Brave、Opera、Vivaldi、Chromium、Whale；macOS 上还有 Safari）读取 Cookie，用于它查询或下载的每个视频，包括粘贴的地址。如果扩展传递了页面自身的 Cookie，则优先使用那些 Cookie。**配置文件（可选）**：配置文件的名称或其文件夹（**...** 可选择）；留空则使用上次使用的。对于未列出的基于 Chromium 的浏览器（Helium、Thorium……），请选择 Chromium 并指定其配置文件的文件夹。Chrome、Edge 和 Brave 在 Windows 上会锁定其 Cookie：Firefox 可以正常使用。
- **从文件**：yt-dlp 从你从浏览器导出的文件中获取 Cookie（Netscape 格式的 `cookies.txt`，或 JSON 导出文件；**...** 可选择），适用视频与**来自浏览器**相同。每个视频的站点只会拿到该站点自己的 Cookie。CDO 只会读取该文件（每次查询都会重新读取），从不修改或上传它；Cookie 不会离开你的计算机。

来自浏览器隐私窗口的视频从不读取这些 Cookie，重启后保留的视频也是如此：它只有其隐私窗口提供的 Cookie。参见[需要登录的站点](video.md#sites-that-want-you-signed-in)和[Cookie 文件](video.md#a-cookie-file)。

![选项，站点登录：视频网站的 Cookie——关闭、来自浏览器（含浏览器及其配置文件）或从文件](../images/help/logins-cookies.webp)
*视频网站的 Cookie：来自你的浏览器，或来自你导出的文件。*

## 使用自己的 yt-dlp 设置 {#ytdlp-config}

**使用我的 yt-dlp 配置文件** 默认关闭。勾选后，yt-dlp 还会读取它自己的配置文件（Windows 上为 `%APPDATA%\yt-dlp\config.txt`，Linux 和 macOS 上为 `~/.config/yt-dlp/config`，以及它查找的其他文件，例如主文件夹中的 `yt-dlp.conf`），用于 CDO 启动的视频、播放列表和查询，这样你的字幕、缩略图、元数据或 SponsorBlock 选择也会生效。

CDO 自己选择的大部分设置仍然优先：文件夹和文件名、画质，以及选项中设置的代理和网络适配器。CDO 还会保留 yt-dlp 自己的 HTTP、FTP 和 HLS 下载器（其他下载器如 aria2c 不会报告进度），忽略下载归档、强制覆盖以及把视频标记为已观看（否则会把所有仅查询过的视频都标记为已观看），保留分块文件（使用 `--no-part` 时，引擎的流会重新下载成双倍大小的文件），并保留常用的修正步骤。其中跳过或筛选视频的选项（`--match-filters`、`--max-filesize`、严格的 `-f`）也会生效，可能导致视频提示无法下载。在选项中设置了用户名和密码的代理会让位于文件中的 `--proxy`。

## 我信任其证书的站点 {#certificates}

**证书...** 打开**允许的证书**：你选择信任其安全证书的站点，每个都固定到该证书的 SHA-256 指纹。列表显示**站点**、它原本不受信任的**原因**（**已过期**、**尚未生效**、**不受信任**、**名称不匹配**）以及**证书 (SHA-256)**。**移除**会删除所选站点；该站点的下一次下载会再次警告。

当站点的证书未通过 CDO 的检查，而你在**安全警报**窗口中选择了**始终为此站点**时，该站点会出现在这里（**继续一次**只为该次下载信任它，**取消**则停止）。只有那张确切的证书会被信任：站点更换证书后，CDO 会再次警告。只为你了解的服务器（例如你自己的 NAS）信任证书；[疑难解答](troubleshooting.md)说明了站点证书可能失败的原因。

![允许的证书：你选择信任其证书的站点，包含原因和证书指纹](../images/help/logins-certs.webp)
*允许的证书：移除后该站点会再次警告。*

## 下一步

- [选项：账户 →](options-accounts.md)
- [所有选项页面](options.md)
