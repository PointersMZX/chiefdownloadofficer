# 教程：从浏览器捕获下载

[← 返回文档目录](README.md)

设置一次扩展，之后你在 Firefox、Chrome、Edge、Brave、Opera、Vivaldi 或 Helium 中点击的每个下载链接都会交给 CDO。

## 开始之前

在 Windows 上，CDO 必须通过安装程序安装，并勾选 **设置浏览器集成（Chrome、Edge、Brave、Firefox）**。该项默认勾选。如果不确定，重新运行安装程序。便携版无法执行此操作。在 Linux 和 macOS 上，启动 CDO 一次即可：它会自行设置浏览器集成。

CDO 的 **将 Chief Download Officer 添加到浏览器** 窗口会在每次启动时打开，直到某个浏览器的扩展连接到 CDO；该窗口会为你完成下面的步骤：**添加扩展** 会在该浏览器中打开商店页面。

设置完成后，下载链接的工作流程如下：

1. ![CDO 中为浏览器里点击的文件显示的下载文件信息](../images/help/catch-file-info.webp)
   *在浏览器中点击下载链接：CDO 中打开下载文件信息。*
2. ![通过多个连接接收下载的进度窗口](../images/help/catch-progress.webp)
   *开始下载：进度窗口显示它正在接收。*
3. ![下载完成，带有打开、打开方式...、打开文件夹和关闭](../images/help/catch-complete.webp)
   *下载完成：打开文件，或打开文件夹。*

## 在 Firefox 中

1. 在 addons.mozilla.org 上打开附加组件的页面 [Chief Download Officer](https://addons.mozilla.org/firefox/addon/mister-download-manager/)，然后点击 **添加到 Firefox**。Zen 和 LibreWolf 使用同一页面。
2. Firefox 会请求确认：点击 **添加**。Firefox 会保持该附加组件为最新版本。
3. 打开一个网页并点击下载链接，例如 ZIP 或 EXE：CDO 会打开 **下载文件信息**。点击 **开始下载**。

## 在 Chrome、Edge、Brave、Opera 或 Vivaldi 中

1. 在 Chrome 网上应用店打开扩展的页面 [Chief Download Officer](https://chromewebstore.google.com/detail/mister-download-manager/ejoleppdfgjdndddcjoehopknmlglojp)，然后点击 **添加到 Chrome**。在 Edge 中按钮是 **获取**，Edge 会先请求 **允许来自其他应用商店的扩展**：点击 **允许**。
2. 浏览器会请求确认：点击 **添加扩展**。它会保持该扩展为最新版本。
3. 打开一个网页并点击下载链接，例如 ZIP 或 EXE：CDO 会打开 **下载文件信息**。点击 **开始下载**。

只要 Helium 允许下载扩展，它也会从同一页面安装：参见 [Helium](browser-integration.md#helium)。

## 不使用应用商店

当浏览器无法使用其应用商店（由组织管理的计算机，或你自己的构建版本）时，手动添加扩展：

1. 打开浏览器的扩展页面：在地址栏中输入 `chrome://extensions`、`edge://extensions` 或 `brave://extensions`。
2. 打开 **开发者模式**。
3. 点击 **加载已解压的扩展程序**。
4. 选择 CDO 文件夹内的 `extension\chromium` 文件夹。如果 CDO 是为你自己安装的，该路径是 `%LOCALAPPDATA%\Programs\Chief Download Officer\extension\chromium`；你可以把该路径粘贴到文件夹框中。
5. **Chief Download Officer** 会出现在列表中。确保它处于开启状态。
6. 打开一个网页并点击下载链接，例如 ZIP 或 EXE。
7. CDO 会打开 **下载文件信息**，而不是由浏览器下载文件。点击 **开始下载**。

你不需要先启动 CDO：如果它没有运行，它会自行启动。

## 选择 CDO 接收的内容

- **哪些文件类型：** **选项 → 文件类型 → 自动开始下载以下文件类型**。添加或移除类型，用空格分隔。
- **不接管的站点：** **选项 → 文件类型 → 不从以下站点自动开始下载**。添加站点名称，例如 `example.com`：它覆盖 `www.example.com` 及该站点的其他子域，也覆盖其页面链接到其他服务器上的文件。
- **仅限某个浏览器：** **选项 → 常规 → 从以下浏览器捕获下载**。取消勾选 CDO 应不接管的浏览器。

![选项的文件类型页面：CDO 从浏览器接收的文件类型，以及它不接管的站点](../images/help/catch-file-types.webp)
*1 CDO 接收的文件类型，2 留给浏览器的站点。*

CDO 不接收的一切都留在浏览器中。

## 下载浏览器会直接打开的链接

指向 PDF 或视频文件的链接（浏览器会自行打开）在类型被列出时也会交给 CDO。要把它留给浏览器，点击时按住 **Alt**：浏览器会像普通点击一样打开它。其他任何链接：右键点击它并选择 **使用 Chief Download Officer 下载**，它可以接收任何类型。

## 后续步骤

- [浏览器集成的详细说明（Firefox、隐私窗口、发送的内容） →](browser-integration.md)
- [如果浏览器没有把下载交给 CDO →](troubleshooting.md#the-browser-doesnt-send-downloads-to-cdo)
- [夜间下载 →](guide-download-overnight.md)
