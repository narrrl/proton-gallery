# Changelog

## Unreleased

## 0.11.5

### Install

- Android 12 or later. Download the signed `proton-gallery-v0.11.5.apk` for
  arm64 or x86_64. It updates the regular Proton Gallery app in place.
- Windows 10 and 11 (x86_64). Download `proton-gallery-0.11.5-x64.msi`, or the
  portable `proton-gallery-0.11.5-x86_64-windows.zip`.
- Ubuntu 24.04 and Debian 13. Download the x86_64 `.deb`.
- Fedora. Download the signed x86_64 `.rpm` and the accompanying public key.
- Arch Linux. Check out this tag and run `cd packaging && makepkg -fi`.

### Changed

- Backing up photos takes a quarter of the memory for encrypting, and about an eighth less processor time (proton-sdk 0.20.1).

### Fixed

- Linux: another program can no longer use up the memory of the app over the session bus (zbus 5.19.3).

## 0.11.4

### Install

- Android 12 or later. Download the signed `proton-gallery-v0.11.4.apk` for
  arm64 or x86_64. It updates the regular Proton Gallery app in place.
- Windows 10 and 11 (x86_64). Download `proton-gallery-0.11.4-x64.msi`, or the
  portable `proton-gallery-0.11.4-x86_64-windows.zip`.
- Ubuntu 24.04 and Debian 13. Download the x86_64 `.deb`.
- Fedora. Download the signed x86_64 `.rpm` and the accompanying public key.
- Arch Linux. Check out this tag and run `cd packaging && makepkg -fi`.

### Changed

- A photo or video that is not what its author signed is no longer shown or saved. The signature is now checked before anything is opened, also for a part of a video (proton-sdk 0.20).
- Downloading originals takes less work on the device: decrypting costs about a third of the time it did (proton-sdk 0.19.2).
- Details of many photos are opened on all processor cores, so a refresh with many new photos finishes sooner.

## 0.11.3

### Install

- Android 12 or later. Download the signed `proton-gallery-v0.11.3.apk` for
  arm64 or x86_64. It updates the regular Proton Gallery app in place.
- Windows 10 and 11 (x86_64). Download `proton-gallery-0.11.3-x64.msi`, or the
  portable `proton-gallery-0.11.3-x86_64-windows.zip`.
- Ubuntu 24.04 and Debian 13. Download the x86_64 `.deb`.
- Fedora. Download the signed x86_64 `.rpm` and the accompanying public key.
- Arch Linux. Check out this tag and run `cd packaging && makepkg -fi`.

### Changed

- A screen of photos loads its pictures with two requests for their details and addresses, instead of two per photo.
- The timeline of a large library opens faster. 12,000 photos took half a second to list, now a fifth.
- Losing access to a shared album or to Photos is noticed, instead of being taken for a gap that needs a full refresh each time.

## 0.11.2

### Install

- Android 12 or later. Download the signed `proton-gallery-v0.11.2.apk` for
  arm64 or x86_64. It updates the regular Proton Gallery app in place.
- Windows 10 and 11 (x86_64). Download `proton-gallery-0.11.2-x64.msi`, or the
  portable `proton-gallery-0.11.2-x86_64-windows.zip`.
- Ubuntu 24.04 and Debian 13. Download the x86_64 `.deb`.
- Fedora. Download the signed x86_64 `.rpm` and the accompanying public key.
- Arch Linux. Check out this tag and run `cd packaging && makepkg -fi`.

### Fixed

- **You stay signed in when the system's key store refuses to save a renewed
  session for a moment.** Gallery saves it again until it succeeds. Before, it
  waited for the next renewal, and a restart in between asked for a new sign-in.

## 0.11.1

### Install

- Android 12 or later. Download the signed `proton-gallery-v0.11.1.apk` for
  arm64 or x86_64. It updates the regular Proton Gallery app in place.
- Windows 10 and 11 (x86_64). Download `proton-gallery-0.11.1-x64.msi`, or the
  portable `proton-gallery-0.11.1-x86_64-windows.zip`.
- Ubuntu 24.04 and Debian 13. Download the x86_64 `.deb`.
- Fedora. Download the signed x86_64 `.rpm` and the accompanying public key.
- Arch Linux. Check out this tag and run `cd packaging && makepkg -fi`.

### Security

- **Dependencies with known vulnerabilities are updated**, among them the RSA
  and curve25519 code behind OpenPGP (rPGP 0.23).

### Fixed

