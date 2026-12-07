# Deskmate 0.9.6 - fixes after 0.9.5

A small version: it fixes the Disk health errors that filled the Home
Assistant log, the UAC prompt that turned *Session locked* on, and adds a
screen layout select. Thank you for the reports.

## Update

1. In HACS, update Deskmate to 0.9.6 and restart Home Assistant. Do this
   first. It alone stops the errors about *Disk health* on PCs that still run
   0.9.5.
2. On the PC, let Deskmate install the update (Settings → *Updates*), or
   install `Deskmate_0.9.6_x64-setup.exe` (or
   `Deskmate_0.9.6_arm64-setup.exe`) over the old version. Settings and
   pairing are kept.

## What is new

### Screen layout (#58)

*Screen layout* is a select with the four modes of the Windows+P menu: *PC
screen only*, *Duplicate*, *Extend* and *Second screen only*. It shows the
mode Windows is in and switches to the one you pick, for example to move
between a monitor and a TV. It is off until you turn it on (Sensors →
*System sensors*). With one screen connected Windows refuses the modes that
need a second one, and it refuses all of them while the PC is locked.

## What is fixed

- **Disk health** (#70, #67): the sensor is a text now, not a measurement.
  Home Assistant accepts its value and stops logging an error at every
  update. Disk health entities that never appeared show up after the update.
- **UAC and *Session locked*** (#65): the prompt for administrator rights no
  longer turns the sensor on. The lock screen, with the clock or with the
  PIN, still does.
- **Libre Hardware Monitor** (#66): when Windows refuses the query for its
  sensors, the app's log now says why, so the cause can be found. This does
  not yet fix an empty list: if you see "No sensors found", please add the
  log line to the issue.

## About *Wake screen* (#59)

*Wake screen* stays with the *Remote input* commands. Waking a screen that
Windows has switched off takes input, and Windows counts it as yours, so it
resets the idle time. The setting is the one place that says whether Home
Assistant may send any.

## Known limits

- The installer is not code-signed yet (#40). Windows SmartScreen asks once,
  and Smart App Control, where it is on, blocks the installer.
- The Linux apps are a preview, as in 0.9.0.
- This version was not tested end to end against a live Home Assistant.

## Requirements

- Windows 10 or 11, x64 or ARM64. Linux: see [LINUX.md](../LINUX.md).
- Home Assistant with the Deskmate integration 0.9.6 from HACS, or an MQTT
  broker.

## Assets

| File | For |
|---|---|
| `Deskmate_0.9.6_x64-setup.exe` | Windows 10 and 11, x64 |
| `Deskmate_0.9.6_arm64-setup.exe` | Windows 10 and 11, ARM64 |
| `deskmate-daemon_0.9.6_amd64.deb`, `deskmate-daemon_0.9.6_arm64.deb` | The Linux daemon on Debian, Ubuntu and their relatives |
| `deskmate-daemon-0.9.6-x86_64-linux.tar.gz`, `deskmate-daemon-0.9.6-aarch64-linux.tar.gz` | The Linux daemon on other distributions |
| `Deskmate_0.9.6_amd64.deb`, `Deskmate_0.9.6_arm64.deb` | The Linux desktop app on Debian, Ubuntu and their relatives |
| `Deskmate_0.9.6_amd64.AppImage`, `Deskmate_0.9.6_aarch64.AppImage` | The Linux desktop app on other distributions |
| `SHA256SUMS.txt` | The SHA-256 checksums of the files above |

`latest.json`, `Deskmate_0.9.6_x64-setup.exe.sig` and
`Deskmate_0.9.6_arm64-setup.exe.sig` are for the app's updater: Deskmate reads
them to find the update and check its signature. You do not need to download
them.
