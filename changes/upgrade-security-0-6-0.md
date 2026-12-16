### Fixed
- **Security fixes that 0.6.0 brings, and 0.5.2's line lacked**: the IP blocklist no longer drops
  entries whose description holds colons or hyphens (a P2P line like
  `Bogon: RFC 1918: Private:10.0.0.0-10.255.255.255`), nor every part of a multi-part `.gz`
  list, so the peers it bans are banned; deleted downloads' files go to the Recycle Bin instead
  of being destroyed (and a file the bin can't take is kept); a mirror is used only once its
  bytes are proven to be the download's own; a URL a page hands over can't make CDO fetch
  something on your own network unless the page itself is local; pairing a device for **Send to**
  proves both ends' certificates with SPAKE2, so the code never crosses the network; a file name
  cut short never becomes empty or a Windows device name; and aria2 RPC asks for its token with
  a constant-time compare and a delay per wrong guess, answers this computer only unless you
  allow more, and never lets a web page or a browser extension choose a folder of its own.

