# How do I stop CDO from catching magnet links?

[← Back to docs index](README.md)

Open **Tasks → Torrent settings...** and tick **Leave magnet links to another program**, then click **OK**. Magnet links you click in the browser, or that other programs open, then go to your other torrent program. CDO still opens `.torrent` files as before, and a magnet link you paste into **Add URL** yourself still opens in CDO.

## Steps

1. In CDO's main window, open the **Tasks** menu and choose **Torrent settings...** (the arrow next to **Add Torrent** on the toolbar opens it too).
2. Tick **Leave magnet links to another program**.
3. Click **OK**.

![Torrent settings with Leave magnet links to another program ringed](images/help/howto-magnet-leave.webp)
*Tick Leave magnet links to another program, then OK.*

From then on:

- The browser add-on leaves a plain click on a `magnet:` link to the browser, which opens it in the program your system chose for magnet links.
- On Windows, CDO stops being what Windows opens magnet links with: its magnet line in **Settings → Apps → Default apps** goes away, for your Windows account. On Linux, CDO is taken out of the magnet links' apps in your `mimeapps.list`.
- On macOS, the system can't take a default app away, only give it to another: CDO stops making itself the default for magnet links, and the program you choose for them keeps them.

To let CDO take magnet links again, untick the same box.

If CDO was installed for every account on the computer (the setup run for all users), that registration needs an administrator to change. Your other program, chosen in Windows' **Default apps**, still comes first.

## How do I stop CDO from opening .torrent files too?

In the same window, untick **Open magnet links and .torrent files with Chief Download Officer**. Then:

- Windows (or your Linux desktop) no longer opens `.torrent` files or magnet links with CDO.
- The browser add-on leaves `.torrent` downloads and magnet links to the browser, even when `TORRENT` is in **Options → File types**.
- Right-click a link → **Download with Chief Download Officer** still sends it to CDO when you want.

![Torrent settings with Open magnet links and .torrent files with Chief Download Officer ringed](images/help/howto-magnet-open.webp)
*Untick it to leave both magnet links and .torrent files to another program.*

## How do I make CDO open magnet links and .torrent files?

Tick **Open magnet links and .torrent files with Chief Download Officer** in **Tasks → Torrent settings...**, and leave **Leave magnet links to another program** unticked.

On Windows another program may already be the chosen one for them. Windows lets only you change that choice, so when Windows still opens them with another program, CDO says which, and opens Windows' **Default apps** page: there, set **MAGNET** and **.torrent** to Chief Download Officer. Firefox can keep its own choice for magnet links: in Firefox's **Settings → General → Applications**, set **magnet** to Chief Download Officer or to **Always ask**.

## How do I download a .torrent file as a plain file?

Tick **Save .torrent links as a normal download** in **Tasks → Torrent settings...**. A link to a `.torrent` file, from the browser or pasted into **Add URL**, then downloads the file itself like any other download, instead of opening **Add torrent**. Magnet links are not affected by this box.

## Next steps

- [Torrent settings, every switch →](torrents.md#torrent-settings)
- [How do I stop CDO from seeding after a torrent finishes? →](guide-stop-seeding.md)
- [How do I stop CDO from catching downloads from a site? →](guide-stop-catching-downloads.md)
- [All how-to guides →](how-to.md)
