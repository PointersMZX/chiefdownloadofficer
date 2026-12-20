# AI assistants (MCP)

[← Back to docs index](README.md)

CDO comes with an [MCP](https://modelcontextprotocol.io) server, `chiefdownloadofficer-mcp`, so an AI assistant that supports MCP (Claude Desktop, Claude Code, Cursor, VS Code and others) can work with the downloads in your running CDO. You ask in your own words:

- "What is CDO downloading right now, and how long is left?"
- "Download https://example.com/big.iso to D:\ISOs tonight, don't start it yet."
- "Download this YouTube video to D:\Videos." (CDO opens **Download video** for you to pick the quality.)
- "Pause everything that's downloading."
- "Remove the finished downloads from the list but keep the files."

The assistant starts the server itself; you only tell the assistant where it is, once. The server passes each request to the app through its [automation API](command-line.md#the-automation-api), on this computer only.

## What the assistant can do

| Tool | What it does |
|---|---|
| `list_downloads` | Lists your downloads, newest first: file, address, folder, status, size, how much is done, speed. It can list only one id, only one status (Queued, Downloading, Stopped, Complete, Error), only names and addresses that contain some text, or only one category or queue; reports available disk space too. |
| `add_download` | Adds an http, https, ftp or ftps address and starts it, or only queues it (into the main queue by default, or a designated queue). It can say which folder, file name and category to use, the checksum the finished file must have, in the same form as the command line's `--checksum` (hex MD5, SHA-1, SHA-256, SHA-512 or CRC32, optionally named, e.g. `sha256:…`), and a custom Referer, User-Agent, or Cookie header. A magnet link opens **Add torrent** in CDO, for you to choose the files. A video's page (a YouTube, Vimeo, Dailymotion, TikTok, X, Instagram or other video, the ones the **Add URL** window sends to **Download video**) isn't saved as a file: it opens CDO's [**Download video**](video.md) window with the folder, file name and Referer, User-Agent or Cookie given, for you to pick the quality and start it. CDO has to run with its window for that: started with `--headless`, it says it can't. |
| `download_video` | Opens CDO's **Download video** window for the video on any web page, also one `add_download` doesn't know as a video's page, where you pick the quality and start it. |
| `pause_downloads` | Pauses running downloads. |
| `resume_downloads` | Starts or resumes stopped, queued or failed downloads. |
| `remove_downloads` | Removes downloads from the list and keeps their files, or deletes the files too when asked. A running download must be paused first. |
| `start_queue` | Starts a download queue (the main queue by default, or by name). |
| `stop_queue` | Stops a download queue (the main queue by default, or by name). |

The assistant can't change CDO's options, see your browser, or turn the automation API on by itself.

## Set it up

### 1. Turn on the automation API

Listing and acting on downloads needs CDO's automation API, which is off until you turn it on. With CDO running, run this once (it stays on):

```
chiefdownloadofficer-cli api on
```

`chiefdownloadofficer-cli api off` turns it off again. Without the API, the assistant can still add downloads, the same as CDO's [command line](command-line.md#the-apps-command-line).

### 2. Find the server

`chiefdownloadofficer-mcp` is next to the app:

| You installed | The server |
|---|---|
| Windows, for you only (the installer's default) | `%LOCALAPPDATA%\Programs\Chief Download Officer\chiefdownloadofficer-mcp.exe` |
| Windows, for everyone | `C:\Program Files\Chief Download Officer\chiefdownloadofficer-mcp.exe` |
| Windows, a zip or [portable copy](portable.md) | `chiefdownloadofficer-mcp.exe` in its folder |
| macOS | `/Applications/Chief Download Officer.app/Contents/MacOS/chiefdownloadofficer-mcp` |
| Linux, the .deb or .rpm | `/usr/bin/chiefdownloadofficer-mcp` |
| Linux, the .tar.gz | `chiefdownloadofficer-mcp` in its folder (the AppImage doesn't expose it: use the .tar.gz) |

A portable copy's server finds the portable copy's CDO by itself, from its own folder.

### 3. Tell your assistant

**Claude Desktop**: **Settings → Developer → Edit Config** opens `claude_desktop_config.json`. Add the server, then restart Claude Desktop:

```json
{
  "mcpServers": {
    "chiefdownloadofficer": {
      "command": "C:\\Users\\you\\AppData\\Local\\Programs\\Chief Download Officer\\chiefdownloadofficer-mcp.exe"
    }
  }
}
```

**Claude Code**:

```
claude mcp add chiefdownloadofficer -- "C:\Users\you\AppData\Local\Programs\Chief Download Officer\chiefdownloadofficer-mcp.exe"
```

**Cursor**: the same `mcpServers` entry as Claude Desktop's, in `~/.cursor/mcp.json` (or add it in Cursor's MCP settings).

**VS Code**: in `.vscode/mcp.json`, or **MCP: Add Server** in the command palette:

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

Use the path from step 2 (in JSON, every `\` is written `\\`). Other assistants take the same thing: a command to start, no arguments.

## For AI tools that read the website

Separately from the server in the app, the website describes it for AI tools in an MCP server card, [/.well-known/mcp/server-card.json](https://chiefdownloadofficer.com/.well-known/mcp/server-card.json), and has every page in Markdown (`/download.md` beside `/download.html`), so an assistant can read how to set CDO up: see [For AI tools and agents](https://chiefdownloadofficer.com/agents.html). There is no MCP server on the website: the server always runs on your computer, next to the app.

## Privacy

CDO itself still sends nothing anywhere: the server talks only to the CDO on this computer, over the token-protected local channel. But what the assistant reads, it passes to its own AI service: when it lists your downloads, their file names, addresses and folders go to that service, under that service's privacy terms. Turn the automation API off, or remove the server from the assistant, when you don't want that.

## When it doesn't work

| The assistant says | What to do |
|---|---|
| Chief Download Officer isn't running | Start CDO. The server can't start it for you. |
| The automation API is off | Run `chiefdownloadofficer-cli api on` with CDO running. |
| CDO didn't answer in time | A window in CDO may be waiting for you (a question, **Add torrent**); answer it and ask again. |
| CDO refused the request | CDO's channel file is from an earlier start; restart CDO. |
| The tools don't show up at all | Check the path in the assistant's settings, and restart the assistant. Started by hand, `chiefdownloadofficer-mcp --help` says what it is. |
