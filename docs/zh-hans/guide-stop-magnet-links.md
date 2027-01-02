# 如何让 CDO 不接管磁力链接？

[← 返回文档目录](README.md)

打开 **任务 → 种子设置...**，勾选 **将磁力链接交由其他程序处理**，然后点击 **确定**。此后你在浏览器中点击的磁力链接，或由其他程序打开的磁力链接，会交给你的其他种子程序。CDO 仍像以前一样打开 `.torrent` 文件，你自己粘贴到 **添加 URL** 的磁力链接也仍在 CDO 中打开。

## 步骤

1. 在 CDO 的主窗口中，打开 **任务** 菜单并选择 **种子设置...**（工具栏上 **添加种子** 旁的箭头也会打开它）。
2. 勾选 **将磁力链接交由其他程序处理**。
3. 点击 **确定**。

![种子设置，将磁力链接交由其他程序处理被圈出](../images/help/howto-magnet-leave.webp)
*勾选将磁力链接交由其他程序处理，然后点击确定。*

此后：

- 浏览器附加组件会把对 `magnet:` 链接的普通点击留给浏览器，由浏览器用系统为磁力链接选择的程序打开。
- 在 Windows 上，CDO 不再是为磁力链接打开的默认程序：**设置 → 应用 → 默认应用** 中属于你的 Windows 账户的那一行会消失。在 Linux 上，CDO 会从你的 `mimeapps.list` 中磁力链接的应用列表里移除。
- 在 macOS 上，系统无法移除默认应用，只能把默认应用交给另一个：CDO 不再把自己设为磁力链接的默认程序，你为它们选择的程序会保留这一身份。

要让 CDO 重新接管磁力链接，取消勾选同一个复选框。

如果 CDO 是为计算机上的每个账户安装的（为所有用户运行的安装程序），该注册需要管理员才能更改。你在 Windows 的 **默认应用** 中选择的其他程序仍会优先。

## 如何让 CDO 也不打开 .torrent 文件？

在同一窗口中，取消勾选 **使用 Chief Download Officer 打开磁力链接和 .torrent 文件**。此后：

- Windows（或你的 Linux 桌面）不再用 CDO 打开 `.torrent` 文件或磁力链接。
- 浏览器附加组件会把 `.torrent` 下载和磁力链接留给浏览器，即使 **选项 → 文件类型** 中有 `TORRENT`。
- 右键点击链接 → **使用 Chief Download Officer 下载** 在你需要时仍会把它交给 CDO。

![种子设置，使用 Chief Download Officer 打开磁力链接和 .torrent 文件被圈出](../images/help/howto-magnet-open.webp)
*取消勾选它，即可把磁力链接和 .torrent 文件都交给其他程序。*

## 如何让 CDO 打开磁力链接和 .torrent 文件？

在 **任务 → 种子设置...** 中勾选 **使用 Chief Download Officer 打开磁力链接和 .torrent 文件**，并保持 **将磁力链接交由其他程序处理** 未勾选。

在 Windows 上，另一个程序可能已被选为它们的默认程序。Windows 只允许你更改这一选择，因此当 Windows 仍用另一个程序打开它们时，CDO 会说明是哪个程序，并打开 Windows 的 **默认应用** 页面：在那里把 **MAGNET** 和 **.torrent** 设为 Chief Download Officer。Firefox 可以保留自己对磁力链接的选择：在 Firefox 的 **设置 → 常规 → 应用程序** 中，把 **magnet** 设为 Chief Download Officer 或 **每次都询问**。

## 如何把 .torrent 文件当作普通文件下载？

在 **任务 → 种子设置...** 中勾选 **将 .torrent 链接作为普通文件下载**。此后指向 `.torrent` 文件的链接（来自浏览器或粘贴到 **添加 URL**）会像其他下载一样下载文件本身，而不是打开 **添加种子**。此复选框不影响磁力链接。

## 后续步骤

- [种子设置，所有开关 →](torrents.md#torrent-settings)
- [如何让 CDO 在种子完成后停止做种？ →](guide-stop-seeding.md)
- [如何让 CDO 不接管某个站点的下载？ →](guide-stop-catching-downloads.md)
- [所有操作指南 →](how-to.md)
