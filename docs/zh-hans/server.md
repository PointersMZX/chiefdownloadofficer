# 在服务器上运行 CDO

在家庭服务器或 NAS（Docker、Unraid、任意 Linux 机器）上无窗口运行 Chief Download Officer，并从手机或浏览器向它发送下载：服务器会将它们下载到自己的文件夹，例如网络共享。

它与桌面上的 CDO 相同：拥有列表、类别、队列、计划任务、限速和种子。可用 [远程控制页面](remote-control.md)（从网络上的任意手机或计算机）、指向它的浏览器扩展或其命令行来控制。

> **新功能：** 服务器模式是本版本新增的。欢迎 [告诉我们使用情况](https://github.com/PointersMZX/chiefdownloadofficer/issues)。

## 使用 Docker

从 0.6.0 版本起，从 GitHub Container Registry 拉取已发布的镜像（目前仅 x86-64）：

```sh
docker pull ghcr.io/PointersMZX/chiefdownloadofficer:<version>
# or the latest release:
docker pull ghcr.io/PointersMZX/chiefdownloadofficer:latest
```

也可以从 CDO 的源码自行构建镜像：

```sh
git clone https://github.com/PointersMZX/chiefdownloadofficer
cd chiefdownloadofficer
docker build -t chiefdownloadofficer .
```

首次构建耗时较长（在小型服务器上最多一小时：整个程序作为一体进行优化）。镜像较小，约 175 MB：Debian 的精简基础镜像、CDO 的两个程序以及用于校验下载的证书。它不需要桌面库：CDO 只在打开窗口时加载这些库，而服务器从不打开窗口。

然后运行它，并为设置和下载各准备一个文件夹。请先以 CDO 将运行的用户身份创建这两个文件夹：由 Docker 创建的文件夹属于 `root`，CDO 无法使用。

```sh
mkdir -p /srv/cdo-config /srv/downloads
docker run -d --name cdo --restart unless-stopped \
  -p 8463:8463 \
  -v /srv/cdo-config:/config \
  -v /srv/downloads:/downloads \
  --user "$(id -u):$(id -g)" \
  ghcr.io/PointersMZX/chiefdownloadofficer:<version>
```

（如果自行构建了镜像，请将 `ghcr.io/PointersMZX/chiefdownloadofficer:<version>` 替换为 `chiefdownloadofficer`。）

- `/config` 保存列表、设置、证书和已配对的设备。
- `/downloads` 是文件保存的位置：每个类别在其中都有自己的文件夹（`Music`、`Video`、`Torrents`……）。可将网络共享挂载到此处，直接下载到其上。
- `--user`：拥有这些文件夹的用户（CDO 不以特定用户运行）。

[docker/compose.yml](../../docker/compose.yml) 用 Docker Compose 实现相同效果。

## 配对手机

`docker logs cdo` 会显示要打开的地址，以及在尚未配对设备时显示配对码和二维码：

```text
The remote control listens at: https://172.17.0.2:8463/
Its certificate's SHA-256 fingerprint: DE:26:7F:…
No device is paired yet. Open the address (or scan this) and enter the code 1037 1606 …
```

在容器中，CDO 找到的地址是容器自身的地址：请提供实际打开的地址，即**服务器**的地址加上发布的端口，例如 `-e CDO_REMOTE_URL=https://192.168.1.10:8463/`，日志和二维码会显示该地址。然后按 [从手机控制 CDO](remote-control.md#pair-your-phone) 所述进行配对。需要新代码时，随时可运行：

```sh
docker exec cdo chiefdownloadofficer-cli pair
```

要通过服务器的名称打开页面（`https://nas.local:8463/`），请将该名称提供给 CDO：`-e CDO_REMOTE_HOSTS=nas.local`（多个以逗号分隔）。其他名称会被拒绝，这样任何网页都无法通过自己的名称访问 CDO。

## 在 Unraid 上

[docker/unraid.xml](../../docker/unraid.xml) 是一个模板：将其复制到闪存盘上的 `/boot/config/plugins/dockerMan/templates-user/`，然后在 **Docker → 添加容器** 中选择 **chiefdownloadofficer**。它将 `/config` 映射到 `appdata`，`/downloads` 映射到某个共享，端口为 8463，并以 `nobody:users`（99:100）运行，符合 Unraid 共享的预期。镜像必须先构建（见上文），在服务器上构建或推送到所使用的镜像仓库。如果容器日志显示某文件夹属于其他用户，请一次性将其交给 `nobody:users`：`chown -R 99:100 /mnt/user/appdata/chiefdownloadofficer`。

## 不使用 Docker

在安装了 CDO 的任意 Linux 机器上（`.deb`、`.rpm`、AppImage 或 `tar.gz`）：

```sh
chiefdownloadofficer --headless --data ~/cdo-server --downloads /srv/downloads
```

| 参数 | 或环境变量 | 设置内容 |
|---|---|---|
| `--data <folder>` | `CDO_DATA_DIR` | 列表、设置、证书和已配对的设备 |
| `--downloads <folder>` | `CDO_DOWNLOADS` | 下载保存的位置（每个类别的文件夹在其内） |
| `--port <number>` | `CDO_REMOTE_PORT` | 远程控制的端口（8463） |
| `--listen <address>` | `CDO_REMOTE_LISTEN` | 侦听的地址：除非指定，否则为所有本地网络地址 |
| `--hosts <names>` | `CDO_REMOTE_HOSTS` | 除其地址外，可用于打开页面的名称 |
| | `CDO_REMOTE_URL` | 实际打开页面时使用的地址，与配对码一同显示 |
| `--categories <list>` | `CDO_CATEGORIES` | 逗号分隔的自定义类别（`Name`、`Name:EXT1 EXT2` 或 `Name:EXT1:/dir`） |
| `--aria2 on` | `CDO_ARIA2` | 供 AriaNg 和其他 aria2 程序使用的 aria2 RPC：`on`（默认关闭，[用法](aria2-rpc.md)） |
| `--aria2-port <number>` | `CDO_ARIA2_PORT` | 其端口（6800） |
| | `CDO_ARIA2_SECRET` | 其密钥（至少 16 个字符）；没有时，CDO 会生成并保存在数据文件夹的 `aria2-secret` 中，仅该用户可读（绝不打印） |
| `--aria2-network on` | `CDO_ARIA2_NETWORK` | 也接受来自本地网络的调用（在 Docker 中：发布 `-p 6800:6800` 并设置此项） |
| `--aria2-pages on` | `CDO_ARIA2_PAGES` | 其他站点的网页可以调用它（浏览器选项卡中的 AriaNg），需携带密钥 |

`Name::/dir` 给出不限制文件类型的文件夹。从列表中移除的类别仍会保留，因为它随设置一起保存。

此模式下远程控制默认开启（`CDO_REMOTE=off` 可关闭）。系统停止它时（`docker stop`、systemd、Ctrl+C）会正常停止并保存列表。它同样可在 Windows 和 macOS 上以相同方式工作。

命令行与它的通信方式与桌面 CDO 相同，使用相同的数据文件夹：`CDO_DATA_DIR=~/cdo-server chiefdownloadofficer-cli status`（先执行 `api on`）、`pair`，以及添加地址：`chiefdownloadofficer /d https://example.com/file.zip`。

## 从浏览器发送下载

在浏览器扩展的菜单中，**将下载任务发送到** 下方：

- 选择 **另一个 Chief Download Officer（服务器）**：输入服务器地址，先在该浏览器中打开一次以接受其证书，然后输入配对码（上文中的 `pair`）。
- 扩展会记住已配对的服务器：单击即可在任意已配对的服务器和 **此电脑** 之间切换，无需重新配对。切换回去时浏览器仍保持配对；单击服务器旁的 **×** 可在双方取消配对并忘记它。
- 扩展捕获的下载、链接上的 **使用 Chief Download Officer 下载**，以及 **下载所有链接** / **下载选定链接**，都会发送到服务器而不是本机。在服务器上，链接会立即添加并开始（而不是在链接抓取器中打开）。只发送匹配 CDO 捕获的文件类型（或其默认类型）的链接，每批最多 100 个链接；超出上限或其他类型的链接会被忽略，工具栏按钮的徽标和状态通知会报告发送、被拒绝或被忽略的链接数量。浏览器的 Cookie 不会发送到服务器：需要登录站点的下载会留在本机。
- 视频上方的 **下载视频** 按钮会在单击时把视频页面发送给服务器，之前不会发送任何内容：是否显示取决于本机 CDO（其选项），本机没有 CDO 时则在所有站点上显示。

## 服务器不做的操作

- 视频页面（yt-dlp）和图库需要其辅助程序，而镜像不包含它们。
- 不会打开任何窗口：会提出问题的下载（重复项、已存在的文件）采用设置中选择的方式，或者不添加。
- 不要在互联网上公开该端口；请通过 VPN 访问家庭网络。
