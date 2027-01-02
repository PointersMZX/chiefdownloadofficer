# 将 CDO 用作 aria2 RPC 服务器

[← 返回文档目录](README.md)

许多程序都知道如何通过 JSON-RPC 接口将下载交给 **aria2**：AriaNg 和其他 Web 前端、专为向 aria2 发送下载而制作的浏览器扩展、NAS 面板、脚本和用户脚本。CDO 应答相同的调用，因此它们都能在不做任何修改的情况下将下载发送给 CDO：只需提供 CDO 的地址和密钥，而不是 aria2 的。

以这种方式添加的下载与 CDO 中的其他下载相同：它进入其类别（及其文件夹），显示在列表中，遵循限速和队列，并在完成时通知。磁力链接或 `.torrent` 文件会成为列表中的一个种子。

## 开启

**选项 → 远程 → aria2 RPC 服务...**：

![选项：远程，aria2 RPC](../images/options-aria2.webp)

- **应答 aria2 RPC 调用**（默认关闭）。
- **端口** — 默认 6800，即 aria2 自己的端口，其程序首先尝试的端口。如果 aria2 本身在这台计算机上运行，请换一个端口（或停止 aria2）：端口被占用时窗口会说明。
- **也接受来自本地网络的调用（“远程”中的“监听地址”）** — 关闭时，只有本机的程序可以调用（`127.0.0.1`）。开启时，本地网络上的设备也可以，使用 **选项 → 远程 → 监听地址** 中所选的地址（除非选择了某个地址，否则为所有私有本地网络地址）。绝不会在互联网可直接到达的地址上开启。
- **允许网页使用它（浏览器选项卡中的 AriaNg）** — 关闭时，程序、脚本和浏览器扩展可以调用 CDO，但其他站点的网页不能（如同未加 `--rpc-allow-origin-all` 的 aria2）。要使用浏览器选项卡中的 AriaNg，请勾选它。
- **密钥** — 每次调用都要携带的内容，即 aria2 的“RPC secret token”。CDO 首次会生成一个较长的随机密钥；**复制密钥** 会复制它，**新建密钥** 会再生成一个（之后程序需要使用新密钥），也可以输入自己的（至少 16 个字符，不含空格）。
- **地址** — 提供给程序的内容：`http://127.0.0.1:6800/jsonrpc`（或用于 WebSocket 的 `ws://127.0.0.1:6800/jsonrpc`）。从其他设备访问时，请使用这台计算机的本地网络地址代替 `127.0.0.1`。

单击选项中的 **确定** 后更改生效。

在没有窗口的服务器上（[在服务器上运行 CDO](server.md)），相同的设置来自环境变量：`CDO_ARIA2=on`、`CDO_ARIA2_PORT=6800`、`CDO_ARIA2_SECRET=…`、`CDO_ARIA2_NETWORK=on` 和 `CDO_ARIA2_PAGES=on`（或 `--aria2 on`、`--aria2-port`、`--aria2-network on`、`--aria2-pages on`）。没有 `CDO_ARIA2_SECRET` 时，CDO 会生成密钥（或保留之前生成的密钥），并将其写入数据文件夹中的 `aria2-secret` 文件，仅该用户可读；启动时会说明该文件的位置，绝不输出密钥本身（服务器的输出常会进入其他人可读的日志）。在 Docker 中，发布端口（`-p 6800:6800`）并设置 `CDO_ARIA2_NETWORK=on`：容器自身的地址就是本地网络地址。

## AriaNg

