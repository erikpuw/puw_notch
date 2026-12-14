<p align="center">
  <img src="assets/puw_1024.png" width="112" alt="PUW Notch icon">
</p>

<h1 align="center">PUW Notch</h1>

<p align="center"><b>A notch that lives on your Windows.</b></p>

<p align="center">
  Music, tasks, notifications, weather, a calendar and a tiny robot, tucked into the top edge of your screen, Dynamic Island style.<br>
  Written in Rust, ~1235 KB exe, no WebView, no Visual C++ Redistributable to install.
</p>

<p align="center"><a href="README.md">Tiếng Việt</a> · <b>English</b> · <a href="https://github.com/erikpuw/puw_notch/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puw_notch?label=Latest" alt="Latest release" valign="middle"></a></p>

> **Download only from the author's source.** PUW Notch is published by its author (erikpuw) only at [github.com/erikpuw/puw_notch](https://github.com/erikpuw/puw_notch). A copy from anywhere else (file-sharing sites, other repositories, repackaged builds, files sent over the internet) is not controlled by the author and comes with no guarantee: it may have been modified or had code added. Use only the build in this repository's [Releases](https://github.com/erikpuw/puw_notch/releases).

## Features

| Feature | What it does |
|---|---|
| **Notch** | Clock, battery ring and music waves. Hover to open the panel. Two looks, chosen in Settings: ears or a floating pill. |
| **Bubble** | While Focus runs, a live task is going or a reminder is due, a round bubble splits off the notch like a drop of water and sits on its right. Click it to open the matching page. It merges back while the panel or a banner is open and splits off again afterwards. |
| **Stays clear** | Shrinks when it would cover text underneath, hides during fullscreen games and videos. It still shows in recordings and screen shares, except with Liquid Glass on. |
| **Banners** | Windows notifications, volume, brightness, mic, Caps/Num Lock, battery, USB, Wi-Fi, Bluetooth, airplane mode. Notifications that arrive together show one after another. |
| **Network banners** | Wi-Fi, Bluetooth and airplane mode each have their own banner. When Wi-Fi comes on or airplane mode goes off, the banner lists each step (the connection, the VPN, Bluetooth devices) with a green tick when done. Switching off and on quickly keeps only the last state. |
| **Live tasks** | Copying, deleting files, downloads and builds show in the bubble while they run, and a banner tells the result. Off by default, [details](#live-tasks). |
| **Approve on the notch** | Questions from Claude Code, Codex and Antigravity show as banners, click **Allow** / **Deny**. No auto-approve. Setup [below](#setting-up-claude-code-optional). |
| **Robot** | After 30 s without input a robot face replaces the clock: it cheers when the battery is full and is sad when it is low. Toggle in Settings. |
| **Light** | About 7 MB of RAM and 0 % CPU at rest, about 14 MB while music plays, about 22 MB with the Music page open ([Task Manager pictures](#light-and-the-tray-menu)). |
| **Tray** | Settings…, About, Quit. Settings opens its own window: Overview, Look, Pages, Features, System and About. |

A page hidden in Settings stops completely.

**Start with Windows** asks for administrator permission once. From then on the notch starts after you sign in, administrator windows included. Untick it to turn it off.

**10 pages**, switched with ‹ › or by putting the mouse on the page dots: they open into a row of icons to pick a page at once.

| Page | What it does |
|---|---|
| **Music** | Cover, synced lyrics, playback controls, drag the bar to seek (Windows, iTunes, foobar2000). The lyrics button widens the panel; the background follows the cover. |
| **Notes** | Notes and appointments in one list. Type "Call 20:00" or "Dentist 28/10 14:30". Overdue shows red; ⚙ picks a reminder. |
| **Task** | Weekly, monthly or quarterly chores, with a week strip of coloured dots. Reminds you right at the scheduled deadline (and at startup from 7 days ahead when enabled) with a card in the middle of a blurred screen. "Done" closes that round; "Remind me later" asks again in 30 minutes (you can change it). |
| **Focus** | Pomodoro: the whole cycle (4 rounds of 25 min, breaks of 5 and 15) on one strip. While it counts, the bubble shows the minutes left. When a segment ends a banner says so and the next one starts by itself. |
| **Notifications** | The ~30 latest Windows notifications, click to open the app. "Clear all" only hides them in the notch. |
| **Health** | Water and stand-up reminders as a bubble, a round button to log them, settings under ⚙. |
| **Weather** | Type a city once: temperature, the next 5 slots on a curve with the chance of rain, feels like, humidity, wind, °C \| °F. The sun button switches to the sun's path. Open-Meteo data, or wttr.in when Open-Meteo runs out of requests. |
| **Calendar** | One month, weeks from Monday, the picked day large on the left. No holidays. On a PC set to Vietnam, China, Hong Kong, Macao, Taiwan or Korea, a **Solar \| Lunar** choice shows the lunar calendar. |
| **Limits** | 5-hour and weekly limits of Claude, Codex and Antigravity, a tab per app, only for the apps on the PC. A banner warns at 80 % and 95 %. |
| **LocalSend** | Send and receive photos, files, or copied text with phones and computers on the same Wi-Fi using the [LocalSend](https://localsend.org) app (free on the App Store and Google Play). Receiving stays off until you open this page so nothing arrives by mistake; dragging a file to the top edge opens the page for you, and closing the panel moves active progress to the side bubble. |

The Limits page reads this PC only and sends nothing: Claude from the file its desktop app writes (Claude Code in a terminal through `statusLine`), Codex from the session logs in `~/.codex`, Antigravity from the app itself while it is open.

Credits: weather data [Open-Meteo](https://open-meteo.com) (CC BY 4.0) and [wttr.in](https://wttr.in), weather and battery icons [Lucide](https://lucide.dev) (ISC), banner icons [Tabler Icons](https://tabler.io/icons) (MIT).

## Live tasks

Turn on in **Settings → Features → Live activities** (off by default). While a task runs, the bubble beside the notch shows a percent ring; downloads and builds have no percent, so the ring spins. It follows one task at a time, Explorer first, then downloads, then builds. A banner tells the result when it ends.

- **Explorer:** copying, moving, deleting and extracting, with the percent. It cannot catch an operation that is too quick or has no progress window.
- **Downloads:** the Downloads folder Windows is set to and the download folders of Edge, Chrome and Brave. When it finishes, the banner shows the file name and size; click it to open the folder. No percent, and Firefox is not supported yet.
- **Builds:** cargo, msbuild, dotnet, make, cmake, ninja and go run from a terminal. The end shows a green tick or a red ✕ by the exit code.

## Screenshots

| Screenshot | Screenshot |
|---|---|
| ![Music](assets/screenshots/en/page-music.png)<br>**Music**: cover, title, lyrics, background and aurora line in the cover's colours | ![Music, nothing playing](assets/screenshots/en/page-music-empty.png)<br>**Music** with nothing playing |
| ![Notes](assets/screenshots/en/page-tasks.png)<br>**Notes**: notes and appointments in one list | ![Notifications](assets/screenshots/en/page-notifications.png)<br>**Notifications**: each with its app's icon |
| ![Focus](assets/screenshots/en/page-focus.png)<br>**Focus**: the whole Pomodoro cycle on one strip | ![Pill while counting](assets/screenshots/pill-focus.png)<br>**Bubble** while it counts: the minutes left |
| ![Health](assets/screenshots/en/page-health.png)<br>**Health**: water and stand-up reminders | ![Banner](assets/screenshots/en/banner.png)<br>Notification **banner** |

![Music with lyrics](assets/screenshots/en/page-music-lyrics.png)<br>**Music** with lyrics: the panel widens, the line being sung lit in the middle, the aurora line swaying along the bottom

![Quick page picker](assets/screenshots/en/page-nav.png)<br>**Quick page picker**: put the mouse on the page dots and they open into a row of icons, click one to jump straight to that page

| ![Weather](assets/screenshots/en/page-weather.png)<br>**Weather**: large icon, temperature, a curve over the next 5 slots with the chance of rain, a blue dot at the current hour, °C / °F buttons | ![The sun's path by day](assets/screenshots/en/page-weather-sun.png)<br>**By day**: a blue arc from sunrise to sunset, the sun standing at the time now | ![The sun's path by night](assets/screenshots/en/page-weather-night.png)<br>**By night**: a crescent moon walks the arc from sunset to sunrise |
|---|---|---|

| ![Calendar](assets/screenshots/en/page-calendar.png)<br>**Calendar**: the day large, weeks from Monday, ‹ › change the month | ![Lunar calendar](assets/screenshots/en/page-calendar-lunar.png)<br>**Lunar**: the Solar \| Lunar choice swaps the grid's numbers (only where the region has one) |
|---|---|

| ![Task](assets/screenshots/en/page-task.png)<br>**Task**: this week with a coloured dot per day, and the scheduled tasks on the right | ![LocalSend](assets/screenshots/en/page-localsend.png)<br>**LocalSend**: drop files or paste text on the left, click a nearby phone or computer on the right to send |
|---|---|

| ![Wi-Fi on](assets/screenshots/en/banner-wifi.png)<br>**Wi-Fi on**: the connection, then the VPN that was up before | ![Airplane mode off](assets/screenshots/en/banner-airplane-off.png)<br>**Airplane mode off**: the steps are listed from the start and tick off as they happen |
|---|---|
| ![Airplane mode on](assets/screenshots/en/banner-airplane-on.png)<br>**Airplane mode on**: Wi-Fi, Bluetooth and the VPN go off with it | ![Two Bluetooth devices](assets/screenshots/en/banner-bluetooth.png)<br>**Bluetooth**: two or more devices, a line each with its battery |

**Limits** of Claude, Codex and Antigravity. The Codex tab names the plan of the account in use; a free plan counts 30 days:

| Claude | Codex (free plan, 30 days) | Antigravity |
|---|---|---|
| ![](assets/screenshots/en/page-usage-claude.png) | ![](assets/screenshots/en/page-usage-codex.png) | ![](assets/screenshots/en/page-usage-antigravity.png) |

**Water and stand-up reminders**: when one is due, a water drop or a walking figure splits off beside the notch and stays until you log it on the Health page ("Later, 10 min" is there too) or click the bubble. Reaching the day's water goal shows a banner:

| Time to drink | Sitting too long | Goal reached |
|---|---|---|
| ![](assets/screenshots/bubble-water.png) | ![](assets/screenshots/bubble-standup.png) | ![](assets/screenshots/en/banner-water-goal.png) |

**Approve on the notch**: a click answers.

| Claude (a multiple-choice question) | Antigravity (permission to use a tool) |
|---|---|
| ![](assets/screenshots/en/banner-approve-claude.png) | ![](assets/screenshots/en/banner-approve-antigravity.png) |

**Frosted glass pages** (Settings, Look): expanded pages are see-through, with a lightly blurred backdrop and a light rim around the edge. The ears style leaves the top edge open, so no bright line sits against the screen edge. Under **Glass style** there are three choices: **Raised** (the default, with a rim and edge light), **Flat** (no rim, just the blurred backdrop) and **Liquid Glass** (the edge bends what is behind it, like real glass). **Glass tone** has three choices: **Windows** (the default, follows light or dark with the system), **Light** (the glass as usual) and **Dark** (an extra black layer over the glass, still see-through). The settings window always stays dark.

| Ears | Pill |
|---|---|
| ![](assets/screenshots/glass-ears.png) | ![](assets/screenshots/glass-pill.png) |

**Liquid Glass**: the middle of the glass is blurred as much as the **Glass blur** slider says, while the edge stays sharp and bends whatever sits behind it. The light rim sits only on the top edge and the two upper corners, with no bright line down the sides or along the bottom. Text, icons and lines on the glass change colour with how bright the things behind it are: dark over a light backdrop, white over a dark one, so the notch stays readable on a light desktop. Colours of their own, such as the battery, the approve button or a progress ring, stay and get deeper over light. To do this the notch reads the desktop behind it through Desktop Duplication and hides itself from that path only. Screenshots and most recording and sharing tools still see the notch, except tools that also read the screen through Desktop Duplication (OBS Display Capture in DXGI mode, for example). The two pictures below are real screenshots: the Notes page over a colourful wallpaper.

| Ears | Pill |
|---|---|
| ![](assets/screenshots/en/liquid-ears.png) | ![](assets/screenshots/en/liquid-pill.png) |

**Pill style** (Settings, Look, Notch style): floats below the top edge of the screen with all four corners round. The ears remain the default.

| Resting | Playing music | Open page |
|---|---|---|
| ![](assets/screenshots/style-pill-idle.png) | ![](assets/screenshots/style-pill-music.png) | ![](assets/screenshots/en/style-pill-page.png) |

The collapsed pill:

| Music playing | Normal | Idle robot | Happy robot |
|---|---|---|---|
| ![](assets/screenshots/pill-music.png) | ![](assets/screenshots/pill-idle.png) | ![](assets/screenshots/robot.png) | ![](assets/screenshots/robot-happy.png) |

With the weather on:

| Normal | Music playing |
|---|---|
| ![](assets/screenshots/weather-pill.png) | ![](assets/screenshots/weather-pill-music.png) |

## Light and the tray menu

Task Manager in three states (measured on one PC, the figures vary by PC):

| The notch at rest | Music playing, as the pill | The Music page open, with the aurora |
|---|---|---|
| ![](assets/screenshots/task-manager.png)<br>0 % CPU, 7.3 MB of RAM | ![](assets/screenshots/task-manager-music-pill.png)<br>0.4 % CPU, 14.5 MB of RAM | ![](assets/screenshots/task-manager-music-page.png)<br>0.5 % CPU, 21.6 MB of RAM |

Right-click the tray icon for three items: **Settings…**, **About** and **Quit**. Every option lives in the settings window, split into six sections: Overview (summary cards and three quick switches), Look, Pages, Features, System and About. Changes apply right away and are saved. The About section sums up the features and has a PayPal donate button.

![](assets/screenshots/tray-en.png)

![](assets/screenshots/en/settings.png)

## Download and run

Get the installer `puw-notch-setup-*-x64.exe` (~1081 KB, with folder picker, Windows startup task and Settings → Apps uninstall) from [Latest Release](https://github.com/erikpuw/puw_notch/releases/latest) and run it to install (download only from here, see the note at the top). If PUW Notch is already running, close it before installing or updating (right-click the tray icon → **Quit**).

The app is not code-signed, so nothing but this source confirms a file is the author's, and Windows may block it:

The exe already contains the Visual C++ C runtime (statically linked), so a fresh Windows install runs it as is, with no vcredist to install.

- **SmartScreen** ("Windows protected your PC"): click **More info** → **Run anyway**.
- **File marked as downloaded**: right-click the file → **Properties** → tick **Unblock** → OK.
- **Smart App Control** (Windows 11, shows "App blocked" with no way to continue): turn it off in Settings → Privacy & security → Windows Security → App & browser control → Smart App Control settings → **Off**. Once off it cannot be turned back on without reinstalling Windows. The alternative is to build from source.

## Build

```bash
cargo build --release
target/release/puw_notch.exe

# Build the installer into dist/
powershell -ExecutionPolicy Bypass -File tools/build-dist.ps1
# -> dist/puw-notch-setup-v<ver>-x64.exe
```

Tests: `cargo test`. Settings live in `%APPDATA%\PuwNotch\`, with a log in `notch.log` beside them.

Notifications are read from the Windows notification centre, so Windows notifications must be on. To hide the banner in the screen corner, turn on **Do not disturb** (Settings → System → Notifications): the notch still shows them.

## Setting up Claude Code (optional)

**The quick way:** open **Settings → Features → Connect AI apps** and turn on the approvals switch for Claude Code, Codex or Antigravity. The notch reads the limits on its own from the Claude app, Codex and Antigravity, so no switch is needed (only Claude Code in a terminal needs the `statusLine`, set up by hand below). PUW Notch copies the scripts and adds the hook to that app's config file, backs the old file up as `.puw-notch.bak` and leaves your other hooks alone. Turning a switch off removes only the notch's part. If it can't (the app isn't installed, the file isn't plain JSON, a different `statusLine` is already there) the error shows right under the group. Claude Code and Antigravity pick the hook up in a new session; Codex still needs `/hooks` to trust it. The manual steps below still work.

Approving on the notch and the limits of Claude Code in a terminal need two small scripts from `tools/`. Copy them to `~/.claude/` and add this to `~/.claude/settings.json` (replace `<name>` with your Windows user name):

```json
"statusLine": { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-statusline.ps1" },
"hooks": {
  "PermissionRequest": [
    { "matcher": "*", "hooks": [ { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-approve.ps1", "timeout": 60 } ] }
  ]
}
```

- `puw-notch-approve.ps1` (hook): sends the permission request to the notch. If the notch is not running, nobody clicks within 50 seconds, or you press **In the app**, Claude asks as usual.
- `puw-notch-statusline.ps1` (statusLine): only needed for Claude Code in a terminal.
- Antigravity and Codex's limits need no setup. Approving Codex commands is in the next section.

## Setting up Codex (optional)

The notch reads Codex's limits straight from `~/.codex`, no setup. To **approve Codex's commands on the notch**, share the `puw-notch-approve.ps1` script with Claude Code: copy it to `~/.claude/` (or wherever you like) and add a `PermissionRequest` entry to `~/.codex/hooks.json` (replace `<name>` with your Windows user name):

```json
{
  "hooks": {
    "PermissionRequest": [
      { "hooks": [ { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-approve.ps1 -App Codex" } ] }
    ]
  }
}
```

- If `hooks.json` already has a `PermissionRequest` entry, add the group above at the **end** of its array so the older hooks keep their positions.
- Codex only runs hooks it trusts: open Codex, type `/hooks` and trust the new hook.
- From then on, when Codex asks for permission, a **Codex** banner shows on the notch; click **Allow** or **Deny**. If the notch is not running, or nobody clicks within 50 seconds, Codex asks as usual.
- `-App` is the name on the banner. `-Log` writes what the hook receives to `%TEMP%\puw-notch-hook.log` to see what an app sends; do not leave it on, as it stores the commands too.

## Setting up Antigravity (optional)

To **approve Antigravity commands on the notch** using its official Hooks system, share the same `puw-notch-approve.ps1` script and add this entry to `~/.gemini/config/hooks.json` (replace `<name>` with your Windows user name):

```json
{
  "puw-notch-approve": {
    "PreToolUse": [
      {
        "matcher": "run_command",
        "hooks": [
          {
            "type": "command",
            "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-approve.ps1 -App Antigravity",
            "timeout": 60
          }
        ]
      }
    ]
  }
}
```

- Sandboxed commands are allowed straight away; only commands requesting `BypassSandbox: true` show the **Antigravity** banner on the notch.
- If the notch is closed, expanded, or nobody clicks in time, the hook returns `{"decision":"ask"}` so Antigravity prompts in its own window as usual.

## Support

If PUW Notch helps you, buy me a coffee ☕ [paypal.me/erikpuw](https://paypal.me/erikpuw)