- **The app says when your session ended.** Albums, Drive folders, backup and
  settings asked you to check your connection when Proton had ended the
  session. They now ask you to sign in again.
- **Proton sees the app's own version** instead of the version of a library
  inside it.
- **Accounts with post-quantum encryption turned on open again.** Turning it
  on in Proton gives the account new address keys that the Proton SDK could
  not read before 0.15.5, so the photo library failed to open with "missing
  key".

### Changed

- **Places opens with the photos it already knows.** Only photos not read
  before are read, so opening Places after a sync no longer walks through the
  whole library. Retry reads the photos again whose location failed.
- **Photos and videos open sooner.** A file opens in one round trip when
  its revision is known, and reading a node unlocks one half of its key
  instead of both.
- **Signing in says the app is not Proton's.** The sign-in screen on Android
  and the desktop, and `pg-cli`, show "This is a third-party application
  not officially supported by Proton." where the account is asked for, as
  Proton's usage guidelines for apps it did not make ask.

## 0.11.0

### Install

- Android 12 or later. Download the signed `proton-gallery-v0.11.0.apk` for
  arm64 or x86_64. It updates the regular Proton Gallery app in place.
- Windows 10 and 11 (x86_64). Download `proton-gallery-0.11.0-x64.msi`, or the
  portable `proton-gallery-0.11.0-x86_64-windows.zip`.
- Ubuntu 24.04 and Debian 13. Download the x86_64 `.deb`.
- Fedora. Download the signed x86_64 `.rpm` and the accompanying public key.
- Arch Linux. Check out this tag and run `cd packaging && makepkg -fi`.
- **Axion Gallery**, only if your library is on a self-hosted Axion server:
  `proton-gallery-axion-v0.11.0.apk` installs next to the regular app, and
  `axion-gallery-0.11.0-x86_64-linux.tar.gz` holds the Linux desktop binary.
  Axion is not affiliated with Proton AG.

### Added

- Android: **Proton trash** in the account screen lists photos and videos
  deleted from Gallery or Proton's apps; restore them or delete them for
  good. On Axion it also lists photos deleted from hidden albums, which
  Proton's trash leaves out. Uses proton-drive-rs 0.15.2, axion-client
  0.1.4 and proton-gallery-app-rs 0.3.4.

### Changed

- Node keys unlock on the blocking pool, so a listing that has to unlock
  many folders uses every core instead of one (proton-drive-rs 0.15.4).
- Axion Gallery: hiding an album on the server no longer fails because of
  one shared photo. The album is hidden and that photo stays in the
  timeline. Gallery now says so, and says when the server refused to hide
  an album, instead of only logging it.

### Fixed

- Arch Linux: the packages build the bundled aws-lc. With `libcrypto-awslc`
  installed, linking failed on undefined `aws_lc_` symbols.
- Axion Gallery: the Hide texts no longer say other apps still show hidden
  photos. An Axion server with hidden albums hides them in every app.
- Hidden albums that a gallery recorded as removed before
  proton-gallery-app-rs 0.3.2 come back on the next sync
  (proton-gallery-app-rs 0.3.4).

## 0.10.0

### Install

- Android 12 or later. Download the signed `proton-gallery-v0.10.0.apk` for
  arm64 or x86_64. It updates the regular Proton Gallery app in place.
- Windows 10 and 11 (x86_64). Download `proton-gallery-0.10.0-x64.msi`, or the
  portable `proton-gallery-0.10.0-x86_64-windows.zip`.
- Ubuntu 24.04 and Debian 13. Download the x86_64 `.deb`.
- Fedora. Download the signed x86_64 `.rpm` and the accompanying public key.
- Arch Linux. Check out this tag and run `cd packaging && makepkg -fi`.
- **Axion Gallery**, only if your library is on a self-hosted Axion server:
  `proton-gallery-axion-v0.10.0.apk` installs next to the regular app, and
  `axion-gallery-0.10.0-x86_64-linux.tar.gz` holds the Linux desktop binary.
  Axion is not affiliated with Proton AG.

### Added

- Android: filter the Photos timeline and albums by photos, videos,
  screenshots or panoramas, and by favorites. On the timeline, also by media
  only on this phone or in Proton. One filter button in the top bar opens the
  choices; an active filter shows as a dot and as a chip above the grid that
  clears it. Filters reset when the app starts.
  Needs proton-gallery-app-rs 0.3.3.
