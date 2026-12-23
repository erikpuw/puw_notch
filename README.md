<p align="center">
  <img src="assets/puw_1024.png" width="112" alt="PUW Notch icon">
</p>

<h1 align="center">PUW Notch</h1>

<p align="center"><b>A notch that lives on your Windows.</b></p>

<p align="center">
  Music, tasks, notifications, weather, a calendar and a tiny robot, tucked into the top edge of your screen, Dynamic Island style.<br>
  Written in Rust, lightweight (~1.4 MB), ready to run out of the box.
</p>

<p align="center"><a href="README.vi.md">Tiếng Việt</a> · <b>English</b> · <a href="https://github.com/erikpuw/puw_notch/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puw_notch?label=Latest" alt="Latest release" valign="middle"></a></p>

> **Download only from the author's source.** PUW Notch is published exclusively at [github.com/erikpuw/puw_notch](https://github.com/erikpuw/puw_notch). Copies from anywhere else may have been modified; use only the files in [Releases](https://github.com/erikpuw/puw_notch/releases).

## Features

| Feature | What it does |
|---|---|
| **Notch** | Clock, battery ring and music waves. Hover to open the panel. Two looks: ears or a floating pill. |
| **Bubble** | While Focus runs, a live task is active or a reminder is due, a round bubble splits off to the right for quick access. |
| **Stays clear** | Shrinks when covering text underneath and hides during fullscreen games and videos. |
| **Banners** | Windows notifications, volume, brightness, mic, Caps/Num Lock, battery, USB, Wi-Fi, Bluetooth, airplane mode. Queued notifications show one by one. |
| **Network banners** | Lists each step when Wi-Fi turns on or airplane mode turns off (network, VPN, Bluetooth) with a green tick when done. |
| **Live tasks** | Shows file copy, download and build progress in the bubble and reports the result. Off by default, [details](#live-tasks). |
| **Approve on the notch** | Prompts from Claude, Codex and Antigravity appear as clear banners, click **Allow** / **Deny**. [Setup](#connect-ai-apps-optional). |
| **Robot** | After 30 s idle, a robot face replaces the clock: happy when full, sad when low. Toggle in Settings. |
| **Light** | Uses around 7 MB of RAM and 0 % CPU at rest ([Task Manager pictures](#light-and-the-tray-menu)). |
| **Tray** | Right-click the tray icon for **Settings…**, **About** and **Quit**. |

A page hidden in Settings stops completely.

**Start with Windows** asks for administrator permission once when turned on; untick to disable.

**10 pages**, switched with ‹ › or by hovering over the page dots to pick one directly.

| Page | What it does |
|---|---|
| **Music** | Cover, synced lyrics, playback controls and seek bar (Windows, iTunes, foobar2000). Background follows the cover. |
| **Notes** | Notes and appointments in one list (e.g. "Call 20:00", "Dentist 28/10 14:30"). Overdue shows red; ⚙ picks a reminder. |
| **Task** | Weekly, monthly or quarterly chores with a week strip. Shows a centred reminder card when due to mark **Done** or **Remind me later**. |
| **Focus** | Pomodoro cycle (4 rounds of 25 min plus breaks) on one strip. The bubble shows minutes left while counting. |
| **Notifications** | The ~30 latest Windows notifications, click to open the app. "Clear all" only hides them in the notch. |
| **Health** | Water and stand-up reminders as a bubble, round button to log, settings under ⚙. |
| **Weather** | Enter a city once for temperature, 5-hour forecast curve, humidity, wind (°C \| °F) and sun/moon path. |
| **Calendar** | Monthly grid (weeks from Monday) with a **Solar \| Lunar** toggle in regions that use a lunar calendar. |
| **Limits** | 5-hour and weekly limits for Claude, Codex and Antigravity (only shows installed apps). Warns at 80 % and 95 %. |
| **LocalSend** | Send and receive photos, files or text with nearby devices on the same Wi-Fi via [LocalSend](https://localsend.org). Receiving stays off until you open this page. |

The Limits page reads data locally on this PC only and sends nothing.

Credits: weather data [Open-Meteo](https://open-meteo.com) (CC BY 4.0) and [wttr.in](https://wttr.in), weather and battery icons [Lucide](https://lucide.dev) (ISC), banner icons [Tabler Icons](https://tabler.io/icons) (MIT).

## Live tasks

Turn on in **Settings → Features → Live activities** (off by default). While a job runs, the bubble shows a progress ring and reports when finished:

- **Explorer:** copying, moving, deleting and extracting with percentage.
- **Downloads:** watches Windows Downloads and Edge, Chrome, Brave; click the finished banner to open the folder.
- **Builds:** tracks terminal builds and shows success or failure when done.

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

**Frosted glass pages** (Settings → Look): choose between **Raised** (with a light rim), **Flat** (blurred backdrop only) and **Liquid Glass**, plus three tones (**Windows**, **Light** or **Dark**).

| Ears | Pill |
|---|---|
| ![](assets/screenshots/glass-ears.png) | ![](assets/screenshots/glass-pill.png) |

**Liquid Glass**: the edge bends whatever sits behind it like real glass, and text and icons adapt to light or dark backgrounds so everything stays readable (some screen recorders may not capture this glass effect).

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

Get the installer `puw-notch-setup-*-x64.exe` (~1.2 MB) from [Latest Release](https://github.com/erikpuw/puw_notch/releases/latest) and run it to install. If PUW Notch is already running, close it first (right-click the tray icon → **Quit**).

Because the app is not code-signed, Windows may ask for confirmation on first run:

- **SmartScreen** ("Windows protected your PC"): click **More info** → **Run anyway**.
- **File marked as downloaded**: right-click the file → **Properties** → tick **Unblock** → OK.
- **Smart App Control** (Windows 11 shows "App blocked"): turn it off in Settings → Privacy & security → Windows Security → App & browser control → Smart App Control settings → **Off** (or build from source).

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

## Connect AI apps (optional)

Open **Settings → Features → Connect AI apps** and turn on the switch for **Claude Code / Desktop**, **Codex** or **Antigravity**.

- The notch backs up your existing config and adds the connection cleanly; turning the switch off removes only what it added.
- For **Codex**, open Codex after turning the switch on and type `/hooks` once to trust it.
- Usage limits for all three apps are read automatically, with no extra setup.
- Approval banners show a plain summary of what the app wants to do (run a command, edit or read files, open the web, or call a tool). If you do not click in time or the notch is closed, the app asks in its own window as usual.

<details>
<summary>Manual setup (advanced)</summary>

Copy `puw-notch-approve.ps1` (and `puw-notch-statusline.ps1` for Claude Code in a terminal) from `tools/` into `~/.claude/`, then add to the matching config file (replace `<name>` with your Windows user name):

- **Claude (`~/.claude/settings.json`):**
```json
"statusLine": { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-statusline.ps1" },
"hooks": {
  "PermissionRequest": [
    { "matcher": "*", "hooks": [ { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-approve.ps1", "timeout": 60 } ] }
  ]
}
```
- **Codex (`~/.codex/hooks.json`):** pass `-App Codex`.
- **Antigravity (`~/.gemini/config/hooks.json`):** add `PreToolUse` with `matcher: "run_command"` and `-App Antigravity`.

</details>

## Support

If PUW Notch helps you, buy me a coffee ☕ [paypal.me/erikpuw](https://paypal.me/erikpuw)
