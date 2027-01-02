# Windows 7

[← 返回文档目录](README.md)

CDO 为 **Windows 7 SP1**（64 位和 32 位）提供了专门的构建版本，**从 0.6.0 版本起**：0.5.2 版本及更早的发布没有 Windows 7 文件。该构建已在 Windows 7 SP1 虚拟机上测试过（64 位英文版、32 位法文版：窗口、通知区域图标、选项、HTTPS 下载、种子、暂停与续传、安装程序及其卸载程序），尚未在带自身显卡驱动的真实电脑上测试。如果使用 Windows 7，可以提供帮助：在 [issue](https://github.com/PointersMZX/chiefdownloadofficer/issues) 中说明使用情况。

## 选择下载

[Releases](https://github.com/PointersMZX/chiefdownloadofficer/releases) 页面从 0.6.0 版本起提供 Windows 7 文件，文件名中包含 `win7` 和处理器类型：

| 文件 | 适用 |
|---|---|
| `...-setup-win7-x64.exe`、`...-portable-win7-x64.zip`、`...-win7-x64.zip` | **64 位 Windows 7 SP1** |
| `...-setup-win7-x86.exe`、`...-portable-win7-x86.zip`、`...-win7-x86.zip` | **32 位 Windows 7 SP1** |

不确定是哪种？**开始 → 右键单击“计算机” → 属性 → 系统类型** 会显示。安装程序、便携 zip 和普通 zip 与 Windows 10 和 11 的三种类型相同（[快速入门](getting-started.md#choose-a-download)）。

**帮助 → 检查更新** 会让 Windows 7 副本停留在 Windows 7 文件上：它绝不会将其更新为 Windows 10 和 11 的文件（那些文件在 Windows 7 上无法启动），反之亦然。在 Windows 10 或 11 上，请使用常规文件：它们的绘制更快（Direct3D 12），并包含以下全部功能。在 Windows 10 或 11 上启动的 Windows 7 副本会在 **检查更新** 中提供一次：**立即切换** 会用最新发布的常规副本替换它（在已安装版本上运行安装程序，或用 zip 的文件覆盖 zip 的文件），下载列表和设置保持不变。**暂不** 会保留 Windows 7 副本，且不再询问。

## Windows 7 需要什么

- **Service Pack 1。** 没有它的 Windows 7 上安装程序会拒绝运行。CDO 本身不需要其他更新：它曾在从未安装过更新的 Windows 7 SP1 上运行（其 C 运行时已内置）。
- **支持 OpenGL 2.1 或更高版本的显卡驱动程序**：来自显卡制造商（NVIDIA、AMD、Intel）的驱动程序，或来自 Windows Update 的驱动程序。Windows 7 没有 Direct3D 12，因此 CDO 只用 OpenGL 绘制窗口。Windows 自带的 OpenGL（版本 1.1，没有显卡驱动的电脑、未安装来宾工具的虚拟机或远程桌面得到的就是它）无法绘制。此时 CDO 会提供 **Mesa 的软件渲染器**（llvmpipe），与 Windows 10 和 11 在没有显卡可绘制时相同：会提示是否下载（64 位 Windows 7 上约 15 MB，32 位约 13 MB，CDO 在 GitHub 上自己的 Mesa 构建，适用于 Windows 7 及更高版本，并用 CDO 已签名的列表校验），Windows 自身的进度窗口会显示下载，随后 CDO 重新启动并用它绘制，64 位和 32 位 Windows 7 均支持。它使用处理器而不是显卡，因此窗口会慢几秒出现。选择 **否** 则改为安装显卡驱动程序。一旦有了支持 OpenGL 2.1 或更高版本的显卡驱动程序，CDO 会重新用它绘制。
- **视频页面需要一项 Windows 更新（供 yt-dlp 使用）：** 为 Windows 7 构建的 yt-dlp 需要 Windows 的两个函数（`AddDllDirectory` 和 `RemoveDllDirectory`），Windows 7 SP1 从 Microsoft 的更新 KB3063858 获得它们（或从 Windows Update 安装的 SHA-2 更新 KB4474419；KB2533623 最早引入）。CDO 查找的是这两个函数，而不是更新的编号。缺少时，首次启动的视频助手、**帮助程序...** 和 **从页面下载视频** 会说明并提供 **安装 Windows 更新**：确认后，CDO 从 Microsoft 下载中心下载适用于该 Windows 的 Microsoft 官方 KB3063858 包（64 位或 32 位，与 CDO 自身的下载无关），用内置在 CDO 中的 SHA-256 校验，并打开 Windows 自己的安装程序（Windows 更新独立安装程序），后者会请求管理员权限并显示自己的窗口。CDO 会说明其结果：已安装、需要重新启动、提示中选择了“否”，或失败原因。Windows 需要重新启动才能完成；期间 CDO 会安装 yt-dlp，重新启动后即可使用。
- **证书方面无需任何操作：** CDO 首先使用 Mozilla 的根证书（Firefox 携带的，已内置在 CDO 中）校验每个安全（HTTPS）站点的证书，只有在这些证书无法为站点担保时才使用 Windows 的（自有根证书：公司的，或杀毒软件检查 HTTPS 时的）。根证书停止更新的 Windows 7 缺少较新的根证书，例如 Let's Encrypt 的，并且每次连接都会重新下载 Windows Update 的根证书列表却无法使用，导致首次连接被拖慢 20 秒到一分钟以上；出于同样的原因，Firefox 在 Windows 7 上也用自己的根证书校验。

## Windows 7 上的不同之处

- **绘制：** 仅使用 OpenGL。**查看 → 绘制方式** 子菜单完全不存在：OpenGL 是 Windows 7 版本唯一的绘制方式，因此没有可选项。
- **视频页面：** yt-dlp 自己的 Windows 构建在 Windows 7 上已无法启动（自其 2024.11.04 版本起），因此 CDO 会下载 **为 Windows 7 构建的** yt-dlp：由 CDO 的维护者从 yt-dlp 自身源码构建，并使用修补为可在 Windows 7 上运行的 Python（并非由 yt-dlp 项目制作或支持）。这些构建未由 yt-dlp 的密钥签名，因此 CDO 只在自身已签名的列表指名时才采用，与 ffmpeg 相同：每个文件的 SHA-256 都在列表中，列表带有 CDO 发布密钥的签名，比 CDO 已使用过的列表更旧的列表会被拒绝。首次启动的 **视频助手** 步骤、**帮助程序...** 和 **从页面下载视频** 会像 Windows 10 和 11 上一样提供它（只下载 yt-dlp：ffmpeg 随 CDO 提供），CDO 会依据该列表保持其更新。**使用其他程序...** 仍可使用自己的 yt-dlp。
- **YouTube：** Node.js（CDO 在其他平台为 yt-dlp 下载的 JavaScript 运行时）自其 14 版本起已无法在 Windows 7 上运行。Windows 7 的 yt-dlp 自带 **QuickJS**（QuickJS-NG），这是可在其上运行的小型 JavaScript 运行时，位于同一文件夹并由同一列表校验，CDO 会让 yt-dlp 使用它（`--js-runtimes quickjs:<its path>`）。**帮助程序...** 会将其显示为 CDO 自己的 JavaScript 运行时；该行的 **使用其他程序...** 可换用其他运行时。
- **ffmpeg：** 它随 Windows 7 安装程序和 zip 提供，64 位和 32 位，CDO 在首次启动时将其放置到位，与 Windows 10 和 11 相同：由 CDO 的维护者从 FFmpeg 发布源码构建的小型 LGPL ffmpeg。它只使用纯净 Windows 7 SP1 自带的内容（Windows 自身的 `msvcrt.dll`，无需 Universal C Runtime），因此不需要更新，其 HTTPS 会向 Windows 7 请求 TLS 1.2（Windows 7 对不请求的程序默认关闭）。Windows 7 的 yt-dlp 也不需要 Universal C Runtime：其 C 运行时已包含在内，因此配合 KB3063858（见上文），它可以在没有 KB2999226 的 Windows 7 SP1 上运行。
- **gallery-dl：** 在两种 Windows 7 上，CDO 都下载其 32 位构建：它是仍使用可在 Windows 7 上运行的 Python 构建的版本。
- **带机器人检查的站点：** Windows 7 版本不包含类浏览器连接（站点机器人检查拒绝其自身身份时 CDO 会尝试一次）（其加密库无法在 Windows 7 上运行）。这类下载会留给浏览器，与连接失败时相同。
- **浏览器扩展** 可在 Windows 7 最后的浏览器中工作，即 Chrome 和 Edge 109 与 Firefox ESR 115（以及基于它们构建的 Supermium、r3dfox 和 Thorium），CDO 会像其他地方一样在这些浏览器中提供它（[浏览器集成](browser-integration.md)）。
- **崩溃报告** 与其他平台一样工作（[崩溃报告](crash-reports.md)）。CDO 与其崩溃监视器通过计算机内部（127.0.0.1）仅 CDO 可用的连接会合，因为 Windows 7 缺少它们在 Windows 10 和 11 上使用的那种本地连接。
- **共享和按流量计费的连接：** Windows 7 没有共享面板，因此不提供共享...，也不会告诉程序连接是否按流量计费，因此 CDO 不会在按流量计费的连接上暂停种子做种。
- **文字：** Windows 7 的 DirectWrite 缺少 CDO 经典文字绘制所用的内容，因此 CDO 自行绘制文字，与 DirectWrite 不绘制的文字相同。Windows 7 对许多文字有专属字体，而后来的 Windows 用一种字体绘制（印地语用 Mangal、古吉拉特语用 Shruti、泰米尔语用 Latha、格鲁吉亚语用 Sylfaen……），CDO 会找到每一种。

## 给开发者

Windows 7 构建使用 Rust 自带的 Windows 7 目标，`x86_64-win7-windows-msvc` 和 `i686-win7-windows-msvc`（[其页面](https://doc.rust-lang.org/nightly/rustc/platform-support/win7-windows-msvc.html)）。它们属于 tier 3：Rust 不为其提供标准库，因此需要连同程序一起从源码构建（`-Zbuild-std`），这需要 nightly 工具链及其 `rust-src`。nightly 固定在 `tools/win7/toolchain.txt` 中，并且是有意推进的：尝试较新的 nightly 时，CDO 的维护者用它构建两种处理器，检查其导入并运行测试，全部通过后通过经过审查的拉取请求推进固定版本，且只在 Windows 7 测试机上运行后才合并。构建失败不会改变任何内容：固定版本保持不变。

```
tools\win7\cargo.ps1 -Arch x64 build --release --no-default-features -p cdo-app
tools\installer\build.ps1 -Arch x64 -Windows7     # the setup and both zips, then the import check
python tools\win7\imports.py check target\x86_64-win7-windows-msvc\release\chiefdownloadofficer.exe
```

`tools/win7/cargo.ps1` 在缺少时安装固定的工具链，并传入目标和 `-Zbuild-std`。`--no-default-features` 会移除类浏览器连接。

Windows 7 的 yt-dlp 和 QuickJS 是 CDO 已签名的已校验辅助程序构建列表（`tools/release/ffmpeg-builds.txt`）中的 `helper` 行，每个文件一行：`helper yt-dlp windows7 <x86_64|x86> <version> <name> <sha256> <size> <address>`。某一处理器各行中的所有文件都会按其名称并列安装，放在各自的文件夹中（`tools/yt-dlp/<version>-<build>/`），运行的程序是 `yt-dlp.exe`。读取这些行之前版本的 CDO 会跳过它们（列表格式保持为 `cdo-ffmpeg-builds 1`）。cdo-win7-helpers 有新发布时，重新生成这些行并提交列表（发布会对列表签名）：

```
python tools/release/ffmpeg_list.py ytdlp-win7 yt-dlp-2026.12.06
```

它会下载该发布的每个文件，将每个文件与发布的 `SHA256SUMS.txt`、GitHub 自身的摘要和大小，以及 GitHub 的构建证明（`gh attestation verify`）核对，遇到任何差异或未知类型的文件都会停止（程序与库会被安装，文档只做校验）。`<name>_x86.<ext>` 是 32 位 Windows 7 的 `<name>.<ext>`，其余为 64 位的。带更多文件的发布（yt-dlp 旁边的 C 运行时）只需再次运行即可。

导入 Windows 7 没有的函数的程序在那里无法启动（“The procedure entry point ... could not be located”）。`tools/win7/imports.py check` 读取程序的导入表，对任何未被 `tools/win7/win7-imports.tsv` 列为 Windows 7 已有的函数都会失败：CDO 程序导入的每个函数，连同 Microsoft 文档中首个包含它的 Windows（“Minimum supported client”），或对文档未覆盖部分的说明。CI 会在每次构建时运行它。新的导入会让它失败，直到查证并添加（`imports.py docs` 会从 [MicrosoftDocs/sdk-api](https://github.com/MicrosoftDocs/sdk-api) 的检出中填充各行）。只有较新 Windows 才有的函数会在需要时查找（`GetProcAddress`），并附带 Windows 7 的替代方式，正如 `win32.rs` 的 `dpi_fns` 对 Windows 10 的 DPI 函数所做的那样。

有两个库自行按名称加载函数，任何导入表都不会显示：BoringSSL（类浏览器连接使用的）需要 Windows 8 的 `ProcessPrng`，缺少它就会结束程序，因此 Windows 7 构建移除了该连接（无论特性如何，`cdo_engine::browserlike::AVAILABLE` 在那里都是 false）；AWS-LC（rustls 的）在这些目标上构建时改用 `BCryptGenRandom`。因此，`imports.py check` 对任何包含名称 `ProcessPrng` 或 `bcryptprimitives` 的程序都会失败，对头部要求高于 Windows 7 的 Windows（操作系统或子系统版本高于 6.1）的程序也会失败。

windows-rs 从 Windows 8 的 `combase.dll` 链接了几个 COM 函数。windows-link（命名每个函数所在 DLL 的 crate）来自一个分支（`cdo-win7`），修补到工作区并按提交固定：它只在这些目标上改为从 `ole32.dll` 链接它们。修补无法只限定于一个目标，因此该分支的 crate 会编译进每个构建（在那里它做 windows-link 所做的事），并且 CI 会检查固定的提交持有的正是已发布的 crate 加上这一处改动而无其他（`tools/win7/check_windows_link.py`）。修补只能作用于与其自身兼容的版本，因此树中的每个 windows-link 版本都有自己的分支和固定版本：0.2.1（`cdo-win7`，用于 windows-rs 的 crate）和 0.101.0（`cdo-win7-0.101`，用于 windows-sys 0.101，CDO 自己的调用）。未修补的版本会在 `imports.py check` 中显示为 `combase.dll` 导入。