- Android: a slim scrubber at the right edge while the grid scrolls. Dragging
  it names the date under the finger, as the headings at the current zoom name
  it, and shows the years along the track.

## 0.9.0

### Install

- Android 12 or later. Download the signed `proton-gallery-v0.9.0.apk` for
  arm64 or x86_64. It updates the regular Proton Gallery app in place.
- Windows 10 and 11 (x86_64). Download `proton-gallery-0.9.0-x64.msi`, or the
  portable `proton-gallery-0.9.0-x86_64-windows.zip`.
- Ubuntu 24.04 and Debian 13. Download the x86_64 `.deb`.
- Fedora. Download the signed x86_64 `.rpm` and the accompanying public key.
- Arch Linux. Check out this tag and run `cd packaging && makepkg -fi`.
- **Axion Gallery**, only if your library is on a self-hosted Axion server:
  `proton-gallery-axion-v0.9.0.apk` installs next to the regular app, and
  `axion-gallery-0.9.0-x86_64-linux.tar.gz` holds the Linux desktop binary.
  Axion is not affiliated with Proton AG.

### Added

- Axion build: albums hidden in Gallery are hidden on the Axion server too,
  where they leave the timeline and every listing, Proton's apps included.
  Albums hidden or shown in Axion's web app follow in Gallery. Needs
  proton-gallery-app-rs 0.3.2 and axion-client 0.1.3.

### Fixed

- Axion build: signing in again to an Axion server is now checked against the
  sign-in key pinned the first time, also after signing out. The pins are kept
  in `axion-pins.json` in the app's data folder; a server whose key changed is
  refused with "This server’s sign-in key changed".
- Axion build: a session saved before keys were pinned resumes instead of
  asking to sign in again.

### Changed

- The desktop and Android Axion builds share one sign-in crate (`pg-axion`),
  built on axion-client 0.1.2. CI checks that the Proton builds don't link
  axion-client.

## 0.8.0

### Install

- Android 12 or later. Download the signed `proton-gallery-v0.8.0.apk` for
  arm64 or x86_64. It updates the regular Proton Gallery app in place.
- Windows 10 and 11 (x86_64). Download `proton-gallery-0.8.0-x64.msi`, or the
  portable `proton-gallery-0.8.0-x86_64-windows.zip`.
- Ubuntu 24.04 and Debian 13. Download the x86_64 `.deb`.
- Fedora. Download the signed x86_64 `.rpm` and the accompanying public key.
- Arch Linux. Check out this tag and run `cd packaging && makepkg -fi`.
- **Axion Gallery**, only if your library is on a self-hosted Axion server:
  `proton-gallery-axion-v0.8.0.apk` installs next to the regular app, and
  `axion-gallery-0.8.0-x86_64-linux.tar.gz` holds the Linux desktop binary.
  Axion is not affiliated with Proton AG.

### Added

