# The browser and CDO aren't connected

[← Back to docs index](README.md)

When the browser can't hand a download to CDO, it keeps the download itself, so nothing is lost. The extension's toolbar button then shows a red **!**. Click it to see what's wrong, then **How to fix it** brings you to the matching section below.

To check CDO's side, open **Options → General** in CDO and click **Test browser integration...**. It checks that browser integration is on, that this is the installed copy, that the browsers can find CDO, and which browsers' extension has connected; **How to fix it** opens the section for the first that fails.

## CDO isn't installed, or browser integration isn't set up {#not-installed}

The browser can't find the small helper program it talks to. It is registered when CDO is installed.

1. Install CDO with the setup from [CDO's releases](https://github.com/PointersMZX/chiefdownloadofficer/releases), and keep **Set up browser integration** ticked.
2. Already installed? Open CDO, then **Options → General → Test browser integration**, and click **Set it up** if it offers to.
3. The portable copy can't be connected: it writes nothing outside its own folder. Use the installed copy for browser integration. See [Portable mode](portable.md).
4. **Started CDO from inside a zip?** WinRAR, 7-Zip and Windows itself run a program from inside a zip by unpacking it to a temporary folder, which they delete afterwards. A copy run that way can't be connected (**Test browser integration** says **This copy runs from a temporary folder that will be deleted**): unzip it to a folder of its own first. Older versions of CDO did set browser integration up from there, and left the browsers looking for a copy that was gone (**The browsers are set up for a copy that is gone**). Start your installed CDO, up to date, once: it takes browser integration back by itself.
5. **Edge (or another browser) says "Specified native messaging host not found", though the registry entry looks right?** On 64-bit Windows the browsers read the registry's 32-bit part (`HKLM\Software\WOW6432Node\…`) before the entry you find under `HKLM\Software\…`, and take the first one there, even one that leads to a copy that is gone. **Test browser integration** says **An older registry entry is in the way**, with that entry: click **Set it up** to give your account an entry of its own, which the browsers read before it. CDO also does that by itself at its start when that entry leads nowhere, and its setup for everyone removes it.
6. Restart the browser after setting it up.
7. **Zen on Windows:** Zen 1.21.15b and later have a bug of their own that keeps add-ons from reaching their helper program ([zen-browser/desktop#15432](https://github.com/zen-browser/desktop/issues/15432)), with any add-on that uses one. Until Zen fixes it, Zen 1.21.14b works.

## CDO didn't start in time {#not-running}

When CDO isn't running, the browser starts it for each download and waits for it. It waited about 20 seconds this time and gave up.

- Start CDO yourself and try the download again.
- A first start, a slow disk, or an antivirus scanning CDO can take that long. Next time it is usually quick.
- With a VPN or proxy program, allow connections to `127.0.0.1` (your own computer): the browser's helper reaches CDO through one.
- If CDO never opens, see [The setup or CDO won't start](troubleshooting.md).

## The connection to CDO failed {#host-failed}

The browser started CDO's helper, but it stopped before answering. Security software is the usual cause.

- Allow `chiefdownloadofficer-nmhost.exe` (in CDO's folder) in your antivirus or anti-malware program.
- Reinstall CDO to restore its files.

## CDO doesn't accept this copy of the extension {#forbidden}

CDO's helper serves only its own extension. The browser says this copy isn't one it knows.

- **CDO 0.2.x with the extension from the Chrome Web Store?** The store's copy needs a newer CDO:
  0.2.x knows only the copy in its own folder. Update CDO with **Updates → Check for updates...**.
  Until then, remove the store's copy
  and load the one in CDO's folder instead (`extension\chromium`, see
  [Browser integration](browser-integration.md#chrome-edge-brave-opera-and-vivaldi)).
- **Two copies installed?** Open the browser's extensions page (`chrome://extensions`, `edge://extensions`, `brave://extensions`) and keep only one **Chief Download Officer**.
- **A copy from elsewhere?** Remove it and add the extension as CDO's **Add Chief Download Officer to your browser** window shows (see [Browser integration](browser-integration.md)).
- **An older CDO?** Update CDO: a newer extension may have an ID an old helper doesn't know.

## The extension is newer than CDO {#update-app}

Downloads still work, but some of the extension's features need a newer CDO. Update it with **Updates → Check for updates...** in CDO.

If CDO says it's up to date, there's nothing for you to do. The extension updates by itself through its store and can get ahead of the app for a while. Everything keeps working, and the message goes away with the next version of CDO.

## A download's details were too large {#too-large}

A download carries its site's cookies (and a form's data) to CDO. A few sites set so many that together they exceed what CDO accepts from the browser (1 MB). The browser kept this one. Signing out and back in to the site usually trims them.

**Download all links** and **Download selected links** send a long list of links in parts of up to 1 MB, so a page with tens of thousands of links reaches Link grabber whole. A single link longer than that, which no server takes, can't be sent: it is left out, the others still reach Link grabber, and this page opens to say so. When a site's cookies alone fill the 1 MB, no link can go with them: sign out and back in to the site, as above.

## Downloads stay with the browser although CDO is connected {#options}

The extension is connected, but CDO's own settings leave this download to the browser. Check, in CDO:

1. **Options → General → Use advanced browser integration** is on, and your browser is ticked under **Capture downloads from the following browsers**.
2. The file's type is listed in **Options → File types**.
3. The site isn't in **Don't start downloading automatically from the following sites**, nor the address in **Don't start downloading automatically from the following addresses**.
4. The file isn't smaller than **Don't take files smaller than** in **Options → File types**.
5. For a `.torrent` file: **Open magnet links and .torrent files with Chief Download Officer** is on in **Tasks → Torrent settings**.

Also check the extension's toolbar button: with **Take downloads from this browser** off, everything stays with the browser.

## The browser opens PDFs and music instead of sending them {#opened}

CDO also takes the file types the browser would show or play itself (a PDF, an MP3, also in a frame of a page), when they're listed in **Options → File types** and **Also take files the browser would open** is ticked in **Options → General → Keys...**. This needs a Chromium browser (Chrome, Edge, Brave, Opera, Vivaldi) version 128 or later, or Firefox. Sites in CDO's excluded sites keep opening them in the browser. Hold **Alt** (**Option** on a Mac) while clicking a link to leave it to the browser: the extension follows it as a plain click does (the browser opens or downloads it, and a site's bot check runs in the tab first), instead of the browser's own Alt+click, which saves the link without opening it in Chromium browsers and Safari.

## No Download video button on YouTube in Chrome, Edge or Brave {#store-youtube}

The copy of the extension from the Chrome Web Store showed no **Download video** button on YouTube before version 0.5.1. From 0.5.1 it shows it. Your browser updates extensions by itself; to get it sooner, open its extensions page and update them there.

You can always save a video without the button: in CDO, open **Tasks → Download video from a page** and paste the video's address.

## The extension can't read this site {#site-access}

In Chrome, Edge and Brave you can limit an extension to some sites (right-click its toolbar button → **This can read and change site data**). On a site it may not read, the extension can't pass your sign-in on, so it leaves the download to the browser. Choose **On all sites** to let CDO take downloads everywhere.

## The popup says this copy was loaded by hand {#loaded-by-hand}

A copy loaded with **Load unpacked** (Chrome, Edge, Brave, Opera, Vivaldi) or **Load Temporary Add-on** (Firefox) doesn't update itself, and its toolbar button's popup says so, with a link to the browser's store. Add the extension from that link, then remove the copy loaded by hand on the browser's extensions page (`chrome://extensions`, `edge://extensions`, `about:addons`...), so the browser doesn't run two. The store's copy is the same extension, and the browser keeps it up to date.

## Firefox forgets the extension after a restart {#firefox-temporary}

An add-on loaded with **Load Temporary Add-on** (from `about:debugging`) is removed when Firefox closes. Remove it and load CDO's `cdo-firefox.xpi` from [CDO's releases](https://github.com/PointersMZX/chiefdownloadofficer/releases) again: until CDO's add-on is listed in a store that installs and updates it, this temporary load is the way.

## Next steps

- [Browser integration →](browser-integration.md)
- [Troubleshooting →](troubleshooting.md)
- [Back to the docs index →](README.md)
