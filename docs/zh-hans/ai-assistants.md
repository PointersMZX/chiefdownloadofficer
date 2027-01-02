# AI 助手（MCP）

[← 返回文档目录](README.md)

CDO 自带一个 [MCP](https://modelcontextprotocol.io) 服务器 `chiefdownloadofficer-mcp`，因此支持 MCP 的 AI 助手（Claude Desktop、Claude Code、Cursor、VS Code 等）可以与正在运行的 CDO 中的下载任务配合。你用自己的话提问即可：

- “CDO 现在正在下载什么，还剩多久？”
- “今晚把 https://example.com/big.iso 下载到 D:\ISOs，先不要开始。”
- “把这个 YouTube 视频下载到 D:\Videos。”（CDO 会打开 **下载视频**，由你选择画质。）
- “暂停所有正在下载的任务。”
- “从列表中移除已完成的下载，但保留文件。”

助手会自行启动服务器；你只需告诉助手它在哪里，且只需一次。服务器通过[自动化 API](command-line.md#the-automation-api) 把每个请求传给应用，且仅限本机。

## 助手可以做什么

| 工具 | 功能 |
|---|---|
| `list_downloads` | 列出你的下载，最新的在前：文件、地址、文件夹、状态、大小、已完成多少、速度。它可以只列出某一个 id、某一种状态（排队中、正在下载、已停止、已完成、错误）、名称和地址中包含某些文本的任务，或某个类别或队列中的任务；还会报告可用的磁盘空间。 |
| `add_download` | 添加 http、https、ftp 或 ftps 地址并开始下载，或只加入队列（默认加入主队列，也可指定某个队列）。可以指定要使用的文件夹、文件名和类别，成品文件必须具有的校验和（格式与命令行 `--checksum` 相同：十六进制 MD5、SHA-1、SHA-256、SHA-512 或 CRC32，可选带名称，如 `sha256:…`），以及自定义的 Referer、User-Agent 或 Cookie 头。磁力链接会在 CDO 中打开 **添加种子**，由你选择文件。视频页面（YouTube、Vimeo、Dailymotion、TikTok、X、Instagram 等视频，即 **添加 URL** 窗口会发送到 **下载视频** 的那些）不会保存为文件：它会打开 CDO 的[**下载视频**](video.md) 窗口，并带上给定的文件夹、文件名以及 Referer、User-Agent 或 Cookie，由你选择画质并开始。为此 CDO 必须以带窗口的方式运行：以 `--headless` 启动时会提示无法做到。 |
| `download_video` | 为任意网页上的视频打开 CDO 的 **下载视频** 窗口，也包括 `add_download` 不认识的视频页面，由你选择画质并开始。 |
| `pause_downloads` | 暂停正在进行的下载。 |
| `resume_downloads` | 开始或续传已停止、排队中或失败的下载。 |
| `remove_downloads` | 从列表中移除下载并保留其文件；要求时也会删除文件。正在进行的下载必须先暂停。 |
| `start_queue` | 启动一个下载队列（默认主队列，也可按名称指定）。 |
| `stop_queue` | 停止一个下载队列（默认主队列，也可按名称指定）。 |

助手不能更改 CDO 的选项、查看你的浏览器，也不能自行开启自动化 API。

## 设置

### 1. 开启自动化 API

列出和操作下载需要使用 CDO 的自动化 API，它在开启之前处于关闭状态。在 CDO 运行时，执行一次以下命令（开启后会保持开启）：

```
chiefdownloadofficer-cli api on
```

`chiefdownloadofficer-cli api off` 会再次关闭它。没有 API 时，助手仍然可以添加下载，与 CDO 的[命令行](command-line.md#the-apps-command-line)相同。

### 2. 找到服务器

`chiefdownloadofficer-mcp` 位于应用旁边：

| 安装方式 | 服务器位置 |
|---|---|
| Windows，仅限当前用户（安装程序的默认值） | `%LOCALAPPDATA%\Programs\Chief Download Officer\chiefdownloadofficer-mcp.exe` |
| Windows，所有用户 | `C:\Program Files\Chief Download Officer\chiefdownloadofficer-mcp.exe` |
| Windows，zip 或[便携版副本](portable.md) | 其文件夹中的 `chiefdownloadofficer-mcp.exe` |
| macOS | `/Applications/Chief Download Officer.app/Contents/MacOS/chiefdownloadofficer-mcp` |
| Linux，.deb 或 .rpm | `/usr/bin/chiefdownloadofficer-mcp` |
| Linux，.tar.gz | 其文件夹中的 `chiefdownloadofficer-mcp`（AppImage 不提供它：请使用 .tar.gz） |

便携版副本的服务器会根据自身文件夹找到便携版 CDO。

### 3. 告诉你的助手

**Claude Desktop**：**设置 → 开发者 → 编辑配置** 会打开 `claude_desktop_config.json`。添加服务器，然后重启 Claude Desktop：

```json
{
  "mcpServers": {
    "chiefdownloadofficer": {
      "command": "C:\\Users\\you\\AppData\\Local\\Programs\\Chief Download Officer\\chiefdownloadofficer-mcp.exe"
    }
  }
}
```

**Claude Code**：

```
claude mcp add chiefdownloadofficer -- "C:\Users\you\AppData\Local\Programs\Chief Download Officer\chiefdownloadofficer-mcp.exe"
```

**Cursor**：与 Claude Desktop 相同的 `mcpServers` 条目，写在 `~/.cursor/mcp.json` 中（或在 Cursor 的 MCP 设置中添加）。

**VS Code**：写在 `.vscode/mcp.json` 中，或在命令面板中使用 **MCP: Add Server**：

```json
{
  "servers": {
    "chiefdownloadofficer": {
      "type": "stdio",
      "command": "C:\\Users\\you\\AppData\\Local\\Programs\\Chief Download Officer\\chiefdownloadofficer-mcp.exe"
    }
  }
}
```

使用第 2 步中的路径（在 JSON 中，每个 `\` 写作 `\\`）。其他助手也接收同样的内容：一条启动命令，不带参数。

## 给读取网站的 AI 工具

除了应用中的服务器之外，网站还通过一个 MCP 服务器卡片 [/.well-known/mcp/server-card.json](https://chiefdownloadofficer.com/.well-known/mcp/server-card.json) 向 AI 工具介绍它，并提供所有页面的 Markdown 版本（`/download.md` 与 `/download.html` 并列），以便助手了解如何设置 CDO：参见[给 AI 工具和代理](https://chiefdownloadofficer.com/agents.html)。网站上没有 MCP 服务器：服务器始终在你的计算机上、应用旁边运行。

## 隐私

CDO 本身仍然不会向任何地方发送数据：服务器只通过受令牌保护的本地通道与这台计算机上的 CDO 通信。但助手读取到的内容会交给它自己的 AI 服务：当它列出你的下载时，文件名、地址和文件夹会按照该服务的隐私条款发送给该服务。如果不希望这样，请关闭自动化 API，或从助手中移除该服务器。

## 无法工作时

| 助手说 | 该怎么做 |
|---|---|
| Chief Download Officer 未运行 | 启动 CDO。服务器无法替你启动它。 |
| 自动化 API 已关闭 | 在 CDO 运行时执行 `chiefdownloadofficer-cli api on`。 |
| CDO 未及时响应 | CDO 中可能有窗口在等你（一个问题、**添加种子**）；回答它，然后再次询问。 |
| CDO 拒绝了请求 | CDO 的通道文件来自更早的一次启动；请重启 CDO。 |
| 完全看不到这些工具 | 检查助手设置中的路径，然后重启助手。手动启动时，`chiefdownloadofficer-mcp --help` 会说明它是什么。 |