- An Axion build, for people whose library is on a self-hosted
  [Axion](https://github.com/narrrl/axion) server. Axion is not Proton; see the
  README's "Axion build". On the desktop it is `--features axion`; on Android
  the new `axion` product flavour, a separate app
  (`io.narl.protongallery.axion`) with Axion's name, icon and colours. It signs
  in to Proton too. The connection report says "Axion API" for an Axion
  server.

### Changed

- The regular build contains no Axion code and signs in to Proton only. The
  Android app is now the `proton` flavour: its ID, name and icon are
  unchanged, but debug APKs are under `apk/proton/debug/`.
- proton-sdk and proton-drive-rs 0.15.1, and the 0.3 Gallery crates
  (proton-gallery-drive-rs, proton-gallery-app-rs).

## 0.7.1

### Install

- Android 12 or later. Download the signed `proton-gallery-v0.7.1.apk` for
  arm64 or x86_64. It updates the regular Proton Gallery app in place.
- Windows 10 and 11 (x86_64). Download `proton-gallery-0.7.1-x64.msi`, or the
  portable `proton-gallery-0.7.1-x86_64-windows.zip`.
- Ubuntu 24.04 and Debian 13. Download the x86_64 `.deb`.
- Fedora. Download the signed x86_64 `.rpm` and the accompanying public key.
- Arch Linux. Check out this tag and run `cd packaging && makepkg -fi`.

### Fixed

- Phone backup no longer uploads a second copy when the reply to an earlier
  upload was lost. If a different photo already had the phone's name, the
  first copy went up as `IMG (1).jpg`, but the retry only checked `IMG.jpg`
  and uploaded again as `IMG (2).jpg`. Backup now checks every numbered name
  for the same bytes before it uploads.
- A photo that is backed up also always reaches the album its folder backs up
  into, even if the app is stopped between the two steps.
- The free-name lookup costs one request instead of up to twenty.

### Changed

- proton-sdk and proton-drive-rs 0.12.8. A folder's name-hash key is read
  once instead of before every upload into it. The SDK can also list photos
  that have no thumbnail without downloading anything, which a later change
  can use for the grid's unresolved tiles.
- proton-sdk and proton-drive-rs 0.12.10, proton-gallery-drive-rs 0.1.4 and
  proton-gallery-app-rs 0.1.2. A Photos thumbnail or preview that Proton just
  said does not exist is not asked for again for 30 minutes, so a grid
  scrolled back to it shows its fallback at once. A Photos event for the
  photo, a gap in the event feed or signing in again forgets the answer.
  Only a definite answer counts; a failed or timed-out request is asked
  again as before.
- proton-sdk and proton-drive-rs 0.12.11. A download over HTTP/2 can receive
  8 MiB of one response before it is read, instead of 2 MiB, so a full-size
  photo or video no longer stops twice for a round trip while it downloads.

## 0.7.0

### Install

- Android 12 or later. Download the signed `proton-gallery-v0.7.0.apk` for
  arm64 or x86_64. It updates the regular Proton Gallery app in place.
- Windows 10 and 11 (x86_64). Download `proton-gallery-0.7.0-x64.msi`, or the
  portable `proton-gallery-0.7.0-x86_64-windows.zip`.
- Ubuntu 24.04 and Debian 13. Download the x86_64 `.deb`.
- Fedora. Download the signed x86_64 `.rpm` and the accompanying public key.
- Arch Linux. Check out this tag and run `cd packaging && makepkg -fi`.

### The suite's look

- The accent is a flat violet instead of a gradient, and copper marks what is
  only on this phone, matching Proton Stream.
- In the photo viewer, the controls and details fade into the photo instead of
  sitting on flat black bands.
- The status in the top bar is short ("12,345 found", "Updating…") instead of
  wrapping into two cut-off lines.

### Places

- The map no longer starts over when backup, Drive indexing or a cover change
  touches the library. It scans again only after a Proton Photos sync, a
  sign-in or an album change, and a change during a scan queues one quiet
  rescan instead of restarting it.
- Android keeps the map's results between launches, so it shows them at once
  and checks again only when the library changed.
- On the desktop, returning to the map shows the last results, and a sync
  re-checks in the background without moving the view or the selection.
- The map fits the first photos it finds and afterwards moves only when the
  view would leave photos out.

## 0.6.1

### Install

- Android 12 or later. Download the signed `proton-gallery-v0.6.1.apk` for
  arm64 or x86_64. It updates the regular Proton Gallery app in place.
- Windows 10 and 11 (x86_64). Download `proton-gallery-0.6.1-x64.msi`, or the
  portable `proton-gallery-0.6.1-x86_64-windows.zip`.
- Ubuntu 24.04 and Debian 13. Download the x86_64 `.deb`.
- Fedora. Download the signed x86_64 `.rpm` and the accompanying public key.
- Arch Linux. Check out this tag and run `cd packaging && makepkg -fi`.

### Android

- Places no longer jumps and rescans whenever the library changes. The map
  fits your photos once, keeps the view you chose after that, and comes back
  at once when you return to it.
- The top bar stays in place when there is nothing to scroll.
- Add to album can unlock hidden albums, and adding to one hides the photos.
- A photo's details show where it was taken, with a link to it on the map.
- The mark on photos that are not backed up is smaller and lighter, so it no
  longer covers the grid when zoomed out.

## 0.6.0

### Install

- Android 12 or later. Download the signed `proton-gallery-v0.6.0.apk` for
  arm64 or x86_64. It updates the regular Proton Gallery app in place.
- Windows 10 and 11 (x86_64). Download `proton-gallery-0.6.0-x64.msi`, or the
  portable `proton-gallery-0.6.0-x86_64-windows.zip`.
- Ubuntu 24.04 and Debian 13. Download the x86_64 `.deb`.
- Fedora. Download the signed x86_64 `.rpm` and the accompanying public key.
- Arch Linux. Check out this tag and run `cd packaging && makepkg -fi`.

### The suite's look

- Proton Gallery now looks like Proton Stream and Proton Drive for Linux. The
  dark theme moves to their plum-black, on Android and on the desktop, and the
  light theme stays as it was.
- Android is set in Inter. Scripts Inter does not cover still use the system
  font.
- Corners follow one set of sizes everywhere, and buttons and the section
  switch are pills.
- The icon's violet-to-orchid gradient marks the chosen section, the sign-in
  button and the activity bar.
- A copper badge marks a photo that is only on this phone.
- The app menu opens with the mark and the name.

## 0.5.0

### Install

- Android 12 or later. Download the signed `proton-gallery-v0.5.0.apk` for
  arm64 or x86_64. It updates the regular Proton Gallery app in place.
- Windows 10 and 11 (x86_64). Download `proton-gallery-0.5.0-x64.msi`, or the
  portable `proton-gallery-0.5.0-x86_64-windows.zip`.
- Ubuntu 24.04 and Debian 13. Download the x86_64 `.deb`.
- Fedora. Download the signed x86_64 `.rpm` and the accompanying public key.
- Arch Linux. Check out this tag and run `cd packaging && makepkg -fi`.

### Windows

- Windows 10 and 11 (x86_64) get a release download: an installer
  (`proton-gallery-<version>-x64.msi`) and a portable zip. Both include
  everything the app needs, with the Places basemap and GStreamer for video.
- Videos play on Windows as they do on Linux, with seeking and volume. Hardware
  decoding goes through Media Foundation and Direct3D 11. Other formats are
  decoded by FFmpeg.
- The Windows app has its own icon, and a release build no longer opens a
  console window next to it.

### Drive galleries

- Scanning a Drive folder lists several subfolders at a time and retries a
  listing that drops, so large folder trees index faster and more reliably.
- A Drive gallery now updates on its own when files change in its folders,
  through the same periodic check that picks up settings from your other
  devices. A folder reached twice in one tree is indexed once instead of
  failing the scan.

## 0.4.0

### Install

- Android 12 or later. Download the signed `proton-gallery-v0.4.0.apk` for
  arm64 or x86_64. It updates the regular Proton Gallery app in place.
- Ubuntu 24.04 and Debian 13. Download the x86_64 `.deb`.
- Fedora. Download the signed x86_64 `.rpm` and the accompanying public key.
- Arch Linux. Check out this tag and run `cd packaging && makepkg -fi`.
  Windows users can build the desktop app from source.

### Places

- Places draws an offline basemap on desktop and Android: seas by depth,
  lakes, rivers, built-up areas, borders and town names, in light and dark,
  rendered tile by tile in the background through `proton-map-rs`. The map
  works offline, and opening Places sends no request.
- Markers show a photo from each place with its count, never overlap, and
  only name a place where the name fits. Zoom and fit sit in a floating pill,
  with a scale bar and the map credits on the map.
- Choosing a place opens its photos: a side panel on desktop, a sheet on
  Android. Progress shows as a chip with a bar while photos are checked.
- The basemap ships inside the APK (about 25 MB). The Linux packages fetch it
  with `scripts/fetch-basemap.sh`, which checks it against a pinned SHA-256.
  Without the file the map falls back to coarse outlines.

### Thumbnails

- Grid thumbnails load faster. A running sync no longer reloads the desktop
  timeline every few seconds or drops thumbnails in flight, and on Android a
  tile that scrolls away frees its download slot at once. Each thumbnail
  needs fewer requests to Proton (proton-sdk 0.12.3).
- The desktop grid keeps thumbnails on disk (256 MiB, least recently used
  dropped first), so a new launch shows the library without downloading them
  again. Hidden-album thumbnails are never written to disk, and signing out
  deletes the kept ones.
- Android shows thumbnails for Proton photos that were uploaded without one,
  such as Google Photos imports from older Proton Drive Linux releases. The
  app downloads the original once (images up to 40 MB, or the first second of
  a video), makes the thumbnail on the phone and keeps it in the thumbnail
  cache. At most two such downloads run at a time, only for tiles on screen,
  and never after a failed fetch. Photos Android cannot decode are
  remembered and not downloaded again.

### Desktop

- Unlock Hidden albums with your system sign-in through polkit on Linux or
  Windows Hello on Windows. Existing hidden settings are preserved.
- HD videos no longer flicker. Frames go straight into one GPU texture
  instead of being handed over as new images, one redraw late.
- A video that needs a codec which isn't installed now says which one. The
  Linux packages pull in GStreamer's bad plugins (H.264/H.265 parsers,
  hardware decoding).

