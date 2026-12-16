---
name: Browser extension
title: Browser extension for a download manager: Chrome, Edge, Brave, Opera, Vivaldi, Firefox
headline: Click a download. CDO takes it from there.
line: Downloads you click in Chrome, Edge, Brave, Opera, Vivaldi or Firefox go straight to CDO, sign-in included.
lede: The free CDO extension hands each download you click over to CDO, with the page it came from and your sign-in for the site. A button over videos sends them to CDO too.
description: The Chief Download Officer extension for Chrome, Edge, Brave, Opera, Vivaldi and Firefox: downloads you click go to CDO with their cookies, a button over videos picks the quality, dead links come back.
group: downloading
order: 20
since: 0.1.0
shot: images/help/catch-file-info.webp
shot_alt: Download File Info in CDO for a file clicked in the browser
where: Options → General → Use advanced browser integration
help: browser-integration.md
---

## The browser's downloads, in CDO

Click a download link and **Download File Info** opens in CDO instead of the browser's own
download bar. CDO gets the address together with the page it came from, your cookies for the
site and the browser's User-Agent, so a download that needs you to be signed in still works.
The browser's copy is cancelled and taken off its download list.

You decide what CDO takes. **Options → File types** lists the file types it catches (ZIP, RAR,
EXE, ISO, MP4, PDF and many more) and the sites it leaves alone, and **Options → General** has
the browsers it takes downloads from. Everything else stays with the browser.

CDO doesn't need to be running first: the browser starts it. If CDO can't be reached at all, the
download stays with the browser, so nothing is lost.

## Right-click, or the button over a video

Right-click a link, a picture, a video or a sound and choose **Download with Mister Download
Manager**: CDO downloads it whatever its type.

![The Download video button over a YouTube video in Chrome](images/help/video-button.webp)
*The button beside a video. Drag it anywhere along the player; it stays where you put it.*

Point at a video and a small **Download video** button appears just above it (or under it,
when the page has no room above), so it never covers the picture. It opens CDO's
**Download video from a page** window with the qualities on offer (see
[video downloads](/features/video.html)). On many pages it finds the video before it plays,
from the stream address the page wrote for its player. It wears the page's own look, dark on a
dark site and light on a light one, and switches when the site does. You can hide it on one
video or one site, or turn it off in **Options**.

## All the images on a page

<!--@coming 0.6.0-->

To save a whole gallery, open the toolbar button's **This page** tab and click **Find images**.
The extension finds each picture the page shows at the largest size the page lists for it, the
ones it loads only as you scroll, and links that go straight to a picture, each once. Leave out
icons and thumbnails with a smallest width and height, and any type you don't want (JPEG, PNG,
WebP, GIF, AVIF...), then **Send to Link grabber**: CDO looks each one up for its name and size,
and you tick there the ones to download. Nothing is looked for until you click.

Right-click a page for **Download all links** (or a selection for **Download selected
links**) and the pictures on it come along: Link grabber keeps them out of the way under **Hide
images located on this web page**. Untick it to pick them with the page's links.

## Installed from the store, kept up to date

Install CDO with its setup and keep **Set up browser integration** ticked. Then add the
extension: Firefox 115 or later takes it from addons.mozilla.org, and Chrome and Edge 109 or
later, Brave, Opera and Vivaldi from the Chrome Web Store, Windows 7's last browsers included. The
browser keeps it updated.

Some limits, plainly: the portable copy can't connect to a browser, since it writes nothing
outside its folder.

## More of the browser, in version 0.5.0

<!--@coming 0.5-->

- **The toolbar button** says whether the browser reaches CDO, and **How to fix it** opens the
  help for the reason. When a setting leaves a download to the browser (its type isn't in
  **File types**, its site is excluded, it's under the minimum size), the button names the
  setting and the file, and CDO's log keeps a line for each.
- **Media on this page** lists the video streams and the video and sound files a page has
  loaded, so a video with no link can still be saved. Copy-protected streams are listed as
  **Protected** and never sent.
- **Download all links** and **Download selected links** send a page's links to
  [Link grabber](/features/link-grabber.html).
- PDFs, music and videos the browser would open itself, and downloads from forms, go to CDO
  too. Hold **Alt** while clicking to let the browser have one.
- Browsers built on Firefox or Chromium, such as Zen, LibreWolf, Floorp, Waterfox and Helium,
  reach CDO. Flatpak browsers on Linux can't start CDO's helper.
- **Test browser integration...** in **Options → General** checks CDO's side.

<!--@coming 0.6.0-->

## Pick a video's quality on the page

The button over a video names its best quality. Click it and it downloads. Open its menu to pick
another quality, with its size, and only a small progress window shows: CDO's main window stays
where it is. On many sites it works before you press play, and it can be smaller, moved or
switched off for chosen sites. See [The video button](/features/video-button.html).

## A dead link, brought back

When a download's link has expired, right-click it and choose **Refresh download address**. A
small window waits while you start the download again on the page. The add-on hands CDO the new
link, and the same download goes on from where it stopped.

## Magnets, and the add-on's recent downloads

A magnet link you click in a page reaches CDO and opens **Add torrent**. The add-on's popup lists
CDO's newest downloads with their progress and a search, and remembers the servers you paired.

## Pause one site, for now

Some sites only let a browser download: a bot check, a one-time link. Switch on **Pause on**
the site at the top of the add-on's popup, and that site's downloads go to the browser's own
download manager straight away, without reloading the page. The toolbar button shows **II** on
that site's tabs. Click again to resume; closing the browser ends the pause too, and the site
never lands on CDO's excluded sites.

## More browsers

Cra, Dia and Helium are recognised, each with its own logo and set-up. Helium's delivery depends
on that browser's own services. On macOS, they haven't been tried on a real Mac by
me yet.
