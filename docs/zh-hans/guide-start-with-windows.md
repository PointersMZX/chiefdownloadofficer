# 如何让 CDO 不再随 Windows 启动？

[← 返回文档目录](README.md)

打开**选项**，在**常规**页取消勾选**开机时运行 Chief Download Officer**，然后点击**确定**。此后 CDO 只会在你打开它时，或浏览器将下载交给它时启动。再次勾选后，每次登录时 CDO 都会启动并隐藏到通知区域。

## 步骤

1. 打开**下载 → 选项**（或工具栏上的**选项**）。会打开**常规**页。
2. 取消勾选**开机时运行 Chief Download Officer** 可停止随系统启动，勾选则可让 CDO 随 Windows 启动。
3. 点击**确定**。

![选项，常规，其中“开机时运行 Chief Download Officer”已圈出](../images/help/howto-startup.webp)
*勾选后，CDO 随 Windows 启动；取消勾选则只在打开它时启动。*

## 勾选后的行为

登录时 CDO 会启动，隐藏窗口并驻留在通知区域，其下载、队列和计划任务照常运行。点击通知区域中的图标，或再次启动 CDO，即可显示窗口。

该选项默认关闭。在 Linux 和 macOS 上，它以相同方式随会话启动 CDO。便携版不写入注册表，因此该复选框为灰色。

## CDO 仍会自动启动

- 点击下载链接时，如果 CDO 未运行，浏览器附加组件会启动 CDO。如需停止此行为，参见[如何让 CDO 停止接管下载？](guide-stop-catching-downloads.md)。
- 带有开始时间的队列可以唤醒计算机，这需要 CDO 正在运行：参见[队列和计划任务](queues-and-scheduler.md#wake-the-computer-to-run-a-queue)。

## 后续步骤

- [为什么点击 X 时 CDO 没有关闭？ →](guide-close-or-keep-running.md)
- [所有常规设置 →](options.md#general)
- [所有操作指南 →](how-to.md)
