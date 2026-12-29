# How do I update CDO to the newest version?

[← Back to docs index](README.md)

Choose **Help → Check for updates...**. When a newer version is out, the window says what is new in it, and **Update now** downloads it, checks it, puts it in place and restarts CDO. Your list, settings and downloads stay as they are. **Check for updates at every start** in the same window lets CDO look by itself.

## Steps

1. In CDO's main window, choose **Help → Check for updates...**.
2. If a newer version is out, read what is new, and click **Update now**.
3. CDO downloads the new version, checks it, and restarts.

![Check for updates, here up to date, with Check for updates at every start ringed](images/help/howto-update.webp)
*Up to date here; when a newer version is out, this window shows Update now.*

CDO installs an update only when it is signed by CDO's release key and the file matches; anything else is refused, and **Download** opens the [Releases](https://github.com/PointersMZX/chiefdownloadofficer/releases) page instead.

## What Update now does, by how you installed CDO

| You installed | What Update now does |
|---|---|
| Windows, the setup | Runs the new setup without its windows. An installation for all users asks for the administrator's permission. |
| Windows, the portable or plain zip | Replaces the programs in their folder (a portable copy's `data` folder is kept). |
| Mac | Replaces the app in Applications. |
| Linux, the AppImage or the .tar.gz | Replaces the AppImage, or the programs in their folder. |
| Linux, the .deb or .rpm | Opens the checked package in your system's package installer, which asks for your password. |
| Linux, another package manager's package | Nothing: the window says so, and your system's updates bring the new version. |

## Which version do I have?

**Help → About Chief Download Officer** shows it.

## "Too many requests from your network"

CDO asks GitHub for the newest version, and GitHub answers a limited number of such questions an hour for each internet address. On a network many people share, others can use them up; CDO then reads GitHub's release pages instead. If GitHub refuses those too, try again in an hour, or from another network.

## Updating the video helpers

yt-dlp, ffmpeg and the other helpers CDO downloads keep themselves up to date, apart from CDO: see [Why can't CDO download a YouTube video?](guide-youtube-video-fails.md#2-update-yt-dlp).

## Next steps

- [Updates, in detail →](troubleshooting.md#updates)
- [How do I move CDO to a new computer? →](guide-move-to-new-computer.md)
- [Releases and what changed →](https://github.com/PointersMZX/chiefdownloadofficer/releases)
- [All how-to guides →](how-to.md)