[AriaNg](https://github.com/mayswind/AriaNg) 是一个控制 aria2 的网页。要让它指向 CDO：

1. 在 CDO 中勾选 **应答 aria2 RPC 调用** 和 **允许网页使用它**，然后单击 **确定**。
2. 在 AriaNg 中打开 **AriaNg Settings**，然后打开 **RPC** 选项卡（顶部为 `127.0.0.1`），并设置：
   - **Aria2 RPC Address**：`127.0.0.1`，端口 `6800`（CDO 的），路径 `jsonrpc`
   - **Aria2 RPC Protocol**：`WebSocket`（或 `HTTP`）
   - **Aria2 RPC Secret Token**：CDO 的密钥（**复制密钥**）
3. 重新加载页面。AriaNg 会显示 CDO 的下载，其 **新建** 会添加到 CDO。

AriaNg 显示 CDO 的列表：正在下载、等待和暂停的，以及已完成、失败或被移除的。暂停、续传和移除作用于 CDO 的下载；CDO 对所有下载的限速和对主队列同时下载数量的限制，分别是 AriaNg 的 **Global Download Speed Limit** 和 **Max Concurrent Downloads**。其 **Aria2 Status** 页面显示版本为 1.37.0，并在功能中显示 **Chief Download Officer** 及其版本。

## 为 aria2 制作的浏览器扩展

将浏览器下载发送给 aria2 的扩展（例如适用于 Chrome 和 Edge 的 Aria2 Explorer）以相同方式发送给 CDO：在扩展设置中，将 RPC 地址设为 `http://127.0.0.1:6800/jsonrpc`，密钥设为 CDO 的密钥。扩展从其自身的扩展源发起调用，因此不需要 **允许网页使用它**。

CDO 自己的浏览器扩展能为 CDO 做的事情比这些扩展更多：它会传递下载所需的 Cookie 和页面、浏览器自身的下载（CDO 接管后），以及视频和链接列表。见 [浏览器集成](browser-integration.md)。

## 脚本

每次调用都是发送到该地址的 JSON-RPC 2.0 请求，密钥在最前面，格式为 `token:<secret>`：

```sh
curl -s http://127.0.0.1:6800/jsonrpc -d '{"jsonrpc":"2.0","id":"1","method":"aria2.addUri",
  "params":["token:YOUR-SECRET",["https://example.com/big.iso"],{"dir":"D:\\ISO","split":"8"}]}'
```

```python
import json, urllib.request

def aria2(method, *params):
    body = {"jsonrpc": "2.0", "id": "1", "method": method,
            "params": ["token:YOUR-SECRET", *params]}
    req = urllib.request.Request("http://127.0.0.1:6800/jsonrpc", json.dumps(body).encode())
    return json.load(urllib.request.urlopen(req))["result"]

gid = aria2("aria2.addUri", ["https://example.com/big.iso"])
print(aria2("aria2.tellStatus", gid, ["status", "completedLength", "totalLength"]))
```

批处理（请求数组）和 `system.multicall` 的用法与 aria2 相同；GET 形式（`/jsonrpc?method=…&id=…&params=<Base64>`）也可以，但 JSONP（`jsoncallback`）不行。

## CDO 应答的内容

| 方法 | CDO 的操作 |
|---|---|
| `aria2.addUri` | 添加一个下载（http、https、ftp、ftps）或磁力链接；有多个地址时，CDO 从第一个下载。 |
| `aria2.addTorrent` | 添加一个 `.torrent` 文件（Base64），最大 10 MB。 |
| `aria2.pause`, `forcePause`, `pauseAll`, `forcePauseAll` | 暂停正在运行的下载；等待中的下载会离开队列，直到被恢复。 |
| `aria2.unpause`, `unpauseAll` | 重新启动已暂停的下载。 |
| `aria2.remove`, `forceRemove` | 将下载从 CDO 的列表中移除，文件保留（正在运行的会先停止）。其结果保持为 `removed`，直到被清除。 |
| `aria2.tellStatus`, `tellActive`, `tellWaiting`, `tellStopped`, `getFiles`, `getUris`, `getServers`, `getPeers`, `getGlobalStat` | CDO 的下载和数值，采用 aria2 的形式（`keys` 以及 `tellWaiting` / `tellStopped` 的分页，按 aria2 接受的方式）。`getPeers` 返回空列表。 |
| `aria2.getOption`, `changeOption` | 下载的文件夹、名称、连接数和限速；更改连接数在下次启动时生效，更改限速立即生效。 |
| `aria2.getGlobalOption`, `changeGlobalOption` | CDO 对新下载的文件夹、连接数、所有下载的限速，以及主队列的同时下载数（后两者可更改）。 |
| `aria2.purgeDownloadResult`, `removeDownloadResult` | 从 aria2 的视图中清除已完成、失败和已移除的下载；CDO 的列表保留已完成和失败的。 |
| `aria2.getVersion`, `getSessionInfo`, `saveSession`, `system.listMethods`, `system.listNotifications` | 与 aria2 相同（CDO 自行保存其列表）。 |

在 WebSocket 上，CDO 会发送 aria2 的通知：`aria2.onDownloadStart`、`onDownloadPause`、`onDownloadStop`、`onDownloadComplete`、`onDownloadError` 和 `onBtDownloadComplete`（已完成并继续做种的种子），在变更后一秒内发送。

添加操作接受的选项，按 aria2 的写法：

| 选项 | 在 CDO 中 |
|---|---|
| `dir`, `out` | 文件夹（完整路径）和文件名（普通名称：其中的文件夹会被去掉）。 |
| `header` | 随下载请求发送的标头（包括 `Cookie: …`）；`Referer` 或 `User-Agent` 标头按相应字段发送。 |
| `referer`, `user-agent` | 随其请求发送（`referer` 为 `*`：地址本身）。 |
| `split`, `max-connection-per-server` | 其连接数（两者中较小者），受 CDO 的限制（32，选项允许更多时为 128）。 |
| `all-proxy`, `http-proxy`, `https-proxy` | 其自己的 HTTP 代理，代替选项中的代理。 |
| `max-download-limit` | 其自己的限速。 |
| `pause` | 以暂停状态添加。 |
| `select-file` | 要下载的种子文件（`1,3-5`）。 |
| `checksum` | 完成文件必须具有的校验和（`sha-256=…`、`sha-1`、`sha-512`、`md5`）。 |
| `gid` | 它获得的 GID。 |

aria2 自身的其他所有选项都会被接受，并交由 CDO 的设置处理；aria2 不认识的名称会被拒绝，与 aria2 相同。

## 与 aria2 的不同之处

- **GID。** 以这种方式添加的下载会保留给定的 GID（CDO 将其与列表一起保存，因此重启后相同）。CDO 的其他下载也有 GID，由其列表中的位置生成（`6d646d…`）。当只有一个下载以其开头时，GID 的前几位就足够。
- **状态。** 正在下载（以及正在做种的种子）为 `active`；在队列中等待或稍后添加的为 `waiting`；已停止的为 `paused`；然后是 `complete`、`error` 和 `removed`。
- **不应答的：** `aria2.addMetalink`、`changePosition`、`changeUri`、`shutdown` 和 `forceShutdown`（不会通过 RPC 关闭 CDO）。调用它们的程序会得到 aria2 的“未找到方法”。
- **清除结果** 只会对 aria2 的程序隐藏它们，隐藏的条目在重启后仍然隐藏；已完成或失败的下载会留在 CDO 的列表中，直到在那里将其移除。
- **全局选项** 中 CDO 用不到的部分（aria2 的日志、其会话文件、为每个下载新建文件夹）会被接受并忽略。
- **隐私窗口的下载** 不会显示给 aria2 的程序。
- **Android 应用的 Google Play 版** 无论由谁发送地址都不会从 YouTube 下载：这类添加会被拒绝。

## 安全

**密钥即对下载的完全控制权。** 拥有它的人可以添加下载（到 CDO 的文件夹，或对本机程序而言是任意文件夹）、暂停和移除下载、更改限速和同时下载数，并查看列表中的每个下载及其完整地址：包括已签名链接的查询参数（其令牌、其签名）。只有隐私窗口的下载永远不会显示。只把它交给信任的程序，如同密码一样；若可能已泄露，请生成新密钥（**新建密钥**）。

- **默认关闭。** 在勾选 **应答 aria2 RPC 调用** 之前不会侦听任何内容。
- **每次调用都需要密钥。** 每次调用都必须携带密钥（`token:<secret>`），`system.multicall` 内的每次调用也一样；只有 `system.listMethods` 和 `system.listNotifications` 不需要，因为它们不透露任何关于你的信息。密钥错误或缺失时会应答 `Unauthorized`，且同一请求中不会读取其他密钥（批处理或多重调用只尝试一个密钥，而不是数百个）。密钥错误后，该地址发出的内容在一秒内都不会被读取；本机上的网页单独计算，因此猜测的网页只会拖慢自己。所有调用方合计每秒最多 10 个错误密钥。输入的密钥至少需要 16 个字符。
- **仅限本机，除非允许本地网络。** 它侦听 `127.0.0.1`；允许本地网络时，也侦听远程控制的本地网络地址，绝不会同时侦听所有地址，因此互联网可到达的网卡绝不会被意外打开。不要在路由器上转发其端口：从外部访问请使用 VPN。
- **排除网页。** 请求必须发送到本机的某个名称或地址，因此将自身名称指向本机的网页（DNS 重绑定）会被拒绝。其他站点的网页不能调用它，也不能读取其应答，除非勾选 **允许网页使用它**；即使如此，也需要密钥。不应答 JSONP。WebSocket 必须在 10 秒内发送带密钥的调用，否则会被关闭；只有在此之后才会告知它下载情况。
- **文件夹。** 本机程序可以选择任意文件夹，与 CDO 的命令行相同，但网络共享（`\\server\share`）只有在它是 CDO 的下载文件夹之一时才可以。其他调用方（网页、浏览器扩展、本地网络上的设备）只能选择 CDO 的下载文件夹或其中的文件夹，绝不能选择网络共享或 `\\?\` 路径。文件名始终是普通名称。
- **不运行任何内容。** aria2 中在下载开始或结束时运行命令的选项（`on-download-complete` 等）会被接受但从不运行；写入文件的选项（`log`、`save-session`）会被忽略。
- **应答中不含隐私内容。** 应答从不包含下载的标头或 Cookie，地址中的密码会被去掉（其查询参数不会：见上文）。
- **限制。** 来自本机的请求最大 16 MB，来自本地网络的最大 4 MB，在读取前按长度拒绝；同时读取少量请求，每个在 30 秒内完成；包含过多 JSON 值的请求（或超过 256 次调用的批处理）在解析前被拒绝；WebSocket 消息最大 2 MB（更大的 `.torrent` 文件通过 HTTP 发送），同时最多打开 16 个 WebSocket；空闲 30 秒的连接会被关闭。任何不符合 JSON-RPC 的内容都会以错误应答，绝不会被接受。
- **磁盘上的密钥** 与其他密码一样保存在系统密钥链中（Windows 凭据管理器、Secret Service、macOS 钥匙串）。没有窗口且自行生成密钥的服务器，将其保存在数据文件夹的 `aria2-secret` 中，仅其用户可读。

另见：[命令行与自动化](command-line.md) 了解 CDO 自己的自动化 API，以及 [从手机控制 CDO](remote-control.md)。
