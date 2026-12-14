# Tutorial: catch downloads from your browser

[← Back to docs index](README.md)

Set up the extension once, and every download link you click in Firefox, Chrome, Edge, Brave, Opera, Vivaldi or Helium goes to CDO.

## Before you start

On Windows, CDO must be installed with the setup, with **Set up browser integration (Chrome, Edge, Brave, Firefox)** ticked. It is ticked by default. If you're not sure, run the setup again. A portable copy can't do this.

CDO's **Add Chief Download Officer to your browser** window, which opens at each start until a browser's extension has reached CDO, does the steps below for you: **Add the extension** opens the store's page in that browser.

Once it is set up, a download link goes like this:

<!-- steps -->

1. ![Download File Info in CDO for a file clicked in the browser](images/help/catch-file-info.webp)
   *Click a download link in the browser: Download File Info opens in CDO.*
2. ![The progress window of a download coming in over several connections](images/help/catch-progress.webp)
   *Start Download: the progress window shows it coming in.*
3. ![Download complete, with Open, Open with..., Open folder and Close](images/help/catch-complete.webp)
   *Download complete: Open the file, or Open folder.*

## In Firefox

1. Download the add-on's `cdo-firefox.xpi` from [CDO's releases](https://github.com/PointersMZX/chiefdownloadofficer/releases), and load it in `about:debugging` (**This Firefox → Load Temporary Add-on...**). Zen and LibreWolf load the same file.
2. The add-on shows in Firefox; it lasts until Firefox restarts, and its toolbar button's popup says so.
3. Go to a web page and click a download link, for example a ZIP or an EXE: CDO opens **Download File Info**. Click **Start Download**.

## In Chrome, Edge, Brave, Opera or Vivaldi

1. Download the extension's `cdo-chromium.zip` from [CDO's releases](https://github.com/PointersMZX/chiefdownloadofficer/releases), unzip it, and load the `extension\chromium` folder with the browser's **Load unpacked** ([without the store](#without-the-store)).
2. The extension shows; it doesn't update itself: load the newer zip again when one is out.
3. Go to a web page and click a download link, for example a ZIP or an EXE: CDO opens **Download File Info**. Click **Start Download**.

Helium installs it from the same page, as long as Helium may download extensions: see [Helium](browser-integration.md#helium).

## Without the store

When a browser can't use its store (a computer managed by an organization, or a build of your own), add the extension by hand:

1. Open your browser's extensions page: type `chrome://extensions`, `edge://extensions` or `brave://extensions` in the address bar.
2. Turn on **Developer mode**.
3. Click **Load unpacked**.
4. Choose the `extension\chromium` folder inside CDO's folder. If you installed CDO for yourself, that is `%LOCALAPPDATA%\Programs\Chief Download Officer\extension\chromium`; you can paste that path into the folder box.
5. **Chief Download Officer** appears. Make sure it is turned on.
6. Go to a web page and click a download link, for example a ZIP or an EXE.
7. CDO opens **Download File Info** instead of the browser downloading the file. Click **Start Download**.

You don't need to start CDO first: if it isn't running, it starts by itself.

## Choose what CDO takes

- **Which file types:** **Options → File types → Automatically start downloading the following file types**. Add or remove types, separated by spaces.
- **Sites to leave alone:** **Options → File types → Don't start downloading automatically from the following sites**. Add the site's name, for example `example.com`: it covers `www.example.com` and the site's other subdomains, and the files its pages link to on another server.
- **One browser only:** **Options → General → Capture downloads from the following browsers**. Untick the ones CDO should leave alone.

![Options, File types: the file types CDO takes from the browser, and the sites it leaves alone](images/help/catch-file-types.webp)
*1 the file types CDO takes, 2 the sites it leaves to the browser.*

Everything CDO doesn't take stays with the browser.

## Download a link the browser would open

Links to a PDF or a video file, which the browser would open itself, go to CDO too when their type is listed. To leave one to the browser, hold **Alt** while clicking it: the browser opens it as a plain click would. Any other link: right-click it and choose **Download with Chief Download Officer**, which takes any type.

## Next steps

- [Browser integration in detail (Firefox, private windows, what is sent) →](browser-integration.md)
- [If the browser doesn't hand downloads over →](troubleshooting.md#the-browser-doesnt-send-downloads-to-cdo)
- [Download overnight →](guide-download-overnight.md)
