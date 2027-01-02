<p align="center">
  <img src="assets/puw_1024.png" width="96" alt="PUW Notch icon">
</p>

<h1 align="center">PUW Notch</h1>

<p align="center"><b>A Dynamic Island-style notch for Windows.</b></p>

<p align="center">
  Music, tasks, notifications, weather, a calendar, and a small robot tucked into the top edge of your screen.<br>
  Free, open source, written in Rust.
</p>

<p align="center"><b>English</b> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.ru.md">Русский</a> · <a href="README.fr.md">Français</a> · <a href="https://github.com/erikpuw/puw_notch/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puw_notch?label=Latest" alt="Latest release" valign="middle"></a></p>

<p align="center"><img src="assets/readme/tour.gif" width="100%" alt="Two desktops side by side, frosted glass on at the left and off at the right: the notch opens on hover and goes through its ten pages"></p>

<p align="center"><sub>Same notch, two looks: frosted glass (default) on the left and solid black on the right. Switch in Settings > Look.</sub></p>

> Download PUW Notch only from this repository ([github.com/erikpuw/puw_notch](https://github.com/erikpuw/puw_notch)) under [Releases](https://github.com/erikpuw/puw_notch/releases). Copies from other sites may have been modified.

[Install](#install) · [Glass](#glass) · [What it does](#what-it-does) · [Ten pages](#ten-pages) · [Memory and CPU](#memory-and-cpu) · [Connect AI apps](#connect-ai-apps-optional) · [Build](#build)

## Install

Download `puw-notch-setup-*-x64.exe` (~1.2 MB) from [Latest Release](https://github.com/erikpuw/puw_notch/releases/latest) and run it. If PUW Notch is already running, close it first by right-clicking the tray icon and choosing Quit.

<details>
<summary>Windows shows a warning on first run?</summary>

The app is not code-signed yet, so Windows may ask for confirmation before running it:

- SmartScreen ("Windows protected your PC"): click More info, then Run anyway.
- File marked as downloaded: right-click the file, open Properties, tick Unblock, and click OK.
- Smart App Control (Windows 11 shows "App blocked"): Windows does not allow per-app exceptions here, so PUW Notch only runs while Smart App Control is off (Settings > Privacy & security > Windows Security > App & browser control > Smart App Control settings). Turning it off reduces protection for the whole PC, so weigh that before changing it. A build you compile yourself is also unsigned and can hit the same block.

</details>

## Glass

The notch lets your desktop show through. Frosted glass blurs what is behind it, while Liquid Glass also refracts the background along the edge like a lens.

<p align="center"><img src="assets/readme/glass.gif" width="100%" alt="Close-up of the notch corner: shapes passing behind it turn soft under frosted glass on the left and bend at the edge of Liquid Glass on the right"></p>

Pick a style in Settings > Look. Frosted glass is on by default in three tones (Windows, Light, or Dark). There is also a Flat option that keeps the blur without the rim.

<table>
<tr>
<td width="50%" valign="top"><img src="assets/readme/look-raised.png" alt="Corner of the Raised glass with a thin light rim"><br><b>Raised (default)</b><br>Frosted glass with a thin light rim around the edge.</td>
<td width="50%" valign="top"><img src="assets/readme/look-black.png" alt="Corner of the solid black notch, glass off"><br><b>Solid black</b><br>Glass turned off. The panel stays black over any wallpaper.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/look-liquid-glass.png" alt="Corner of Liquid Glass, bending what is behind the edge"><br><b>Liquid Glass</b><br>The edge bends whatever sits behind it. Some screen recorders cannot capture this effect.</td>
<td width="50%" valign="top"><img src="assets/readme/look-pill.png" alt="Corner of the pill, floating below the top edge"><br><b>Pill style</b><br>Floats below the top edge with four rounded corners, with or without glass. Ears remain the default.</td>
</tr>
</table>

## What it does

The left column shows glass on and the right shows glass off. Everything works the same in both.

<table>
<tr><th>Glass on (default)</th><th>Glass off</th></tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/banners.gif" alt="Banners for a message, Bluetooth devices and Wi-Fi"><br><b>Banners</b><br>Shows Windows notifications, volume, brightness, mic, Caps/Num Lock, battery, USB, Wi-Fi, Bluetooth, and airplane mode. Multiple alerts queue up and appear one by one.</td>
<td width="50%" valign="top"><img src="assets/readme/approve.gif" alt="An approval request answered with a click on Allow"><br><b>Approve on the notch</b><br>Answer permission prompts from Claude, Codex, and Antigravity directly with Allow or Deny. Requires a <a href="#connect-ai-apps-optional">one-time setup</a>.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/bubble.gif" alt="A bubble with focus minutes, then a water drop, then a walking figure"><br><b>Bubble</b><br>Splits off beside the notch to show Focus minutes left, a water reminder, or a stand-up prompt. Click it to jump straight to that page.</td>
<td width="50%" valign="top"><img src="assets/readme/live-tasks.gif" alt="A download fills a ring in the bubble, then a banner says it is complete"><br><b>Live tasks</b><br>Tracks file copies, downloads, and builds. Off by default; see <a href="#live-tasks">how to turn it on</a>.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/localsend.gif" alt="A picture is dropped on the notch and sent to a phone"><br><b>LocalSend</b><br>Drop a file onto the notch and pick a phone or computer on the same Wi-Fi to send it. Works with <a href="https://localsend.org">LocalSend</a>.</td>
<td width="50%" valign="top"><img src="assets/readme/robot.gif" alt="The robot looks around, tilts its head, then turns happy"><br><b>Robot</b><br>After 30 seconds idle with no music playing, a robot face replaces the clock. It looks happy on a full battery and sad when battery is low.</td>
</tr>
</table>

A few other details:

- The notch shrinks when it covers text underneath and hides automatically during fullscreen games and videos.
- Click the tray icon to open Settings, or right-click it for Settings, About, and Quit. Changes in Settings apply right away and save automatically.
- The interface comes in Vietnamese, English, Simplified Chinese, Japanese, Korean, Thai, Spanish, Portuguese, German, Russian, and French. Pick one in Settings > System > Language. The installer has the same eleven, in the menu at its top right.
- Turning on Start with Windows asks for administrator permission once.

## Ten pages

Switch pages with ‹ ›, or hover over the page dots and pick an icon. Any page you hide in Settings stops running completely.

<p align="center"><img src="assets/readme/pages.png" width="100%" alt="The ten pages, five with glass on and five with glass off: Music, Notes, Task, Focus, Notifications, Health, Weather, Calendar, Limits, LocalSend"></p>

| Page | What it does |
|---|---|
| Music | Cover art, synced lyrics, playback controls, and a seek bar for Windows media, iTunes, and foobar2000. The background adapts to the cover colors. |
| Notes | Notes and appointments in one list (for example, "Call 20:00" or "Dentist 28/10 14:30"). Overdue items turn red; click ⚙ to set a reminder. |
| Task | Weekly, monthly, or quarterly chores with a week strip. When one is due, a centered card pops up so you can mark it Done or Remind me later. |
| Focus | A Pomodoro cycle (4 rounds of 25 minutes plus breaks) on one strip. While the timer runs, the bubble shows minutes left. |
| Notifications | Lists about 30 recent Windows notifications; click one to open its app. "Clear all" only hides them inside the notch. |
| Health | Water and stand-up reminders appear in the bubble. Click the round button to log them, or open ⚙ to change intervals. |
| Weather | Enter a city once to see temperature, a 5-slot forecast curve, humidity, wind (°C \| °F), and the sun or moon path. |
| Calendar | Monthly grid starting on Monday, with a Solar \| Lunar toggle in regions that use a lunar calendar. |
| Limits | Shows 5-hour and weekly usage limits for Claude, Codex, and Antigravity (only installed apps appear) and warns at 80% and 95%. |
| LocalSend | Send and receive photos, files, or text with nearby devices on the same Wi-Fi via [LocalSend](https://localsend.org). Receiving stays off until you open this page. |

The Limits page only reads local data on your PC and sends nothing over the network.

## Memory and CPU

| State | RAM | CPU |
|---|---|---|
| Notch at rest | 7.3 MB | 0% |
| Music playing, pill closed | 14.5 MB | 0.4% |
| Music page open, with the aurora | 21.6 MB | 0.5% |

Measured in Task Manager on one machine; actual figures vary by PC.

<details>
<summary>Task Manager screenshots</summary>

![At rest](assets/screenshots/task-manager.png)<br>
![Music playing](assets/screenshots/task-manager-music-pill.png)<br>
![Music page open](assets/screenshots/task-manager-music-page.png)

</details>

## Live tasks

Enable this in Settings > Features > Live activities (off by default). While a job runs, the bubble shows a progress ring and reports when it finishes:

- Explorer: tracks copying, moving, deleting, and extracting with a percentage.
- Downloads: watches Windows Downloads along with Edge, Chrome, and Brave. Click the finished banner to open the folder.
- Builds: tracks terminal builds and reports success or failure when they finish.

## Connect AI apps (optional)

Open Settings > Features > Connect AI apps and toggle the switch for Claude Code / Desktop, Codex, or Antigravity.

- The notch backs up your existing config before adding the hook, and turning the switch off removes only what it added.
- For Codex, open Codex after enabling the switch and run `/hooks` once to trust it.
- Usage limits for all three apps are read automatically with no extra setup.
- Approval banners show a plain summary of what the app wants to do (run a command, edit or read files, open the web, or call a tool). If you do not respond in time or the notch is closed, the app falls back to asking in its own window.

<details>
<summary>Manual setup (advanced)</summary>

Copy `puw-notch-approve.ps1` (and `puw-notch-statusline.ps1` for Claude Code in a terminal) from `tools/` into `~/.claude/`, then update the matching config file (replace `<name>` with your Windows username):

- Claude (`~/.claude/settings.json`):
```json
"statusLine": { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-statusline.ps1" },
"hooks": {
  "PermissionRequest": [
    { "matcher": "*", "hooks": [ { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-approve.ps1", "timeout": 60 } ] }
  ]
}
```
- Codex (`~/.codex/hooks.json`): pass `-App Codex`.
- Antigravity (`~/.gemini/config/hooks.json`): add `PreToolUse` with `matcher: "run_command"` and `-App Antigravity`.

</details>

## Build

```bash
cargo build --release
target/release/puw_notch.exe

# Build the installer into dist/
powershell -ExecutionPolicy Bypass -File tools/build-dist.ps1
# -> dist/puw-notch-setup-v<ver>-x64.exe
```

Run tests with `cargo test`. Settings are stored in `%APPDATA%\PuwNotch\`, alongside `notch.log`.

Notifications come from the Windows notification center, so Windows notifications need to stay on. If you want to hide the corner popups, turn on Do not disturb in Settings > System > Notifications; the notch will still display them.

## Credits

Weather data comes from [Open-Meteo](https://open-meteo.com) (CC BY 4.0) and [wttr.in](https://wttr.in). Weather and battery icons are from [Lucide](https://lucide.dev) (ISC), and banner icons are from [Tabler Icons](https://tabler.io/icons) (MIT). PUW Notch is released under the [MIT License](LICENSE).

The images on this page are rendered from the app's actual layout using sample data.

## Contributors

Thanks to everyone who has helped improve PUW Notch.

<a href="https://github.com/erikpuw/puw_notch/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=erikpuw/puw_notch" alt="Contributors" />
</a>

## Support

If PUW Notch is useful to you, you can buy me a coffee at [paypal.me/erikpuw](https://paypal.me/erikpuw).
