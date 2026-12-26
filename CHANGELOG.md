# Changelog

All notable changes to PS Package Pusher. Versions follow Semantic Versioning.

## 1.2.1

### Fixed

- When Windows Firewall, a VPN or the router blocked the console from reaching the PC, every package could fail with RPI-01 "unreachable: Timeout" and no hint about the cause. The app now shows `FW-01`, which explains what to allow.

### Changed

- Built with Rust 1.101.0.

## 1.2.0

### Added

- Settings → "Find console" searches the local network for a console running Remote PKG Installer and fills in its IP. If it finds several, you choose one.
- When a newer version is on GitHub, a banner with a link is shown at startup. Nothing is downloaded automatically; the check can be turned off in Settings.
- Settings → Theme: follow Windows (default), dark or light.

### Changed

- All libraries updated to their newest versions, including the UI library (egui 0.38) and the HTTP client that talks to the console (ureq 3.6).

### Fixed

- The explanations for console errors 0x80990015 and 0x80991404 no longer mention old test versions.

## 1.2.0-rc.2

Test version, same features as 1.2.0-rc.1. Find console was tested against a mock console, not on a real PS4 yet.

### Changed

- All libraries updated to their newest versions, including the UI library (egui 0.38) and the HTTP client that talks to the console (ureq 3.6). Nothing should look or work differently; please report it if something does.

## 1.2.0-rc.1

Test version. Find console was tested against a mock console, not on a real PS4 yet. Sending and installing packages works as in 1.1.1.

### Added

- Settings → "Find console" searches the local network for a console running Remote PKG Installer and fills in its IP. If it finds several, you choose one.
- When a newer version is on GitHub, a banner with a link is shown at startup. Nothing is downloaded automatically; the check can be turned off in Settings.
- Settings → Theme: follow Windows (default), dark or light.

## 1.1.1

### Fixed

- Small license-only DLCs (unlock keys without data, usually under 1 MB) failed with RPI-01 0x80990004, because the console refuses them over the network. The app now recognizes them when they are added, marks them as `PKG-08` without sending them to the console, and explains how to install them from USB with Package Installer.
- The console error 0x80990004 now has an explanation in the error details.

## 1.1.0

### Added

- Windows notifications: when an install fails and when the queue finishes ("3 installed, 1 failed"), shown only while the app is in the background. Clicking the notification or the tray icon brings the app back.
- Settings → "Windows notifications" (on by default). While it is on, the app shows an icon in the system tray.

## 1.0.2

### Changed

- A finished install is now removed from the PS4 Downloads list (Notifications → Downloads) about a minute after it completes, so the list no longer fills up.
- The app version and a link to the GitHub releases are shown at the bottom of Settings.
- Cancelling an install is now written to the log.

### Fixed

- In a narrow window the Pause / Cancel buttons no longer overlap the progress numbers; the ETA (and if needed the speed) is hidden when there is no room.

## 1.0.1

### Fixed

- Opening Settings (or the firewall notice) no longer shows an empty PowerShell window for a few seconds while the firewall rule is checked.

## 1.0.0

First public release.

- Drag & drop of `.pkg` files and folders, Add files / Add folder; split packages joined automatically.
- Package details read locally: name, Title ID, version, type (game / update / DLC), game icon.
- Check before every install: already installed game → Skip / Reinstall (with "apply to all"); update/DLC need their game.
- Queue: reorder, pause / resume / cancel, progress, speed, ETA; kept across restarts, interrupted transfers resume.
- Uninstall from the console from the queue or by Title ID / Content ID, always confirmed.
- Error dialog with what / why / what to do, console error-code explanations and the console log; Log tab with filters and search.
- Settings with connection test; Windows Firewall rule helper (UAC); local HTTP server with Range support (> 4 GB).
- Windows light/dark theme, animations (respects "Show animations"), splash screen, English and Bosnian.

### Fixed

- Installs failed with RPI-04 when the console requested the package file with a query string in the URL (rc.4).
- Installs were refused with RPI-01 (0x80990015) after an earlier failed install of the same package. A failed install now removes its leftover download from the console; connection-lost errors keep it so Retry can resume.
- Queue: an ETA of 100 hours or more is hidden (early estimates are unreliable), and the ETA column is wider so it no longer overlaps the speed and percent.
- The console indicator in the header no longer stays at "Console: not checked" until Test connection is pressed. It is checked at startup and after Settings are saved, and updates when the console becomes reachable or unreachable.
