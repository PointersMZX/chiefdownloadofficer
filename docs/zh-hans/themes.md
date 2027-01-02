# 主题

[← 返回文档目录](README.md)

主题会改变 CDO 的外观，同时保持一切位置不变：相同的窗口、菜单和按钮，位置相同，只是用不同的颜色、形状和图标绘制。每个主题都有浅色和深色两面。

## 选择一个主题

打开 **查看 → 主题** 并点击一个主题：整个窗口立即改变，无需重启。然后 **查看 → 深色模式支持** 和 **查看 → 始终深色** 选择它的浅色或深色面，与经典外观相同（[深色模式](getting-started.md#dark-mode)）。

内置主题有 **Classic**（CDO 自带外观，默认）、**Native**（系统的强调色和对比度）、**High contrast**，以及风格主题 **Metro**、**Adwaita**、**Breeze**、**Luna**、**Aero**、**Aqua** 和 **Emerald**，每个都有自己的控件形状和图标，在 Windows 上还有自己的标题栏。[入门指南](getting-started.md#themes) 描述了每一个；网站上的 [主题页面](https://chiefdownloadofficer.com/themes.html) 展示了所有主题的浅色和深色外观。

## 主题文件的位置

自己制作或下载的主题文件放在 CDO 的主题文件夹里。**查看 → 主题 → 打开主题文件夹** 会打开它（第一次时也会创建它）。它位于 CDO 的数据文件夹中：

| 系统 | 文件夹 |
|---|---|
| Windows | `%APPDATA%\chiefdownloadofficer\themes` |
| Linux | `~/.local/share/chiefdownloadofficer/themes` |
| macOS | `~/Library/Application Support/chiefdownloadofficer/themes` |
| [便携版副本](portable.md) | 程序旁的 `data\themes` |

新文件会在两秒内显示在 **查看 → 主题** 中，位于内置主题下方，使用它自己给出的 `name`。编辑文件后，在 **查看 → 主题** 中再次选择它即可看到变化。

主题可以是一个文件（`harbour.toml`），或者当它带有图标时是一个自己的文件夹（`harbour/theme.toml`）。

**查看 → 主题 → 添加主题文件…** 会帮你完成：从任意位置选择一个文件，CDO 把它复制到主题文件夹并立即使用。不是主题的文件不会被接受，CDO 会说明原因。

## Base16 和 pywal 配色方案 {#base16-and-pywal-colour-schemes}

为其他程序制作的配色方案也可以直接作为主题使用，无需转换：

- **Base16 方案**，即 [Base16 和 Base24 方案](https://github.com/tinted-theming/schemes) 所使用的 `.yaml` 文件：既支持经典布局（顶部的 `scheme:` 和 `base00` 到 `base0F`），也支持较新的布局（`name:` 和 `palette:` 块）。Base24 方案按其前 16 种颜色读取。
- **pywal 的 `colors.json`**，或任何程序按 pywal 格式生成的文件（wallust 的 pywal 模板）。

用 **查看 → 主题 → 添加主题文件…** 添加它，或自己把它放进主题文件夹。它会在 **查看 → 主题** 中以方案的名称显示（`name:` 或 `scheme:`；pywal 的方案以壁纸命名）。

**pywal 本身：** `wal` 运行过后，**查看 → 主题** 会列出 **pywal**，直接从 pywal 写入颜色的位置读取：`~/.cache/wal/colors.json`（在 Windows 上是 `%USERPROFILE%\.cache\wal\colors.json`，winwal 和 pywal 写入的位置；如果设置了 `$PYWAL_CACHE_DIR` 或 `$XDG_CACHE_HOME/wal`，则使用它们）。选择它后，CDO 会跟随你的壁纸：每次 `wal` 写入新颜色，CDO 在两秒内采用它们。它只查看文件的日期和大小，每两秒一次，且仅在 pywal 是当前主题时。用 **添加主题文件…** 添加的副本会保留它当时的颜色。

配色方案只改变经典外观的颜色：每个窗口、按钮和菜单都保持原位。深色方案让 CDO 变为深色，浅色方案让它变为浅色，无论 **查看 → 始终深色** 怎么设置。方案的颜色会用在含义相同的地方：

| CDO | Base16 | pywal |
|---|---|---|
| 下载列表、文本框和菜单 | `base00`（背景） | `special.background` |
| 窗口、对话框、工具栏、菜单栏和列标题 | `base01`（较浅的背景） | 向前景色过渡一档的背景 |
| 文本 | `base05`（前景） | `special.foreground` |
| 次要文本（大小、备注） | `base04` | `color8` |
| 焦点、默认按钮、复选框、链接、选中项和进度条 | `base0D`（蓝色） | `color4` |
| 错误 | `base08`（红色） | `color1` |
| 警告 | `base0A`（黄色） | `color3` |
| 成功、仪表和种子的分块 | `base0B`（绿色） | `color2` |

边框、悬停和按下时的色阶由这些颜色混合而成，与主题文件的 `[seeds]` 相同。文本保持可读：文本和次要文本在它们所处的每种背景上对比度不低于 4.5:1（WCAG AA），强调色不低于 3:1。达不到的方案会把相应颜色稍微调深（深色方案上则调浅），直到通过；CDO 的日志会说明是哪些。

要改变颜色之外的内容，可以制作一个主题文件，按文件名继承该方案，并添加你想要的内容：

```toml
name = "Gruvbox, my way"
inherits = "gruvbox-dark-medium"   # gruvbox-dark-medium.yaml, beside it
icons = "accent"

[sizes]
radius = 6
```

`inherits = "pywal"` 用法相同，也会跟随 `wal`。

## 文件

主题是一个小的文本文件，使用 [TOML](https://toml.io/)（或 JSON，`.json`；或[配色方案](#base16-and-pywal-colour-schemes)，`.yaml`）。它只声明要改变的内容，其他一切来自它 `inherits` 的主题：

```toml
name = "Harbour"
inherits = "classic"
icons = "color"

[seeds.light]
background = "#eef3f6"
surface = "#ffffff"
text = "#11202b"
accent = "#0f6c8c"

[seeds.dark]
background = "#14212a"
surface = "#0e171d"
text = "#e8f0f4"
accent = "#5cc3e6"

[sizes]
radius = 6

[controls]
focus = "ring"
```

- **`name`** — **查看 → 主题** 中列出的名称；没有时使用文件名。
- **`inherits`** — 你的主题所基于的主题：`classic`（省略时的默认值）、内置主题的 id（`metro`、`adwaita`、`breeze`、`luna`、`aero`、`aqua`、`high-contrast`），或同一文件夹中的另一个主题文件，按去掉 `.toml` 的文件名。继承另一个文件的文件也可以被继承；主题不能继承自己。
- **`[seeds]`** — 少量颜色（`background`、`surface`、`header`、`text`、`accent`、`selection`、`error`、`warning`、`success`），CDO 把它们铺展到所有控件上。`[seeds.light]` 和 `[seeds.dark]` 分别为两面指定。
- **`[colors]`** — 单色角色（如 `window`、`accent` 或 `"segments.done"`），同时作用于两面；**`[light]`** 和 **`[dark]`** 只作用于一面。颜色写作 `#rrggbb`，或带透明度的 `#rrggbbaa`。文件设置的角色优先于种子颜色。
- **`[sizes]`** — 圆角半径、边框宽度、字体大小和行高，单位为像素。
- **`[controls]`** — 文本框、复选框、按钮、进度条、滚动条、列标题、焦点标记和标题栏的形状，以及菜单的字体。
- **`[chrome]`** — CDO 绘制的标题栏：按钮的大小、位置和颜色，标题的位置（[见下文](#the-title-bar)）。
- **`icons`** — `color`、`mono`（单色）或 `accent`。
- **`contrast = "high"`** — 在其余设置之上加强每条边缘和文本颜色。

每个颜色角色、尺寸和控件样式及其作用都列在网站上的 [主题页面](https://chiefdownloadofficer.com/themes.html#make-your-own) 中（从 CDO 自己的代码读取，因此不会过时）。内置主题也是用同样的方式编写的：[在 GitHub 上查看](https://github.com/PointersMZX/chiefdownloadofficer/tree/main/crates/app/assets/themes)。

CDO 不认识的键或无法读取的值会被跳过并写入 CDO 的日志（主题文件夹旁的 `logs` 文件夹），因此为更新版 CDO 制作的文件仍能加载。不是有效 TOML 或 JSON 的文件不会加载，日志会说明原因。与内置主题同名的文件（`metro.toml`）会被跳过：请给你的文件起一个自己的名字。

### 标题栏 {#the-title-bar}

`[controls]` 中指定了绘制标题栏（`caption = "metro"`、`"luna"` 等）的主题可以在 `[chrome]` 中修改它。它从一个预设开始：由 `caption` 指定的预设，或 `base`（`windows11`、`metro`、`adwaita`、`breeze`、`luna`、`aero`、`aqua`）。预设也是用同样的方式编写的：[在 GitHub 上查看](https://github.com/PointersMZX/chiefdownloadofficer/tree/main/crates/app/assets/chrome)。

```toml
[chrome]
base = "windows11"

[chrome.caption]
align = "centre"              # start | centre; icon = true | false; bold = true | false

[chrome.buttons]
width = 46                    # each button's place, Close's (close-width), the room after them (end)

[chrome.buttons.close.rest]   # Close at rest on the active window
face = "mix(caption.close, #ffffff, 0.2)"
glyph = "#ffffff"

[chrome.buttons.close.inactive.rest]   # …and while the window isn't the active one
face = "none"
```

- **`[chrome.caption]`** — `align`、`icon`、`bold`。
- **`[chrome.buttons]`** — `place`（`full`、从栏顶悬挂的 `hung`、`centred`）、`shape`、`width`、`close-width`、`end`、`face-width` 和 `face-height`（0 表示与位置相同）、`glyph-width`；单位为点。`glyph-size`：字形大小，为其 16 点的比例（目前由 `aqua` 的凝胶按钮读取）；`close-glyph-size`、`minimize-glyph-size` 和 `maximize-glyph-size` 单独设置某个按钮。
- **每个状态的颜色** — `[chrome.buttons.<state>]`，含 `face` 和 `glyph`（另外，对于 `aero` 条、`luna` 磁贴和 `aqua` 凝胶按钮，还有 `edge`，即表面的一像素边缘；对于 `aero` 条，还有字形周围的 `outline`），其中状态是 `rest`、`hover`、`pressed` 或 `disabled`；`inactive.<state>` 用于窗口不是活动窗口时；`close.<state>` 和 `close.inactive.<state>` 仅用于关闭按钮。省略的颜色取自这些中的下一个（关闭按钮自己的优先），然后取自按钮的静止状态。
- **单个按钮自己的颜色** — `minimize.<state>`、`maximize.<state>` 和 `tray.<state>`（CDO 的隐藏按钮），各自都有 `inactive.<state>`，与关闭按钮一样：它们设置的颜色优先，省略的取自所有按钮的（见上文）。`aqua` 让最小化为琥珀色，最大化为绿色。
- **颜色**是 `#rrggbb` 或 `#rrggbbaa`、一个颜色角色（`caption`、`caption.close` 等）、`none`（不绘制），或在它们之上使用 `mix(a, b, 0.5)`、`shade(a, 0.1)`（变浅；负值则变深）、`chroma(a, 0.1, 1.2)`（变浅且更鲜艳）、`fade(a, 0.9)` 和 `or(a, b)`（`a`，或在 `a` 透明时用 `b`：主题未设置的颜色角色），因此深色面会跟随它自己的颜色。
- **`[chrome.bar]`** — 栏的明暗，`active` 和 `inactive`（窗口不是活动窗口时）：一个色标列表，每个 `[place, colour]`，位置从 0（栏的顶边）到 1（其底边），按顺序排列。两个色标之间颜色均匀变化，每行像素一种颜色；省略时，栏使用其外观的样式（`luna` 有 Windows XP 的条纹，`aqua` 有 Mac OS X 的浅灰渐变到栏的颜色）。
- **`[chrome.frame]`** — `clear-system-border`：让按钮保持在 Windows 11 绘制在窗口边缘上的一像素边框内（适用于静止时可见的扁平按钮）。`width`（单位为点）以及 `[chrome.frame.rings]`、`active` 和 `inactive`：当系统允许 CDO 自己绘制边框时（使用 Basic 或 Classic 主题的 Windows 7），CDO 绘制在窗口周围的边框，其环从外向内（每环一像素，最后一环填充其余部分）。主窗口在两侧和底部获得完整宽度，标题栏上方只有外环；对话框四周都只有外环。没有环的主题获得其栏颜色稍深的一像素（永远不是 Windows 自己的窗口边框颜色，Classic 中是黑色）。Windows 10 和 11 自己绘制边框，因此那里只使用外环，由 `corners.fallback = "paint"` 控制。
- **`[chrome.corners]`** — `top` 和 `bottom`，单位为点：窗口的圆角。Windows 11 按 `top` 的说明圆化窗口：0 为直角，最多 4 为轻微，5 及以上为完全圆化（它自己的两种大小）。在 Basic 或 Classic 主题的 Windows 7 上，CDO 沿标题栏绘制曲线从窗口中切出圆角。系统无法圆化时（Windows 10、带 Aero 的 Windows 7），`fallback` 说明它们变成什么：`square`（窗口外不绘制）或 `paint`（由 CDO 圆化，每个顶部圆角的外侧用边框的外环）。

每个系统对主题边框能做什么（各处的描述相同，各系统尽力而为）：

| 系统 | 边框 | 圆角 | 阴影 |
|---|---|---|---|
| Windows 11 | 系统的一像素边框 | 由 Windows 圆化，按 `top` 的说明 | Windows 的 |
| Windows 10、带 Aero 的 Windows 7 | 系统的 | `fallback` | Windows 的 |
| Windows 7 Basic 和 Classic | 主题的环，由 CDO 绘制 | 由 CDO 切出 | 无 |
| Linux（主窗口） | 主题的环，由 CDO 绘制 | 有合成器时顶部由 CDO 圆化，否则 `fallback` | 有合成器的 X11 上为 CDO 的 |
| macOS（主窗口） | 主题的，由 CDO 绘制 | 由 macOS 圆化（约 10 点）：主题的可以更圆，不能更方 | macOS 的 |

**在 Linux 上**，主窗口也获得主题的标题栏和边框，由 CDO 在无装饰窗口内绘制（客户端装饰，X11 和 Wayland 均如此），适用于任何桌面环境：CDO 的行为取决于会话提供什么，从不取决于桌面环境或发行版的名称。

- 桌面环境仍然移动和调整窗口大小：拖动栏来移动（吸附和平铺与它自己的窗口一样），拖动边缘或角来调整大小，双击栏来最大化或还原。右键点击栏会在有对应窗口菜单的桌面环境中打开其自己的窗口菜单（X11 上：例如 GNOME、KDE 和 XFCE），否则打开 CDO 的（还原、最小化、最大化、关闭）。
- 边框是 CDO 的：`width` 和 `[chrome.frame.rings]` 圆化窗口的两侧和底部，外环在栏上方（没有环的主题获得其栏颜色稍深的一像素）。
- 有合成器运行时（Wayland 上始终如此；X11 上是大多数桌面启动的那个），窗口在圆角周围透明：顶部 `corners` 按主题的说明圆化，在 X11 上窗口投射柔和阴影，除窗口边缘外不接收点击，在边框外稍微拖动即可调整窗口大小，与 GTK 窗口一样（CDO 自己的 Wayland 窗口没有：winit 不允许 CDO 在窗口输入区域外留出边距）。没有合成器时（某些 X11 窗口管理器，或关闭合成时），圆角遵循 `corners.fallback`，窗口外不绘制任何内容。合成可以在 CDO 运行期间开始或停止。底部圆角保持直角：列表和状态栏延伸到那里。
- 最大化或全屏时，窗口只有栏。
- System 外观保留桌面环境自己的标题栏和边框。没有窗口管理器的会话，以及以 `CDO_TEST_NATIVE_FRAME=1` 运行时也是如此。
- 对话框目前保留桌面环境的标题栏。
- 在 System 外观和绘制外观之间切换，或合成开始、停止时，窗口保持在原位置，大小与看起来的一样：在 X11 上，CDO 在更改前测量其轮廓，并在窗口管理器稳定后恢复，因为窗口管理器在边框或阴影边距出现或消失时保留的内容各不相同。

**在 macOS 上**，主窗口同样获得主题的标题栏和边框，代替 macOS 自己的：macOS 的标题和三个彩色按钮被隐藏，CDO 在整个窗口上绘制主题的栏、按钮和边框。窗口仍然可以通过栏移动、从边缘调整大小，与其他 Mac 窗口一样，并保留 macOS 的阴影；双击栏执行“系统设置 → 桌面与程序坞”中为标题栏设置的（缩放、最小化或不执行），右键打开 CDO 的窗口菜单。macOS 自己圆化每个窗口的角（约 10 点），因此主题的圆角在那里可以更圆但不能更方：直角（如 Metro 的红色关闭磁贴）会显示 macOS 的圆化。对话框目前保留 macOS 的标题栏，Classic、Native 和 High contrast 在所有地方都保留它。

目前只为 `windows11`、`metro`、`adwaita`、`breeze`、`aero`、`luna` 和 `aqua` 按钮读取颜色；其他外观的颜色仍由 CDO 自己决定，如果主题设置了它们，日志会说明。在圆形按钮（`shape = "circle"`，`adwaita` 和 `breeze`）上，表面就是圆形：静止时 `face = "none"` 只显示字形，直到指针悬停其上，与 KDE 一样。在 `aero` 中，表面分两半向主题的 `gloss` 过渡，与 Windows 7 的按钮一样；在 `luna` 中，从其顶部开始，与 Windows XP 一样；在 `aqua` 中，与 Mac OS X 的凝胶按钮一样：顶部明亮，中部较暗，底部重新出现亮光。

**每台电脑上的像素都相同。** CDO 在显卡看到之前自己合成 `windows11`、`metro`、`adwaita`、`breeze`、`aero`、`luna` 和 `aqua` 标题栏：每条边缘都落在完整像素上，每个渐变每行像素一种颜色，每个圆角和标题的光晕都是每个像素的固定比例，每个字形和窗口图标逐像素放置，圆形按钮的边缘由 CDO 着色，每种颜色（包括 `#ffffff10` 这样的半透明颜色）都由 CDO 叠加到栏上。Direct3D、OpenGL 和 Mesa 的软件渲染器各自以不同方式混合和抗锯齿，因此它们可能画出略有不同的栏；现在它们画出相同的画面（主题矩阵会检查它：`tools/shots/README.md`）。其他外观也会跟进。

### 图标

主题位于自己的文件夹中（`harbour/theme.toml`）时，可以在 `icons/16` 和 `icons/24` 中带来图标（PNG 图片还可以放在 `icons/32` 和 `icons/48`，用于缩放至 150% 及以上的屏幕），每个按其内容命名（`tb-add-url.svg`、`cat-music.png`…）。SVG 和 PNG 文件保留自己的颜色；`-symbolic.svg` 和 `-symbolic.png` 文件（GNOME 和 KDE 的命名方式）使用主题的文本颜色。图标集中缺少的图标按经典外观绘制。完整名称列表见 [themeicons.rs](https://github.com/PointersMZX/chiefdownloadofficer/blob/main/crates/app/src/themeicons.rs)（`NEEDS`）。

## 制作主题

1. **查看 → 主题 → 打开主题文件夹**，在其中新建一个 `.toml` 文件（任意文本编辑器）。
2. 从上面的示例开始：修改种子的颜色，然后逐步添加角色和尺寸。
3. 在 **查看 → 主题** 中选择它，并查看两面：**查看 → 始终深色** 开和关。检查两面中文本都清晰可读，焦点标记都可见。

网站上的 [主题页面](https://chiefdownloadofficer.com/themes.html#ai-prompt) 提供了一个可以交给 AI 助手的提示词，包含格式、所有键和规则，让它根据描述为你编写主题。

## 分享主题

做了别人会喜欢的东西？提交一个 [拉取请求](https://github.com/PointersMZX/chiefdownloadofficer/pulls) 把它添加到 `crates/app/assets/themes`，其中包含：

- `.toml` 文件，以及它的图标文件夹（如果有）；
- 主窗口浅色面和深色面的截图；
- 你自己制作的图标，绝不从其他程序复制。

还不确定？先在 [讨论区](https://github.com/PointersMZX/chiefdownloadofficer/discussions) 中展示它。[CONTRIBUTING.md](../../CONTRIBUTING.md) 说明了这里的拉取请求如何运作。

## 后续步骤

- [入门指南 →](getting-started.md)
- [选项 →](options.md)