### Sign-in and shared code

- Sign-in runs the same password, second-factor and mailbox-password steps
  as Proton Drive Linux and Proton Stream, through `proton_sdk::login`.
  Saved sign-ins and messages are unchanged.
- The desktop app keeps its sign-in through `proton-auth-rs`, the keyring
  store shared with Proton Drive Linux and Proton Stream. It reconnects when
  the Secret Service restarts, and on Linux a refreshed sign-in replaces its
  keyring item instead of editing it, so oo7 before 0.7.0 no longer loses it
  on reboot.
- The catalog, Proton adapter and app services moved to the
  [proton-rs](https://github.com/narrrl/proton-rs) workspace as
  `proton-gallery-rs`, `proton-gallery-drive-rs` and `proton-gallery-app-rs`,
  shared with Proton Drive Linux through crates.io. No behaviour change.

## 0.3.0

### Install

- Android 12 or later. Download the signed `proton-gallery-v0.3.0.apk` for
  arm64 or x86_64. It updates the regular Proton Gallery app in place.
- Ubuntu 24.04 and Debian 13. Download the x86_64 `.deb`.
- Fedora. Download the signed x86_64 `.rpm` and the accompanying public key.
- Arch Linux. Check out this tag and run `cd packaging && makepkg -fi`.
  Windows users can build the desktop app from source.

### Desktop and Drive

- Browse and manage Drive galleries inline in Proton Drive Linux Photos, with
  album covers, nested folders, public links, and gated access to hidden albums.
- Desktop gallery zoom uses Ctrl+mousewheel and keeps the pointer anchored.
- Drive gallery folders use cover cards in the same scroll area as their media.
- Browse Proton Photos with incremental sync, complete album loading state, and
  more responsive photo grids.

### Android

- Background Photos sync uses incremental Proton volume event cursors, with
  improved thumbnails and clearer loading and deletion updates.
- Hidden galleries can use covers from nested folders without exposing their
  contents in the public album list.
- Choose Android album covers from nested folders.

## 0.2.0

### Install

- Android 12 or later. Download the signed `proton-gallery-v0.2.0.apk` for
  arm64 or x86_64. It updates the regular Proton Gallery app in place.
- Ubuntu 24.04 and Debian 13. Download the x86_64 `.deb`.
- Fedora. Download the signed x86_64 `.rpm` and the accompanying public key.
  [Linux installation and signature verification](https://github.com/narrrl/proton-gallery/blob/v0.2.0/packaging/README.md)
- Arch Linux. Check out this tag and run `cd packaging && makepkg -fi`.
  Windows users can build the desktop app from source.
  [Desktop build guide](https://github.com/narrrl/proton-gallery/blob/v0.2.0/docs/DESKTOP.md)

### Desktop

- Browse Proton Photos albums and favorites in the redesigned Iced desktop
  app. Adjust grid density and open still photos with keyboard, zoom, and pan controls.
- Add Drive folders from **My files**, browse their media and nested albums,
  and unlock hidden albums with a local Gallery passphrase.
- Play and seek supported Proton videos on Linux with GStreamer. Windows
  displays a still preview for video.
- Install Linux launchers and their PNG and SVG icons through the native package manager.

### Android

- Photos and Albums now show a loading state while their contents arrive.
  Refresh becomes available after an empty result is confirmed, and progress
  indicators clear when their work completes.
- Manual and selection backups show when work is queued, running, or finished.

### Sync and sharing

- Gallery synchronizes selected Drive folders, album presentation settings,
  and hidden visibility through an encrypted Proton Drive device called
  **Proton Gallery settings**. Background settings checks use Proton volume
  event cursors. Media-library refresh still scans the selected scope.
- Create, copy, and revoke public viewer links for owned Drive folders.
  A link can have a password and expiry. Proton Photos albums use their own
  sharing model, and Gallery's public-link action is available in Drive.

**Upgrading with hidden albums?** Refresh the upgraded Android app first to
import settings already on your phone, then refresh your other Gallery devices.
Hiding controls visibility inside Gallery and its Android cloud picker.
The originals remain accessible in Proton Photos or Drive and through existing shares.

## 0.1.0

- Initial signed Android release with a combined phone and Proton Photos
  timeline, Proton Photos albums and favorites, automatic phone-folder backup,
  nested Drive galleries, and Android photo-picker integration.
- Included the source build for the Iced Photos browser and a local Arch recipe.
