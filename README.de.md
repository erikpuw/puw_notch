<p align="center">
  <img src="assets/puw_1024.png" width="96" alt="PUW Notch-Symbol">
</p>

<h1 align="center">PUW Notch</h1>

<p align="center"><b>Eine Notch im Dynamic-Island-Stil für Windows.</b></p>

<p align="center">
  Musik, Aufgaben, Benachrichtigungen, Wetter, Kalender und ein kleiner Roboter am oberen Bildschirmrand.<br>
  Kostenlos, Open Source, geschrieben in Rust.
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <b>Deutsch</b> · <a href="README.ru.md">Русский</a> · <a href="README.fr.md">Français</a> · <a href="https://github.com/erikpuw/puw_notch/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puw_notch?label=Neueste" alt="Neueste Version" valign="middle"></a></p>

<p align="center"><img src="assets/readme/tour.gif" width="100%" alt="Zwei Desktops nebeneinander, links mit Milchglas und rechts ohne: Die Notch öffnet sich beim Überfahren und zeigt ihre zehn Seiten"></p>

<p align="center"><sub>Dieselbe Notch, zwei Stile: Milchglas (Standard) links und tiefes Schwarz rechts. Umschalten unter Einstellungen > Aussehen.</sub></p>

> Lade PUW Notch nur aus diesem Repository ([github.com/erikpuw/puw_notch](https://github.com/erikpuw/puw_notch)) unter [Releases](https://github.com/erikpuw/puw_notch/releases) herunter. Kopien von anderen Seiten könnten verändert sein.

[Installieren](#installieren) · [Glas](#glas) · [Funktionen](#funktionen) · [Zehn Seiten](#zehn-seiten) · [Speicher und CPU](#speicher-und-cpu) · [KI-Apps verbinden](#ki-apps-verbinden-optional) · [Selbst bauen](#selbst-bauen)

## Installieren

Lade `puw-notch-setup-*-x64.exe` (~1,2 MB) aus der [neuesten Version](https://github.com/erikpuw/puw_notch/releases/latest) herunter und starte die Datei. Läuft PUW Notch bereits, beende es vorher per Rechtsklick auf das Tray-Symbol und Beenden.

<details>
<summary>Windows zeigt beim ersten Start eine Warnung?</summary>

Die App ist noch nicht digital signiert, daher fragt Windows beim ersten Start eventuell nach:

- SmartScreen („Der Computer wurde durch Windows geschützt“): Weitere Informationen und dann Trotzdem ausführen wählen.
- Als heruntergeladen markiert: Rechtsklick auf die Datei, Eigenschaften, Zulassen anhaken und OK klicken.
- Smart App Control (Windows 11 zeigt „App blockiert“): Windows erlaubt hier keine Ausnahmen pro App. PUW Notch läuft nur, wenn Smart App Control ausgeschaltet ist (Einstellungen > Datenschutz & Sicherheit > Windows-Sicherheit > App- & Browsersteuerung > Einstellungen für Smart App Control). Das senkt den Schutz des gesamten PCs, bitte vorher abwägen. Auch selbst gebaute Dateien sind unsigniert und können blockiert werden.

</details>

## Glas

Die Notch lässt den Desktop durchscheinen. Milchglas zeichnet den Hintergrund weich, Liquid Glass bricht ihn am Rand zusätzlich wie eine Linse.

<p align="center"><img src="assets/readme/glass.gif" width="100%" alt="Nahaufnahme der Notch-Ecke: Formen dahinter werden links durch Milchglas weich und rechts am Rand von Liquid Glass gebrochen"></p>

Wähle einen Stil unter Einstellungen > Aussehen. Milchglas ist standardmäßig aktiv in drei Tönen (Windows, Hell oder Dunkel). Die Option Flach behält die Unschärfe ohne Rand.

<table>
<tr>
<td width="50%" valign="top"><img src="assets/readme/look-raised.png" alt="Ecke des erhabenen Glases mit dünnem hellem Rand"><br><b>Erhaben (Standard)</b><br>Milchglas mit einem dünnen Lichtrand.</td>
<td width="50%" valign="top"><img src="assets/readme/look-black.png" alt="Ecke der schwarzen Notch ohne Glas"><br><b>Tiefes Schwarz</b><br>Glas ausgeschaltet. Die Fläche bleibt vor jedem Hintergrund schwarz.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/look-liquid-glass.png" alt="Ecke von Liquid Glass mit Lichtbrechung am Rand"><br><b>Liquid Glass</b><br>Der Rand bricht alles dahinter. Manche Bildschirmrekorder können diesen Effekt nicht aufnehmen.</td>
<td width="50%" valign="top"><img src="assets/readme/look-pill.png" alt="Ecke der Pille unterhalb des oberen Rands"><br><b>Pillen-Stil</b><br>Schwebt mit vier runden Ecken unter dem oberen Rand, mit oder ohne Glas. Notch bleibt der Standard.</td>
</tr>
</table>

## Funktionen

Links siehst du die Notch mit Glas, rechts ohne. Alle Funktionen sind gleich.

<table>
<tr><th>Mit Glas (Standard)</th><th>Ohne Glas</th></tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/banners.gif" alt="Banner für eine Nachricht, Bluetooth-Geräte und WLAN"><br><b>Banner</b><br>Zeigt Windows-Meldungen, Lautstärke, Helligkeit, Mikrofon, Feststelltaste/Num, Akku, USB, WLAN, Bluetooth und Flugmodus. Mehrere Meldungen erscheinen nacheinander.</td>
<td width="50%" valign="top"><img src="assets/readme/approve.gif" alt="Eine Freigabeanfrage wird mit Erlauben beantwortet"><br><b>In der Notch freigeben</b><br>Beantworte Anfragen von Claude, Codex und Antigravity direkt mit Erlauben oder Verweigern. Erfordert eine <a href="#ki-apps-verbinden-optional">einmalige Einrichtung</a>.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/bubble.gif" alt="Eine Blase zeigt Fokus-Minuten, dann einen Wassertropfen und eine gehende Figur"><br><b>Blase</b><br>Löst sich neben der Notch ab für Fokus-Minuten, Wasser-Erinnerungen oder Aufsteh-Hinweise. Ein Klick springt direkt zur Seite.</td>
<td width="50%" valign="top"><img src="assets/readme/live-tasks.gif" alt="Ein Download füllt einen Ring in der Blase, danach meldet ein Banner den Abschluss"><br><b>Live-Aktivitäten</b><br>Verfolgt Dateikopien, Downloads und Builds. Standardmäßig aus; siehe <a href="#live-aktivitäten">Aktivierung</a>.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/localsend.gif" alt="Ein Bild wird auf die Notch gezogen und an ein Handy gesendet"><br><b>LocalSend</b><br>Ziehe eine Datei auf die Notch und wähle ein Gerät im selben WLAN. Funktioniert mit <a href="https://localsend.org">LocalSend</a>.</td>
<td width="50%" valign="top"><img src="assets/readme/robot.gif" alt="Der Roboter schaut sich um, neigt den Kopf und freut sich"><br><b>Roboter</b><br>Nach 30 Sekunden Leerlauf ohne Musik ersetzt ein Roboter die Uhr. Bei vollem Akku schaut er froh, bei niedrigem traurig.</td>
</tr>
</table>

Weitere Details:

- Die Notch schrumpft, wenn sie Text verdeckt, und verschwindet in Vollbild-Spielen und -Videos.
- Linksklick aufs Tray-Symbol öffnet Einstellungen, Rechtsklick bietet Einstellungen, Über und Beenden. Änderungen gelten sofort und speichern automatisch.
- Die Oberfläche gibt es auf Vietnamesisch, Englisch, Vereinfachtem Chinesisch, Japanisch, Koreanisch, Thailändisch, Spanisch, Portugiesisch, Deutsch, Russisch und Französisch. Umschalten unter Einstellungen > System > Sprache. Der Installer bietet dieselben elf Sprachen oben rechts. Die Bilder auf dieser Seite zeigen die englische Oberfläche.
- „Mit Windows starten“ fragt einmalig nach Administratorrechten.

## Zehn Seiten

Wechsle Seiten mit ‹ › oder fahre über die Punkte und wähle ein Symbol. Ausgeblendete Seiten werden komplett angehalten.

<p align="center"><img src="assets/readme/pages.png" width="100%" alt="Die zehn Seiten, fünf mit Glas und fünf ohne: Musik, Notizen, Aufgaben, Fokus, Meldungen, Gesundheit, Wetter, Kalender, Limits, LocalSend"></p>

| Seite | Funktion |
|---|---|
| Musik | Cover, synchroner Songtext, Steuerung und Fortschrittsbalken für Windows-Medien, iTunes und foobar2000. Der Hintergrund passt sich dem Cover an. |
| Notizen | Notizen und Termine in einer Liste (z. B. „Anruf 20:00“ oder „Zahnarzt 28/10 14:30“). Überfällige Einträge werden rot; ⚙ öffnet die Erinnerungen. |
| Aufgaben | Wöchentliche, monatliche oder quartalsweise Aufgaben mit Wochenleiste. Bei Fälligkeit erscheint eine Karte für Fertig oder Später. |
| Fokus | Ein Pomodoro-Zyklus (4 Runden à 25 Minuten plus Pausen). Während der Timer läuft, zeigt die Blase die verbleibenden Minuten. |
| Meldungen | Zeigt rund 30 aktuelle Windows-Benachrichtigungen; ein Klick öffnet die App. „Alle löschen“ blendet sie nur in der Notch aus. |
| Gesundheit | Wasser- und Aufsteh-Hinweise erscheinen in der Blase. Klicke den runden Knopf zum Eintragen oder ⚙ für Intervalle. |
| Wetter | Gib einmal eine Stadt ein für Temperatur, 5-Stunden-Kurve, Luftfeuchte, Wind (°C \| °F) und Sonnen- oder Mondbahn. |
| Kalender | Monatsansicht ab Montag, mit Umschalter Solar \| Mond in Regionen mit Mondkalender. |
| Limits | Zeigt 5-Stunden- und Wochenlimits für Claude, Codex und Antigravity (nur installierte Apps) und warnt bei 80% und 95%. |
| LocalSend | Sende und empfange Fotos, Dateien oder Text im selben WLAN über [LocalSend](https://localsend.org). Empfang startet erst beim Öffnen dieser Seite. |

Die Limits-Seite liest nur lokale Daten auf deinem PC und sendet nichts ins Netz.

## Speicher und CPU

| Zustand | RAM | CPU |
|---|---|---|
| Notch im Leerlauf | 7,3 MB | 0% |
| Musik läuft, Pille geschlossen | 14,5 MB | 0,4% |
| Musikseite offen mit Aurora | 21,6 MB | 0,5% |

Gemessen im Task-Manager auf einem Gerät; echte Werte hängen vom PC ab.

<details>
<summary>Screenshots aus dem Task-Manager</summary>

![Im Leerlauf](assets/screenshots/task-manager.png)<br>
![Musik läuft](assets/screenshots/task-manager-music-pill.png)<br>
![Musikseite offen](assets/screenshots/task-manager-music-page.png)

</details>

## Live-Aktivitäten

Aktiviere dies unter Einstellungen > Funktionen > Live-Aktivitäten (standardmäßig aus). Während ein Vorgang läuft, zeigt die Blase einen Fortschrittsring:

- Explorer: verfolgt Kopieren, Verschieben, Löschen und Entpacken in Prozent.
- Downloads: beobachtet Windows-Downloads sowie Edge, Chrome und Brave. Ein Klick aufs Banner öffnet den Ordner.
- Builds: verfolgt Terminal-Builds und meldet Erfolg oder Fehler.

## KI-Apps verbinden (optional)

Öffne Einstellungen > Funktionen > KI-Apps verbinden und schalte Claude Code / Desktop, Codex oder Antigravity ein.

- Die Notch sichert deine bestehende Konfiguration vor dem Hinzufügen und entfernt beim Ausschalten nur ihre eigenen Einträge.
- Öffne Codex nach dem Einschalten und führe einmal `/hooks` aus, um dem Hook zu vertrauen.
- Nutzungslimits aller drei Apps werden automatisch ohne Einrichtung gelesen.
- Freigabebanner fassen kurz zusammen, was die App tun möchte (Befehl ausführen, Datei lesen/bearbeiten, Web öffnen oder Tool aufrufen). Ohne Antwort fragt die App normal in ihrem eigenen Fenster.

<details>
<summary>Manuelle Einrichtung (fortgeschritten)</summary>

Kopiere `puw-notch-approve.ps1` (und `puw-notch-statusline.ps1` für Claude Code im Terminal) aus `tools/` nach `~/.claude/` und ergänze die passende Datei (`<name>` durch deinen Windows-Benutzernamen ersetzen):

- Claude (`~/.claude/settings.json`):
```json
"statusLine": { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-statusline.ps1" },
"hooks": {
  "PermissionRequest": [
    { "matcher": "*", "hooks": [ { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-approve.ps1", "timeout": 60 } ] }
  ]
}
```
- Codex (`~/.codex/hooks.json`): `-App Codex` anhängen.
- Antigravity (`~/.gemini/config/hooks.json`): `PreToolUse` mit `matcher: "run_command"` und `-App Antigravity` hinzufügen.

</details>

## Selbst bauen

```bash
cargo build --release
target/release/puw_notch.exe

# Installer in dist/ erstellen
powershell -ExecutionPolicy Bypass -File tools/build-dist.ps1
# -> dist/puw-notch-setup-v<ver>-x64.exe
```

Tests laufen mit `cargo test`. Einstellungen liegen in `%APPDATA%\PuwNotch\` zusammen mit `notch.log`.

Benachrichtigungen stammen aus dem Windows-Benachrichtigungscenter, daher müssen Windows-Benachrichtigungen an bleiben. Für Ruhe in der Ecke aktiviere „Nicht stören“ unter Einstellungen > System > Benachrichtigungen; die Notch zeigt sie trotzdem.

## Danksagung

Wetterdaten stammen von [Open-Meteo](https://open-meteo.com) (CC BY 4.0) und [wttr.in](https://wttr.in). Wetter- und Akku-Symbole sind von [Lucide](https://lucide.dev) (ISC), Banner-Symbole von [Tabler Icons](https://tabler.io/icons) (MIT). PUW Notch steht unter der [MIT-Lizenz](LICENSE).

Die Bilder auf dieser Seite wurden mit dem echten App-Layout und Beispieldaten erstellt.

## Mitwirkende

Danke an alle, die PUW Notch verbessern.

<a href="https://github.com/erikpuw/puw_notch/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=erikpuw/puw_notch" alt="Mitwirkende" />
</a>

## Unterstützung

Wenn dir PUW Notch hilft, spendiere mir gerne einen Kaffee unter [paypal.me/erikpuw](https://paypal.me/erikpuw).
