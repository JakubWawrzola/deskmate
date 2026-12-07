# Changelog

All notable changes to Deskmate are documented here. Release-specific upgrade
notes and asset names are available in `docs/releases/RELEASE-*.md`.

## 0.9.6 - 2026-12-07

### Added

- **Screen layout** (#58): a select with the four modes of the Windows+P menu
  (*PC screen only*, *Duplicate*, *Extend*, *Second screen only*). It shows
  the mode Windows is in and switches to the one you pick. Windows only, off
  until you turn it on on the Sensors page.

### Fixed

- **Disk health broke Home Assistant** (#70, #67): `Disk N health` was
  declared as a measurement although its value is text, so Home Assistant
  refused the sensor and logged an error at every update. It is a plain text
  sensor now. The integration applies the same rule, so a PC that still runs
  0.9.5 is fixed by updating the integration alone.
- **The UAC prompt locked the session** (#65): while the Windows prompt for
  administrator rights was open, *Session locked* turned on. It now follows
  the lock state Windows reports.
- **A Libre Hardware Monitor that Deskmate cannot read leaves a trace** (#66):
  when a Windows query for its sensors fails, the log of the app says why.
  Until now the Sensors page only said that the program is not running.

### Changed

- The guide says why *Wake screen* is one of the *Remote input* commands (#59).

## 0.9.5 - 2026-11-23

### Added

- **A big picture in a notification** (#43): `image_placement: hero` on the
  notify action shows the picture across the top of the notification, and
  `inline` under the text. Without the field the picture stays small.
- **More screen time without Home Assistant**: a parent at the computer
  types an administrator password into the Windows prompt and the child gets
  15 more minutes, up to 60 a day. The button is on the "time is up"
  notification and on the Family page; Home Assistant shows the minutes and
  can turn the feature off.
- **Volume of single programs** (#44): the programs you list on the Sensors
  page each get a volume slider and a mute switch in Home Assistant, like
  their rows in the Windows volume mixer. Deskmate integration only, not
  MQTT.
- **Media player with a progress bar** (#41): the *Media* entity shows the
  album, the length of the track and where it is, and the bar can be dragged
  to seek. On Windows this works with players that report a timeline to
  Windows, on Linux with MPRIS players that have a position. On Windows the
  card also shows the cover of the track, while *Media title* is on.
- **Any reading of LibreHardwareMonitor as a sensor** (#42): power draw,
  clock speeds, fans, drive and power supply temperatures. While that
  program runs, Sensors → *Your sensors* lists what it reads, and each
  reading you pick becomes a sensor in Home Assistant.
- **GPU temperature without LibreHardwareMonitor** (#42): the sensor now
  reads what the graphics driver reports to Windows, as Task Manager does.
- **More hardware sensors without a driver** (#42): *Memory used* in MiB,
  *CPU speed* in MHz and *Disk activity* in percent, on Windows and Linux,
  and on Windows the health of each physical drive (`Healthy`, `Warning`,
  `Unhealthy`).
  They appear by themselves and can be switched off on the Sensors page.
- **Seven languages** (#48): the window, the tray menu, Deskmate's own
  notifications and the Home Assistant integration are in English, German,
  Spanish, French, Polish, Brazilian Portuguese and Simplified Chinese.
  Deskmate follows the language of the system, and Settings → *Language*
  picks another one. The Windows installer follows the language of Windows.
  Entity names stay in English. Most translations were
  not written by native speakers; CONTRIBUTING.md says how to correct one.
- **Current user stays right without a signed-in user** (#8): with the
  Deskmate service installed, the sensor shows `none` at the sign-in screen
  instead of the name it had last.
- **Screen time warnings you choose**: a *Warnings before the limit* text
  entity and a field on the Family page set when the "time is almost up"
  notifications come, for example `15, 5, 2`. Up to five times between 1 and
  120 minutes; empty keeps 10, 5 and 1.

### Changed

- **Away from home, the fallback address is tried within seconds.** Deskmate
  and the Deskmate service wait five seconds for an address to answer instead
  of leaving it to Windows (about 21 seconds), and an address that cannot be
  reached gives way to the other one at once instead of after two attempts.
  With no fallback address set, the status says how to add one.
- **User state shows `game` for borderless games**: a game in a window
  without a border used to count as `fullscreen`, like a film. It is a game
  now when its program runs from the folder of a game store, or is on the
  list on the Sensors page.
- After an update, the CPU temperature helper and the family restart helper
  are still copies of the older Deskmate, because replacing them needs an
  administrator. Their panels now say so and offer *Update helper*.
- The notification about a new Deskmate says to update the integration first
  when the connected one is older than the version on offer.
- Section headings in the window are darker and heavier (#46).

### Fixed

- **Session locked on the clock screen** (#45): the sensor turned on only
  once the password prompt was showing. It now turns on as soon as the
  session locks. The same check guards key presses, typed text, received
  files and system commands, so those are refused on the clock screen too.

## 0.9.0 - 2026-11-16

With the optional Deskmate service, the computer stays in Home Assistant
while nobody is signed in. Deskmate runs on Linux as a preview. The Windows
app can install signed updates after you say yes, and the Stream Deck plugin
can work through the app. The release also brings the
extras asked for on the forums: a media player, notification tags, and
sensors for the screen and the user's state. Upgrade notes:
`docs/releases/RELEASE-0.9.0.md`.

Update the Home Assistant integration first. Deskmate 0.8.5 keeps working
with the 0.9.0 integration, and Deskmate 0.9.0 still connects to the 0.8.5
integration, but the Deskmate service, the Linux daemon, the media player,
notification tags and the Connection sensor need the new one. Coming from
0.8.5 or older, install Deskmate 0.9.0 by hand once. From then on the
Windows app offers its own updates. The Deskmate service and the Stream Deck plugin are
optional and stay off until you install them in Settings.

### Added

- **Deskmate service** (#8): an optional Windows service that keeps the
  computer in Home Assistant while nobody is signed in, at the sign-in screen
  and after a restart. It reports the processor, memory, system drive,
  network, uptime and battery, and offers Sleep, Hibernate, Shutdown and
  Restart. Settings → *Deskmate service* installs it with one administrator
  approval. At sign-in the app takes the connection over and at sign-out the
  service takes it back; Home Assistant keeps the computer available in
  between. For five minutes after the computer starts or wakes up the service
  refuses the power buttons, so a misfiring automation cannot keep the
  computer off. It never shows notifications or receives files. It needs the
  Deskmate integration 0.9.0 (not MQTT). An app update brings a newer
  service. Press *Update* in Settings → *Deskmate service* to install it, and
  *Apply* to give it changed settings. Uninstalling Deskmate removes the
  service.
- **Deskmate for Linux**: a daemon run by systemd, for 64-bit x86
  and ARM, as a `.deb` and as a tarball with an install script. It reports
  the processor, memory, the root file system and other drives, network,
  uptime, battery and AC power, disk activity, CPU temperature and AMD or
  Intel GPU sensors. It offers Sleep, Hibernate where the computer can
  hibernate, Shutdown and Restart, and like the Windows service it refuses
  them for five minutes after start and wake-up. `sudo deskmate-service pair` takes the usual pairing code. See
  [docs/LINUX.md](docs/LINUX.md).
- **Linux desktop app**: the Deskmate window on Linux, as a `.deb` and an
  AppImage. It pairs over Link or MQTT and offers idle time, the *Session
  locked* sensor and the *Lock* button, media sensors, media keys and the
  media player, volume and mute, notifications, opening web pages, Link
  Files, widgets and dashboards. Receiving files is *Off* or *Accept
  automatically*; asking on the computer for each file is not offered yet. The
  tray needs an AppIndicator host and global hotkeys need X11. The pairing key
  goes to the keyring through the Secret Service. With the daemon on the same
  computer, the app and the daemon hand the connection to each other.
- **Signed automatic updates on Windows**: Settings → *Updates* has three
  modes. *Ask
  first* (the default) offers *Install now* and *Later* in a notification and
  on the Status page. *Install automatically* installs once the computer has
  had no input for five minutes and nothing runs full screen. *Only tell me*
  behaves as before. Deskmate installs only a higher version, downloaded from
  this project's GitHub releases and signed with the release key for that
  version. An update keeps the settings, the pairing, *Start with Windows*,
  the CPU temperature helper and the family protection. Home Assistant cannot
  start an update. On Linux the app only says that a release is out.
- **Stream Deck plugin connected to the app**: the plugin reaches Home
  Assistant through Deskmate, with the Home Assistant address and access
  token set in Deskmate under Settings → *Home Assistant API*, or directly
  with its own token. *Automatic* uses the app when it is
  reachable. A fourth key, *Deskmate Action*, runs a hotkey or tray quick
  action defined in Deskmate. The installer carries the plugin: Settings →
  *Stream Deck* has *Install plugin*, *Update plugin* and *Remove plugin*,
  and the switch *Let Stream Deck use Deskmate*, which is off by default.
  Needs Stream Deck 7.1 or newer. See [docs/STREAMDECK.md](docs/STREAMDECK.md).
- A *Media* player entity for any media card: play/pause, next, previous,
  volume and mute. It appears once *Media status* is on. Title, artist and app
  are sent only while their own sensors are on, and the volume only while the
  *Volume* sensor is on.
- `deskmate_link.notify` takes `tag` and `priority`. A notification with the
  same tag replaces the earlier one. On Windows build 22546 and newer,
  `urgent` asks Windows to show it during Do not disturb; Windows asks the
  user once whether to allow important notifications from Deskmate.
  `deskmate_link.clear_notification` removes a tagged notification from the
  screen and the notification centre, on every paired computer or on one.
  Tags, priority and clearing need Deskmate 0.9.0 for Windows on the
  computer.
- *Screen on* sensor, on by default, and a *Wake screen* button that turns
  the screens back on. *Wake screen* counts as input and sits behind
  *Remote input* in Settings, which is off by default.
- *Screen brightness* control, 0 to 100 %, for a laptop's own screen and
  monitors with DDC/CI. On by default; the Sensors page can switch it off.
- *User state* sensor, off by default: `normal`, `fullscreen`, `game`,
  `presentation` or `busy`, as Windows reports it.
- Idle time and *Last active* count game controllers (Xbox-style, through
  XInput) as well as the keyboard and mouse. Stick drift at rest does not
  count.
- A *Connection* diagnostic sensor for every Link computer, added by the
  integration: `app`, `service` or `daemon` while connected, `connected` for a
  client that does not identify itself, such as Deskmate 0.8.5 or
  DeskmateTV, and `sleeping`, `off` or `disconnected` when not. It stays available while the computer is
  offline, so automations can react to it.
- The Status page shows the version of the integration Deskmate is connected
  to.
- The integration understands three new frames: `info`, in which each side
  says what it is and which optional parts of the protocol it supports; a
  `declare` scoped to the machine, which limits a session to its own entities
  and removes none; and `bye`, which says why a session ends. See
  [docs/LINK.md](docs/LINK.md#session-frames).

### Changed

- The app says goodbye before the computer sleeps, shuts down or restarts,
  and hands over when you quit or sign out with the service installed. After
  a handover Home Assistant keeps the computer available for up to 15
  seconds, so the change between app and service leaves no gap. After sleep
  or shutdown the computer is unavailable at once, and the app reconnects as
  soon as the computer wakes up.
- In the integration, a computer becomes available with the first `declare`
  of a session instead of the handshake. While only the Windows service is
  connected, the entities that need a signed-in user show as unavailable
  (they are not removed, so names, areas and dashboards stay), and their
  commands fail with a message that names the Deskmate app.
- While only the Windows service is connected, `deskmate_link.notify`,
  `clear_notification`, `send_file`, `fetch_file` and the file requests of the
  Deskmate page fail at once with an error that says they need the Deskmate
  app with a signed-in user, instead of waiting for an answer.
- The integration works with the device registry of current Home Assistant,
  which keeps one device per config entry. Merging a duplicate entry keeps
  the computer's device with its name and area. Home Assistant 2024.11 and
  newer are still supported.
- The Stream Deck plugin is now *Deskmate for Home Assistant*,
  `com.deskmate.streamdeck`, built on Stream Deck SDK 3 and Node 24.
- The code is a Cargo workspace: `deskmate-core` holds what the app, the
  service and the daemon share.

### Fixed

- A Home Assistant dashboard path that starts with `//` is refused. Before,
  the leading slashes were stripped and `//host/x` opened the path `host/x`
  on the Home Assistant host.

### Security

- The Stream Deck plugin's settings pages no longer load their form library
  from the internet. A script loaded from there could have read the Home
  Assistant token stored in the plugin. The library now ships with the
  plugin.
- The Deskmate service runs as LocalSystem with two privileges left: shutting
  down the system, and bypassing traverse checking, which every process needs
  to open files. Its settings and keys are readable only by SYSTEM and
  Administrators. The threat model, including the install step, is in
  [docs/SECURITY.md](docs/SECURITY.md#the-deskmate-service).
- Signed updates are the one exception to the rule that Deskmate runs nothing
  it receives over the network. The app runs a Deskmate installer only for a
  higher version, downloaded from this project's GitHub releases and signed
  with the release key for that version. Home Assistant cannot start an
  update. See [docs/SECURITY.md](docs/SECURITY.md#updates).
- The Stream Deck channel is new and off by default. While *Let Stream Deck
  use Deskmate* is on, any program running as your Windows user can list
  your Home Assistant entities, call any Home Assistant service with the
  access token set in Deskmate and run your Deskmate hotkeys and tray quick
  actions. The plugin does not check which program serves the pipe it opens.
  See [docs/SECURITY.md](docs/SECURITY.md#the-stream-deck-channel).

## 0.8.5 - 2026-11-12

### Fixed

- *Start minimized to tray* was not saved (#11). The switch only took effect
  after *Save & reconnect* at the bottom of the Settings page, although *Start
  with Windows* right above it applies at once. Switched on and left alone, it
  was off again the next time Settings was opened, and Deskmate kept starting
  with its window open. It is now stored the moment it is switched.
- The Settings switches that apply at once (remote input, text-to-speech,
  branded toasts, update check) could show their previous state after leaving
  the page and coming back, and a later *Save* on any page stored that
  previous state again. The window now reads the stored settings back after
  each change.

## 0.8.4 - 2026-10-24

### Security

- The Home Assistant integration no longer shows a computer name taken from an
  unauthenticated connection in Repairs. A protocol v1 hello with a wrong MAC
  and a crafted name could, after three attempts from one address, create the
  *unpaired computer* issue with that text, and Repairs renders markdown, so
  the name could carry a link. The name pattern (`a-z`, `0-9`, `_`) is now
  checked for every protocol version before a failure is counted, logged or
  raised as an issue; other names become `?` and never reach the issue, its id
  or the log. Found in the review for the default HACS list. No change for
  paired computers.

## 0.8.3 - 2026-10-22

### Fixed

- Drive, GPU and temperature sensors could not be switched off (#9). They are
  found after Deskmate starts, and the Sensors page only listed what existed
  when its window first loaded. They now have their own *Hardware* panel, with
  *All on* and *All off*, and the list updates when sensors are found.

### Added

- **Disconnect** on the Status page and in the tray menu (#10). Deskmate stops
  connecting to Home Assistant until you press *Connect*, also after a
  restart. Useful while the integration is disabled in Home Assistant.

### Changed

- A rejected connection now also names a disabled or deleted Deskmate entry in
  Home Assistant as a possible cause.

## 0.8.2 - 2026-10-16

### Added

- **Press keys** controls (Commands page): a Home Assistant button that presses
  a key combination in the window in front, e.g. `Ctrl+F5` to reload the page
  in a browser, `Win+D` for the desktop, or several in a row. The keys are set
  on the PC; Home Assistant only presses the button. No PowerShell.

### Changed

- The Stream Deck plugin keeps its manifest as `manifest.template.json`;
  `npm run build` writes the real one. The HACS checks allow one
  `manifest.json` per repository.
- Roadmap: Deskmate as a Windows service for sensors while nobody is signed
  in (#8).

## 0.8.1 - 2026-10-14

Microphone and sound devices, screen time and family rules that work on the PC
itself, and Files and Clipboard as their own pages. Upgrade notes:
`docs/releases/RELEASE-0.8.1.md`.

### Added

- **Mute microphone** switch and **Microphone volume** slider (asked for on
  Reddit, as in HASS.Agent). Mutes the default recording device and the call
  device when that is another one.
- **Sound output** and **Sound input** lists that switch the Windows default
  device for apps, media and calls. Devices plugged in or out show up on
  their own.
- **Screen time and family rules** (Family page, off by default): screen time
  today per Windows account, a daily limit with extra time for today, allowed
  hours, warnings at 10, 5 and 1 minute, lock or sign out when the time is up,
  a button that asks Home Assistant for more time, a block list for programs,
  and *Lock with message*. Counted and enforced on the PC, also offline.
- **Protect this account** (one administrator password): Windows starts
  Deskmate again within a minute, the rules can only be changed in Home
  Assistant, and Home Assistant puts back a rule changed on the PC.
- **Sign out** button.
- **Files** page: receiving files, shared folders and the recent transfers
  from the security log. **Clipboard** page: both clipboard permissions. Both
  were panels in Settings.
- The integration supports `select` entities, a text `pattern`, and values that
  Home Assistant keeps for a protected account.

### Fixed

- *Mute audio* over the Deskmate integration always showed as on: the PC sent
  the state as text, which Home Assistant read as true. The PC now sends a
  boolean and the integration also reads the old text.

### Changed

- The integration's manifest passes hassfest: keys in the required order and
  `camera` declared as an after-dependency (camera frames for TV
  notifications). Its documentation link points to the guide.
- The repository validates itself on every push: the HACS action and hassfest
  (`.github/workflows/validate.yml`).

## 0.8.0 - 2026-10-13

Requests from issues, Reddit and Facebook: your own sensors and program
controls, a dark theme, Home Assistant dashboards in a window, CPU temperature
through PawnIO. Upgrade notes: `docs/releases/RELEASE-0.8.0.md`.

### Added

- **Your own sensors** (#5): program running, window open, Windows service
  state, and PowerShell output on its own interval. Sensors page → Your
  sensors.
- **Program controls without PowerShell**: start a program, file or URL, and
  stop a program by name, as Home Assistant buttons (Commands page).
- **Last active** sensor (#5): the time of the last keyboard or mouse input,
  for presence, like HASS.Agent's LastActive. Off by default.
- **Dark theme** (#5): follows Windows, or pick light or dark under Settings →
  Appearance.
- **Home Assistant dashboards in a Deskmate window**, from the tray, a hotkey
  or a quick action.
- **CPU temperature through PawnIO**: Settings → CPU temperature installs an
  optional helper (one UAC prompt) that reads Intel and AMD Ryzen sensors and
  feeds the existing CPU temperature sensor. x64 only.
- **DeskmateTV groundwork** (preview, no build published yet): a Deskmate for
  Android TV and Google TV ([docs/TV.md](docs/TV.md), source in `tv/`). The
  integration supports TV nodes now; the TV app ships once it is stable.
  `deskmate_link.tv_update` appears only when a TV is paired. The app
  connects over the same encrypted Deskmate Link and lets a Home Assistant
  assistant read the screen as compact text, click by number or
  label, use the D-pad, type, open apps and deep links, switch HDMI inputs,
  control the media session and show bubbles on screen. Silent, no speech.
- The integration recognises TV nodes: `tv` requests with `tv_res` answers
  (`hub.async_tv_request`), a connection entity that stays available when the
  TV is off, and `deskmate_link.tv_update`, which pushes a new build to the TV.
  A newer `DeskmateTV-<version>.apk` in `/config/deskmate_tv` is sent
  automatically when the TV connects.
- `deskmate_link.notify` to a TV accepts a camera entity as `image`; Home
  Assistant sends a frame with the message.
- An app health entity on the TV shows `ok` or what is missing (accessibility
  service, notification access, watchdog permission), so a broken setup is
  visible in Home Assistant without walking to the TV.

### Changed

- New installs use the Deskmate integration (Deskmate Link) by default; MQTT
  stays available, and existing MQTT setups are not switched.
- `deskmate_link.notify` without `node_id` goes to computers only, never to a
  TV. The Deskmate page and the file services skip TV nodes.

### Fixed

- "Start with Windows" switched itself off after every update (#7): a newer
  installer runs the old uninstaller, which removed the Run entry. The choice
  is now remembered and restored on the next start.

## 0.7.3 - 2026-10-10

Fixes from the second round of feedback in #2.

### Fixed

- **Reconfigure showed four unlabelled arrows.** The menu labels sat at the
  wrong level in the translation files, so Home Assistant never found them.
  Choosing the second arrow to get the pairing code generated a new key and
  cut off the existing install.
- The option that shows a paired computer's code again is now called **Show the
  pairing code** and is meant for a reinstalled Deskmate as well as for another
  Windows user. Generating a new key says that the current one stops working.
- A pending entry was titled "Deskmate (oczekuje na parowanie)" in every
  language. It is "Deskmate (waiting for pairing)" now, existing ones are
  renamed on start, and the integration's error messages and action
  descriptions are in English (Polish translation included).
- **Uninstalling with "Delete the application data"** left the settings in
  `%APPDATA%\Deskmate`, the saved keys in Credential Manager and Deskmate's
  registry entries behind, so a reinstall picked them up again. The
  uninstaller now removes all of them; received files stay.
- "Connection error ... (os error 10013)" now says that Windows blocked the
  connection, usually a firewall or antivirus such as Bitdefender, and what to
  do. Refused and unreachable connections get a hint as well.
- The Home Assistant API panel in Settings no longer suggests that *Save &
  test* checks the main connection; it tests the optional API only.

## 0.7.2 - 2026-10-05

### Fixed

- **Camera in use** and **Microphone in use** stayed off on current Windows 11
  builds (#4). Deskmate read `CapabilityAccessManager\ConsentStore`, where a
  `LastUsedTimeStop` of 0 meant "in use"; Windows now keeps a past timestamp
  there while an app is still capturing. The microphone sensor now looks for
  an active Core Audio recording session, the camera sensor listens to the
  Media Foundation sensor activity monitor. The registry is only a fallback
  when those are unavailable. Neither opens the camera or microphone.

## 0.7.1 - 2026-10-01

Fixes from the first GitHub issues, several Windows users on one PC, an update
check. Upgrade notes: `docs/releases/RELEASE-0.7.1.md`.

### Added

- **Several Windows users on one computer** (#3). In Home Assistant,
  *Reconfigure → Pair another Windows user* shows a code that lets another
  Windows account join the same device. Only one account holds the connection
  at a time, the one in use; switching users hands it over within seconds.
  Each account installs Deskmate for itself, as before, without administrator
  rights.
- **Update check**: once a day the app asks GitHub for the latest release and
  shows a newer one in the tray menu, on the Status page and once as a
  notification. Nothing is downloaded. Settings → Updates turns it off or checks
  right away.
- The sidebar page is now called **Deskmate**, with a **Computers** tab next to
  Files: which computers are paired, online, app version, encryption, and
  links to each device page and the integration.
- The integration shows the Deskmate icon in Home Assistant 2026.3 and newer.
- One user guide, `docs/GUIDE.md`, from installation to automations and
  troubleshooting. Release notes moved to `docs/releases/`, planning notes to
  `docs/dev/`.

### Changed

- The Home Assistant integration and the HACS entry are named **Deskmate**
  (the domain stays `deskmate_link`, nothing needs reconfiguring). The app
  calls the transport "Deskmate integration"; *Deskmate Link* remains the name
  of the protocol.
- Notifications are labelled "Deskmate" instead of "HomeOS". The old
  `HomeOS.lnk` Start Menu shortcut is removed; the installer's `Deskmate`
  shortcut carries the notification identity instead.

### Fixed

- Bitdefender quarantined `deskmate.exe` when notifications were used (#2).
  The notification shortcut was written by PowerShell compiling C# and
  notifications with buttons went through PowerShell as well, a pattern
  antivirus heuristics treat as malware. Both now run inside the app; no
  PowerShell is started except for custom commands.
- The widget panel could not be moved or closed: its window had no permission
  to start dragging or hide itself (#2).
- On toggles were drawn as a solid black pill in some WebView2 versions,
  because the knob had no horizontal anchor (#2).
- The main window opened behind other windows after installation, and starting
  Deskmate again while it ran in the tray did nothing. Both now bring the
  window to the front (#2).

### Security

- Text typed by `type_text` is filtered to printable characters. Enter, Tab,
  Esc and other control characters were delivered as real key presses, so typed
  text could submit itself, for example as a command in a focused terminal.
  Thanks @anupamme (#1).

## 0.7.0 - 2026-09-24

Files between your phone or laptop and the PC, through Home Assistant. How to turn
it on: `docs/releases/RELEASE-0.7.0.md`.

### Added

- **Deskmate Files** page in the Home Assistant sidebar (administrators only):
  send files from a phone or laptop to a paired computer with progress per
  file, browse the folders the computer shares and download from them. Works in
  the Home Assistant mobile app.
- Receive files on the computer: Settings → Receive files, off by default, with
  *Ask on this computer* or *Accept automatically*, a target folder
  (`Downloads\Deskmate` by default) and a size limit (256 MB by default, shared
  with reads). A toast confirms each received file.
- `deskmate_link.send_file` and `deskmate_link.fetch_file` services for
  automations, limited to `allowlist_external_dirs`.

### Fixed

- A confirmation dialog on the computer (custom command, clipboard write)
  stalled the whole Link session until someone answered, and Home Assistant
  dropped the connection after missed pings. Commands and file requests now run
  alongside the session.
- Unit tests no longer write into the real security log.

### Security

- Received files: plain file names only, no overwrite, `.part` then rename
  after a SHA-256 check, Mark-of-the-Web applied, stalled uploads removed after
  two minutes and when the session ends, at most four at a time.

## 0.6.0 - 2026-09-23

Protocol v2 for Deskmate Link, a fix for duplicated entities after re-pairing,
and one pairing code instead of a key plus an address.

Update the Home Assistant integration first. Deskmate 0.6 speaks only protocol
v2, which integrations older than 0.6.0 reject. Setup and upgrade steps:
`docs/releases/RELEASE-0.6.0.md`.

### Added

- Pairing code (`DMP1.`) in the integration's pairing dialog. It carries the key
  and Home Assistant's local and remote addresses; pasting it in the Deskmate
  wizard or Settings fills in every Link field.
- Home Assistant tells Deskmate why a handshake failed: wrong key, clock more
  than 90 s off, cascade on one side only, or an unsupported protocol version.
  A wrong clock used to look exactly like a wrong key.

### Fixed

- Pairing again after a failed attempt no longer duplicates the computer. The
  entry the computer connects with takes over the old entry's entities, keeps
  their entity IDs and history, and removes the old entry. Adding the
  integration while an entry still waits for pairing shows that entry's code
  again instead of creating another one.
- Hardware sensors (GPU usage, GPU memory, temperatures) no longer disappear and
  reappear in Home Assistant. A failed PDH or WMI read used to withdraw the
  entity on the spot; PDH reads now retry when the GPU engine list grows
  mid-read, and a sensor is withdrawn only after about 2.5 minutes without data.
  This hit desktops with a discrete GPU and LibreHardwareMonitor the most.
- Saving settings validates every key before touching Credential Manager. A
  failed cascade check could previously delete the stored pairing key and leave
  the computer unpaired.
- Renaming the node keeps the pairing key, the cascade key and the Home
  Assistant token. The pairing key used to be deleted and the other two were
  orphaned.
- The English translation of the integration was missing the cascade menu.
- Downloaded toast images are deleted ten minutes after display and at startup.
  Camera snapshots used to accumulate in `%TEMP%`.
- The unit test for the Link frame codec did not compile.

### Security

- Link protocol v2: ephemeral X25519 per connection mixed with the pairing key
  (forward secrecy), a MAC over the whole handshake transcript including the
  cascade flag and both public keys, and length-prefixed encoding for all MAC
  and KDF input. Existing entries accept v1 until the first v2 connection and
  refuse it afterwards.
- Toast buttons carry a single-use random token. Before, any web page or program
  could launch `deskmate:action?name=...` and fire Home Assistant automations.
- Content Security Policy for the app's web view (was disabled).
- Pairing keys and session keys are wiped from memory after use.
- `ws://` Link addresses are accepted only for LAN, `.local`, `.lan`,
  single-label names and Tailscale; internet-facing addresses need `wss://`.
- The cascade key must differ from the pairing key.
- The toast branding script runs through `-EncodedCommand` instead of a
  fixed-name script file in `%TEMP%`.

## 0.5.0 - 2026-07-31

Deskmate Link becomes the recommended way to connect. The integration is
installable through HACS, pairing no longer asks you to retype a device name,
and a failed connection finally says why.

### Added

- The Home Assistant integration ships in this repository under
  `custom_components/deskmate_link` and installs through HACS.
- Cascade encryption: an opt-in second layer of ChaCha20-Poly1305 wrapped around
  the existing AES-256-GCM, keyed separately and derived with its own HKDF
  labels. Configured under the new **Geeky stuff** tab and enabled in Home
  Assistant through *Reconfigure → Enable cascade encryption*.
- `Presenting or full screen` binary sensor, driven by the same shell signal
  Windows uses to suppress its own notifications — a full-screen app, a game,
  a presentation or Do Not Disturb.
- `Mute audio` switch for the default playback device, which also follows mute
  changes made on the computer itself.
- Home Assistant keeps the last entity declaration, so entities exist
  immediately after a restart instead of appearing only once the computer
  reconnects. This is the equivalent of MQTT's retained discovery and was the
  last thing Link was missing before it could replace MQTT.
- Reconfigure flow for a paired entry: rotate the pairing key, or unbind it from
  a computer so another one can take it over, without deleting entities.
- `docs/AI-DEPLOY.md`, a deployment procedure written for an AI assistant, and
  `docs/MIGRATION.md` for moving an existing MQTT setup across.

### Fixed

- **Toast action buttons now render.** Two independent faults produced the same
  symptom, which is why this took so long to pin down. Windows silently drops
  `<actions>` unless the sending application registers a toast activator CLSID,
  which an unpackaged app has to do for itself — Deskmate now registers one on
  startup and writes it into its Start Menu shortcut. Separately,
  `tauri-winrt-notification` 0.8 creates each `<action>` element, sets its
  attributes and never appends it to `<actions>`, so any toast sent through the
  crate arrived with an empty action list. Notifications carrying buttons now
  use Deskmate's own notification XML, which is correct. Clicks travel over the
  `deskmate:` protocol, so no COM server has to run.
- The Start Menu shortcut is rewritten whenever the identifiers it carries
  change. It used to be written once and never corrected, so a shortcut created
  by an older build kept pointing at an identifier that no longer existed.
- A rejected handshake is no longer a silently closed socket. Home Assistant
  answers with a reason, Deskmate distinguishes a refused pairing from a lockout
  and from a network failure, and Home Assistant raises a repair issue naming
  the computer that keeps failing.
- Failed authentication backs off (5, 15, 30, 60 seconds) instead of retrying
  every two seconds, which used to flood the Home Assistant log and keep the
  computer permanently locked out.
- Pairing no longer asks for a node id. An entry binds itself to the first
  computer that authenticates with its key, removing a whole class of silent
  failure where the two sides disagreed about a name.

### Changed

- New installations default to Deskmate Link; existing configurations keep the
  transport they already use.
- Handshake lockout is counted per computer and address rather than per address
  alone, so one misconfigured machine cannot lock out a working one behind the
  same public address.

### Security

- Handshake nonces are single-use. A captured `hello` replayed inside the clock
  tolerance window could previously terminate the live session; verifying a
  handshake no longer touches session state at all.
- Cascade keys are stored in their own Windows Credential Manager entry and are
  redacted from Home Assistant diagnostics.
- A mismatched cascade setting is rejected rather than negotiated down to the
  weaker single layer.

## 0.4.0 - 2026-07-20

### Added

- Optional encrypted Deskmate Link transport running in parallel with the
  existing MQTT transport; MQTT remains the default.
- Link parity for text entities and hotkey events, including full re-declare
  after configuration changes so Home Assistant can prune removed entities.
- Dynamic hardware sensors for GPU usage and memory, disk capacity and I/O,
  plus CPU/GPU temperatures when Windows exposes a reliable provider.
- Link Files v1 with read-only list/stat/read operations, an empty default
  root allowlist, path containment checks and a local security audit log.

### Security

- Link session traffic uses RustCrypto AES-256-GCM, HKDF, HMAC and SHA-256
  with anti-replay counters. Pairing keys remain in Windows Credential Manager.
- Files rejects parent traversal, UNC/device paths, alternate data streams and
  reparse points. Reads are limited to 256 KiB per chunk and 16 MiB per file.

### Compatibility

- Windows 11 x64 and ARM64 installers are built separately.
- Existing MQTT configurations continue to work without enabling Link or file
  access. File access stays disabled until the user adds an allowed root.

## 0.3.1 - 2026-07-15

- Security hardening release: MQTT TLS defaults, split clipboard policies,
  URL allowlists, command confirmation and stricter rate/size limits.
- Full notes: `docs/releases/RELEASE-0.3.1.md`.
