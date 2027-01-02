# 崩溃报告

[← 返回文档目录](README.md)

如果 Chief Download Officer 意外关闭或停止响应，会打开一个 **崩溃报告** 窗口。它显示发生了什么，让你能阅读完整报告，并可以把它发送给 GitHub 上的开发者。每份报告都有助于为所有人修复这个问题。

![CDO 停止响应后的崩溃报告窗口](../images/crash-report.webp)

## 你会看到什么

- **Chief Download Officer 意外关闭**：CDO 崩溃了，或遇到内部错误而关闭。
- **Chief Download Officer 已停止响应**：其窗口 8 秒内没有应答。CDO 仍在运行，只是卡住了。**结束并重启 CDO** 会关闭卡住的副本并启动一个新副本。如果 CDO 自己恢复响应，窗口会显示这一点。

在窗口中：

1. **出现问题时您正在做什么？（可选）** 是可选的。几个字，例如“我打开了添加 URL”，会有很大帮助。
2. **报告** 显示将会发送的全部内容。如果愿意，可以先阅读它。
3. **通过 GitHub 发送**（在报告也可以自动发送的地方为 **手动发送**）会在浏览器中打开 GitHub 的 **崩溃报告** 表单，其中已预先填好内容，同时打开存放该报告的文件夹。把报告文件拖入表单，检查后提交。你需要一个 GitHub 账户。**除非你选择[自动发送报告](#sending-reports-automatically)，否则不会自动发送任何内容**。
4. 如果已经有人报告了同样的问题，窗口会显示出来（**已报告为问题 #…**）。**打开已报告的问题** 会打开该问题，并把你的报告复制到剪贴板，以便你把它作为评论添加。

其他按钮可以复制报告、打开报告所在的文件夹，或重新启动 CDO。

## 自动发送报告 {#sending-reports-automatically}

在正式发布的版本中，窗口会在 **手动发送** 旁边提供 **自动发送**。

- **自动发送** 会立即把这份报告发送给 CDO 的开发者，此后每次崩溃、卡死或内部错误报告都会在你关闭其窗口时自动发送，通过 CDO 自己的连接发送，并遵循其代理设置。离线时会等待，并在之后的某次启动时发送（最多尝试几次，持续最多 30 天）。报告由 CDO 的崩溃报告器在 GitHub 上按问题提交，每个问题一个 issue；窗口会显示 **已报告：#…** 并附上链接以便跟踪，**选项 → 常规** 中会显示最近的一份。
- **手动发送** 就是上面的浏览器方式，仅针对这份报告。
- **查看发送的内容**，位于 **报告** 旁边，会显示究竟有哪些内容会离开你的计算机，不会更多：问题出现在 CDO 代码中的位置（堆栈，使用 CDO 自己的函数名和程序文件中的位置）、问题类型、CDO 的版本、系统的名称、版本和处理器，以及绘制 CDO 窗口的方式。绝不包含文本报告、日志、崩溃数据文件、文件夹或文件名、下载地址，或你的用户名或计算机名。

开启自动报告后，**出现问题时您正在做什么？（可选）** 会随报告一起发送，但仅私下保留：只有 CDO 的开发者会读取它，且绝不会发布到 GitHub。

可随时在 **选项 → 常规 → 自动发送崩溃报告** 中开启或关闭。在版本之间构建的 CDO 副本（预发布版，或从源码构建）绝不会自动发送：它的报告仍使用浏览器方式。

## 报告包含什么

- **发生了什么：** 错误，以及它在 CDO 代码中的发生位置。
- **堆栈：** CDO 代码中崩溃或卡住的位置，以及其中每个其他部分当时在做什么。
- **CDO 最近的日志：** 例如“command AddUrl”或“window opened: add-url”。
- **系统：** CDO 的版本及安装方式、你的操作系统及其版本、处理器、语言和主题，以及你有多少个下载和队列。这些都只是数量。

它**不**包含：

- 你的下载地址或文件名；
- 你的用户名，在文件夹路径中会显示为 `~`。

如果错误信息引用了你输入的某些内容，那段文字会出现在报告中，因此发送前请先阅读。

**崩溃数据文件（`.dmp`）** 是 CDO 当时运行状态的快照。它对开发者最有帮助，但也可能包含 CDO 内存中的片段，例如下载地址、Cookie 和已保存的密码。只有在你勾选 **同时附加崩溃数据（.dmp）：可能包含地址、Cookie 和密码** 时才会附加。

## 报告保存在哪里 {#where-reports-are-kept}

在 CDO 的数据文件夹中：

- `crashes\`：每份报告（`.txt`）及其崩溃数据（`.dmp`）；
- `logs\`：CDO 的日志（`cdo.log`，较旧的日志为 `cdo.1.log` 等，每个 2 MB）。

CDO 的数据文件夹在 Windows 上是 `%APPDATA%\chiefdownloadofficer`，在 macOS 上是 `~/Library/Application Support/chiefdownloadofficer`，在 Linux 上是 `~/.local/share/chiefdownloadofficer`。在[便携模式](portable.md)下，它是程序旁边的 `data` 文件夹。

日志记录 CDO 做了什么，因此报告可以显示问题的前因。要记录更多细节，请以环境变量 `CDO_LOG=debug` 启动 CDO。

## 面向开发者

工作原理：CDO 的第二份副本，即 **监视器**，会在它旁边以 `--crash-monitor` 启动。崩溃相关代码位于 `crates/crash` 和 `crates/app/src/crash.rs`。

- **捕获问题。** 当 CDO 崩溃（Windows 异常、Linux 上的信号、macOS 上的 Mach 异常）、发生 panic 或卡死时，它会向监视器请求转储。卡死是指窗口的一帧运行超过 8 秒，由看门狗线程检测，它会忽略睡眠时间和计算机唤醒后的第一分钟（此时磁盘、网络和屏幕正在恢复）：这期间的卡顿会写入日志，只有超过这一分钟才会报告。它同时测量一帧的两个部分：CDO 处理的部分（接收到的命令、下载、队列和计划任务的时钟），这部分在最小化时也会运行；以及绘制部分；从不包括帧之间的等待，在 macOS 上也不包括系统打开或保存对话框打开的时间（macOS 在窗口线程上运行该对话框，线程会在那里等待你的回答）。看门狗还会测量窗口线程在此期间获得了多少处理器时间，报告会说明这意味着什么：它一直在运行（死循环），它等待锁或 I/O（死锁），或者它几乎没有运行普通代码，这通常是计算机太忙无法运行 CDO，或从磁盘加载太慢，最可能不是 CDO 的缺陷（这些共享一个签名 `freeze while the computer was busy`）。每份报告还会指出卡住时该帧正在做什么（托盘图标、下载进度、绘制主窗口）。当转储写入时，窗口线程已经回到事件循环，或处于隐藏窗口一帧后的暂停中，说明卡死快照时已经结束，其堆栈无法解释它；这些报告会说明这一点，并共享签名 `freeze over before the snapshot`。macOS 目前还不测量它。随后监视器从外部通过 `minidumper` 和 `crash-handler` 为每个线程写入一个 **minidump**。CDO 和监视器通过 minidumper 的 Unix 域套接字会合；在 Windows 没有该套接字的地方（Windows 7 和 8.x，以及 1803 之前的 Windows 10，[#2649](https://github.com/PointersMZX/chiefdownloadofficer/issues/2649)），它们改用 127.0.0.1 会合（`crates/crash/src/loopback.rs`），消息相同：监视器监听系统选择的端口，并把它和一个随机密钥写入你自己的临时文件夹中的文件；不先发送密钥的连接会被静默关闭，且只会转储 CDO 自己的进程。崩溃的进程永远不会写入自己的转储，Firefox、Crashpad 和 Sentry 也采用同样的做法。
- **读取转储。** 监视器使用 Mozilla 的 `rust-minidump` 读取转储。找到发布版的 Breakpad 符号时会使用它们。从源码构建时，如果以 `--features cdo-crash/native-symbols` 构建，还可以读取其旁边的原生调试信息（`.pdb`、DWARF）；发布的版本不包含该读取器，可节省几 MB。报告的 **Signature**（例如 `freeze in chiefdownloadofficer::winui::combo_edit`）在同一问题的报告中保持不变，窗口会用它搜索已有的 issue。
- **符号。** 发布构建保留行表（`debug = "line-tables-only"`），但没有任何下载包含调试信息。CI 会把它转换为 `ChiefDownloadOfficer-<version>-symbols-<platform>.zip`（每个带有自身程序的下载一个：`windows-x64`、`windows-arm64`、`windows-x86`、`linux-x86_64`、`linux-arm64`、`macos-arm64`、`macos-x86_64`）（`tools/installer/symbols.py`，使用 Mozilla 的 `dump_syms`），与发布版的其他文件一起发布。当堆栈显示裸地址时，报告窗口会获取其自身版本的 zip。
- **自动报告（[#2707](https://github.com/PointersMZX/chiefdownloadofficer/issues/2707)）。** `crates/crash/src/auto.rs` 生成 CDO 发送的小型报告，仅在用户同意时发送到其崩溃中继（`services/crash-relay`）：签名、类型、CDO 的版本和构建、系统的名称、版本和处理器、绘制方式，以及以模块名、偏移量和 CDO 自己的函数名表示的堆栈。绝不包含文本报告、其日志、转储、路径、地址、文件名，或用户或计算机的名称；形如路径、地址或电子邮件的文本会整体排除。答复保存在数据文件夹中的 `crash-reports.json` 里。报告在 `crashes\outbox\` 中等待，直到中继答复；监视器每次启动时发送等待的内容，并在报告窗口关闭后最多发送 8 秒。中继暂时无法接收的报告最多尝试 10 次，30 天后丢弃；已提交的报告列在 `crashes\reported.json` 中。窗口和选项位于 `crates/app/src/crashui.rs`、`crashsend.rs` 和 `options.rs`。`CDO_CRASH_RELAY_URL` 会把它指向测试中继（在 `services/crash-relay` 中运行 `npx wrangler dev --ip 127.0.0.1`），在测试副本中（`CDO_CRASH_TEST=1`），`CDO_CRASH_TEST_RELEASE=1` 会让构建被视为发布版。
- **处理 issue 中的 `.dmp`：**

  ```
  cargo run -p cdo-crash --bin cdo-symbolicate -- crash.dmp ChiefDownloadOfficer-<version>-symbols-windows-x64.zip
  ```

- **测试。** `cargo test -p cdo-crash` 会运行一次真实的卡死、panic 和崩溃（`examples/crashy.rs`），并检查每份报告的签名。要在应用中试用，请以 `CDO_CRASH_TEST=1` 启动 CDO，然后运行 `chiefdownloadofficer /show crash-test:freeze`（死锁；或 `spin`，窗口线程忙 12 秒；`panic`；`crash`；`abort`）。`cargo test -p cdo-app --test freeze_report -- --ignored` 会在离屏的应用副本中执行该操作，其窗口可见且最小化。
