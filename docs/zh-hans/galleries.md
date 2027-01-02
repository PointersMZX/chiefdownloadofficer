# 图库

CDO 借助 [gallery-dl](https://codeberg.org/mikf/gallery-dl) 下载图库中的图片（Wikimedia Commons 分类、Flickr 相册、DeviantArt 图库、Imgur 相册等），gallery-dl 是一个能读取数百个站点的免费程序。与用于视频的 yt-dlp 类似，它是一个可选的帮助程序：CDO 会在你第一次需要时安装它，或者使用你自己的副本。

## 下载图库

1. 点击 **添加 URL** 并粘贴图库的地址，例如 `https://commons.wikimedia.org/wiki/Category:Featured_pictures_of_birds`。
2. CDO 会打开 **下载图库**，而不是把页面作为文件下载。第一次时，点击 **安装 gallery-dl**。（也可以在第一次使用图库之前安装：**帮助程序...** → **安装 gallery-dl**。）
3. gallery-dl 在你的计算机上检查该地址，不会联网。当这一行显示 **gallery-dl 可以下载此图库的文件。** 时，就准备好了。
4. 检查 **保存到**（默认为常规类别的文件夹）。图片会保存到其中的一个单独文件夹中，以图库的名称命名。
5. 可选：在 **文件数上限** 中输入一个数字，只下载站点列出的前几个文件。在大多数站点上，这些是最新的。留空则下载全部。
6. 点击 **立即下载**，或点击 **稍后** 将其加入列表而不开始下载。

![下载图库：图库的地址、提示安装 gallery-dl、文件保存的文件夹以及最多下载多少个](../images/help/galleries-window.webp)
*下载图库：第一次时，先安装 gallery-dl；然后检查“保存到”并点击“立即下载”。*

图库在列表中占一行。其大小会随着图片到达而增长，日志会说明保存了多少张。每张图片都会像任何下载一样标记为来自互联网。

## 图片如何下载

gallery-dl 列出图库中的图片：每张图片来自哪里，以及在文件夹中获得什么名称。随后 CDO 自己的下载器会把它们下载下来，每次 4 张（当站点回复繁忙时会减少，例如 Wikimedia），并遵循你的速度限制（更改会立即生效），进度窗口的连接表会显示每一张。之后 gallery-dl 照常运行：它发现这些图片已经存在，只获取 CDO 无法获取的内容，例如来自需要登录或需要自己请求头的站点的图片。日志会说明各自保存了多少张。

比 1.32 更旧的 gallery-dl（常见于 Linux 发行版）无法以这种方式列出图片：它会像以前一样自己下载全部图片，每秒一张。

## 稍后获取新图片

再次启动已完成的图库（**续传**），只获取其文件夹中还没有的图片。已存在的图片会被跳过。

## 停止、删除

- **停止** 会结束 CDO 对图片的下载，以及 gallery-dl 和它启动的所有内容。已保存的图片会保留。
- **删除** 会把图库从列表中移除。其文件夹和图片会保留，即使你勾选了删除文件的框：如果想删除，请自己删除该文件夹。

## 哪些地址会打开图库窗口

添加 URL 会把以下地址发送到图库窗口：
- Wikimedia Commons 分类；
- Flickr 摄影师和相册；
- DeviantArt 和 ArtStation 图库；
- Imgur 相册；
- Pixiv 艺术家和作品；
- Pinterest 面板和图钉；
- Danbooru 和 Gelbooru 搜索；
- Tumblr 博客；
- Bluesky 个人资料。

图片自己的地址（以 `.jpg` 或 `.png` 结尾）仍会像以前一样作为文件下载。

## gallery-dl 本身

- **来源：** CDO 从 Codeberg 上的 gallery-dl 发布页下载它。只有当发布的校验和列表由 gallery-dl 作者的密钥（固定在 CDO 中）签名，并且程序与列表匹配时，CDO 才会接受它。它会像更新 yt-dlp 一样自行保持更新（[保持更新](video.md#helper-updates)）：当图库因 gallery-dl 的 *unexpected error* 失败时，CDO 会立即查找更新的 gallery-dl 并重试。它会保留上一个版本，并且绝不会自行回退到更旧的版本。在 Windows 上（32 位 Windows 使用 gallery-dl 的 32 位构建，Windows on ARM 使用其 x64 构建，Windows 11 以转译方式运行它）和 Linux 上（x86-64），CDO 会安装它；在 macOS 和 ARM 上的 Linux 上，请通过系统软件包、Homebrew（`brew install gallery-dl`）或 pip 安装。
- **系统自带的副本：** 在 CDO 自带 gallery-dl 的地方（Windows 和 Linux x86-64），它会使用自带的副本，只有在 **帮助程序...** 中用 **使用其他程序...** 选择时，才会使用你计算机上的 gallery-dl。在 CDO 没有自带副本的 macOS 和 ARM 上的 Linux 上，CDO 会在你的 `PATH` 和常用包管理器文件夹（包括 Homebrew 的）中查找，并由你的包管理器保持更新。
- **你自己的副本：** **帮助程序...**（位于图库窗口或视频窗口）会列出 yt-dlp、ffmpeg 和 gallery-dl，**使用其他程序...** 会让你为每个程序使用自己的副本而不是 CDO 的。
- **如何请求：** gallery-dl 和 CDO 的下载器都以 CDO 的身份向站点请求；CDO 每次获取 4 张图片，而 gallery-dl 对剩余部分每秒最多一张。Wikimedia 的服务器会拒绝请求过快或不带名称的工具。gallery-dl 不使用你的任何配置文件。
- **网络适配器：** 选择网络适配器时（**选项 → 代理/SOCKS → [网络适配器](options-proxy.md#network-adapter)**），图库也会通过它访问，就像视频页面一样：CDO 为 gallery-dl 提供一个在本机上的代理，通过适配器打开每个连接，并使用你选择的 DNS 解析名称。当适配器断开时，图库会和其他下载一起停止；不会有任何内容通过你的普通连接发出。
- **Linux 发行版自带的 gallery-dl：** 你的发行版提供的版本也可以使用，从 1.20（Ubuntu 22.04）起。自行找到时，它只会获得这些版本都知道的选项；在 **帮助程序...** 中选择时，会获得其版本知道的选项。比这更旧的版本（Debian 11 的 1.17）在选择时会被拒绝，并说明 CDO 需要哪个版本；自行找到时，它的图库会失败，解决方法是 **使用 CDO 自带的副本**。

## 命令行

- `install-gallery-dl` 安装或更新 gallery-dl，验证方式相同。
- `gallery-get URL [-o folder] [--limit N]` 把图库下载到以图库命名的文件夹中。参见[命令行和自动化](command-line.md)。
