# How do I stop CDO from starting with Windows?

[← Back to docs index](README.md)

Open **Options**, and on the **General** page untick **Launch Chief Download Officer on startup**, then click **OK**. CDO then starts only when you open it, or when the browser hands it a download. Tick it again to have CDO start, hidden in the notification area, each time you sign in.

## Steps

1. Open **Downloads → Options** (or **Options** on the toolbar). The **General** page opens.
2. Untick **Launch Chief Download Officer on startup** to stop it, or tick it to start CDO with Windows.
3. Click **OK**.

![Options, General, with Launch Chief Download Officer on startup ringed](images/help/howto-startup.webp)
*Ticked, CDO starts with Windows; unticked, only when you open it.*

## What it does when ticked

CDO starts when you sign in, in the notification area with its window hidden, and its downloads, queues and Scheduler run. Click its icon there, or start CDO again, to show the window.

It is off by default. On Linux and macOS, it starts CDO with your session the same way. In a portable copy, which writes nothing to the registry, the box is greyed.

## CDO still starts by itself

- The browser add-on starts CDO when you click a download link and CDO isn't running. To stop that, see [How do I stop CDO from catching downloads?](guide-stop-catching-downloads.md).
- A queue with a start time can wake the computer, and CDO has to be running for it: see [Queues and the Scheduler](queues-and-scheduler.md#wake-the-computer-to-run-a-queue).

## Next steps

- [Why doesn't CDO close when I click X? →](guide-close-or-keep-running.md)
- [Every General setting →](options.md#general)
- [All how-to guides →](how-to.md)
