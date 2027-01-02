<p align="center">
  <img src="assets/puw_1024.png" width="96" alt="Icône PUW Notch">
</p>

<h1 align="center">PUW Notch</h1>

<p align="center"><b>Un notch façon Dynamic Island pour Windows.</b></p>

<p align="center">
  Musique, tâches, notifications, météo, calendrier et un petit robot glissés en haut de votre écran.<br>
  Gratuit, open source et écrit en Rust.
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.ru.md">Русский</a> · <b>Français</b> · <a href="https://github.com/erikpuw/puw_notch/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puw_notch?label=Derni%C3%A8re" alt="Dernière version" valign="middle"></a></p>

<p align="center"><img src="assets/readme/tour.gif" width="100%" alt="Deux bureaux côte à côte, verre dépoli à gauche et désactivé à droite : le notch s'ouvre au survol et parcourt ses dix pages"></p>

<p align="center"><sub>Le même notch, deux styles : verre dépoli (par défaut) à gauche et noir uni à droite. Changez dans Réglages > Apparence.</sub></p>

> Téléchargez PUW Notch uniquement depuis ce dépôt ([github.com/erikpuw/puw_notch](https://github.com/erikpuw/puw_notch)) dans [Releases](https://github.com/erikpuw/puw_notch/releases). Les copies venant d'ailleurs peuvent être modifiées.

[Installer](#installer) · [Verre](#verre) · [Fonctions](#fonctions) · [Dix pages](#dix-pages) · [Mémoire et CPU](#mémoire-et-cpu) · [Connecter des apps IA](#connecter-des-apps-ia-optionnel) · [Compiler](#compiler)

## Installer

Téléchargez `puw-notch-setup-*-x64.exe` (~1,2 Mo) depuis la [dernière version](https://github.com/erikpuw/puw_notch/releases/latest) et lancez-le. Si PUW Notch tourne déjà, fermez-le d'abord par clic droit sur l'icône de la barre des tâches puis Quitter.

<details>
<summary>Windows affiche un avertissement au premier lancement ?</summary>

L'application n'est pas encore signée numériquement, Windows peut donc demander confirmation :

- SmartScreen (« Windows a protégé votre ordinateur ») : cliquez sur Informations complémentaires puis Exécuter quand même.
- Fichier marqué comme téléchargé : clic droit, Propriétés, cochez Débloquer puis OK.
- Contrôle intelligent des applications (Windows 11 affiche « Application bloquée ») : Windows ne permet pas d'exception par app ici. PUW Notch fonctionne seulement si cette option est coupée (Paramètres > Confidentialité et sécurité > Sécurité Windows > Contrôle des applications et du navigateur > Paramètres du Contrôle intelligent des applications). La couper réduit la protection globale du PC, réfléchissez avant de changer. Une version compilée par vos soins n'est pas signée non plus.

</details>

## Verre

Le notch laisse deviner le bureau derrière lui. Le verre dépoli floute l'arrière-plan, tandis que Liquid Glass courbe aussi l'image sur le bord comme une lentille.

<p align="center"><img src="assets/readme/glass.gif" width="100%" alt="Gros plan du coin du notch : les formes derrière s'adoucissent sous le verre dépoli à gauche et se courbent au bord de Liquid Glass à droite"></p>

Choisissez un style dans Réglages > Apparence. Le verre dépoli est actif par défaut en trois teintes (Windows, Clair ou Sombre). L'option Plat garde le flou sans bordure.

<table>
<tr>
<td width="50%" valign="top"><img src="assets/readme/look-raised.png" alt="Coin du verre relief avec une fine bordure lumineuse"><br><b>Relief (par défaut)</b><br>Verre dépoli avec une fine bordure lumineuse autour.</td>
<td width="50%" valign="top"><img src="assets/readme/look-black.png" alt="Coin du notch noir uni sans verre"><br><b>Noir uni</b><br>Verre désactivé. Le panneau reste noir sur tout fond d'écran.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/look-liquid-glass.png" alt="Coin de Liquid Glass courbant ce qui passe derrière"><br><b>Liquid Glass</b><br>Le bord courbe ce qui se trouve derrière. Certains enregistreurs d'écran ne capturent pas cet effet.</td>
<td width="50%" valign="top"><img src="assets/readme/look-pill.png" alt="Coin de la pilule flottant sous le bord supérieur"><br><b>Style pilule</b><br>Flotte sous le bord haut avec quatre coins arrondis, avec ou sans verre. Encoche reste le défaut.</td>
</tr>
</table>

## Fonctions

À gauche le verre est activé, à droite il est désactivé. Tout fonctionne de la même façon des deux côtés.

<table>
<tr><th>Avec verre (par défaut)</th><th>Sans verre</th></tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/banners.gif" alt="Bannières de message, appareils Bluetooth et Wi-Fi"><br><b>Bannières</b><br>Affiche notifications Windows, volume, luminosité, micro, Verr Maj/Num, batterie, USB, Wi-Fi, Bluetooth et mode avion. Les alertes se suivent en file d'attente.</td>
<td width="50%" valign="top"><img src="assets/readme/approve.gif" alt="Une demande de permission validée d'un clic sur Autoriser"><br><b>Approuver sur le notch</b><br>Répondez aux demandes de Claude, Codex et Antigravity par Autoriser ou Refuser. Demande une <a href="#connecter-des-apps-ia-optionnel">configuration unique</a>.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/bubble.gif" alt="Une bulle montre les minutes de focus, une goutte d'eau et une silhouette qui marche"><br><b>Bulle</b><br>Se détache près du notch pour afficher les minutes de Focus, l'eau ou la pause debout. Cliquez pour ouvrir la page.</td>
<td width="50%" valign="top"><img src="assets/readme/live-tasks.gif" alt="Un téléchargement remplit un anneau dans la bulle puis une bannière annonce la fin"><br><b>Activités en direct</b><br>Suit copies de fichiers, téléchargements et builds. Désactivé par défaut ; voir <a href="#activités-en-direct">comment l'activer</a>.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/localsend.gif" alt="Une image est déposée sur le notch et envoyée vers un téléphone"><br><b>LocalSend</b><br>Déposez un fichier sur le notch et choisissez un appareil sur le même Wi-Fi. Fonctionne avec <a href="https://localsend.org">LocalSend</a>.</td>
<td width="50%" valign="top"><img src="assets/readme/robot.gif" alt="Le robot regarde autour, incline la tête puis sourit"><br><b>Robot</b><br>Après 30 secondes au repos sans musique, un robot remplace l'horloge. Il sourit batterie pleine et fait la moue batterie faible.</td>
</tr>
</table>

Autres détails :

- Le notch rétrécit s'il couvre du texte et se masque automatiquement dans les jeux et vidéos en plein écran.
- Un clic sur l'icône de la barre des tâches ouvre Réglages, clic droit affiche Réglages, À propos et Quitter. Tout s'applique et se sauvegarde aussitôt.
- L'interface existe en vietnamien, anglais, chinois simplifié, japonais, coréen, thaï, espagnol, portugais, allemand, russe et français. Choisissez dans Réglages > Système > Langue. L'installateur offre les mêmes onze langues en haut à droite. Les captures de cette page utilisent l'interface anglaise.
- Activer Lancer avec Windows demande une seule fois les droits administrateur.

## Dix pages

Changez de page avec ‹ ›, ou survolez les points pour choisir une icône. Les pages masquées dans Réglages s'arrêtent complètement.

<p align="center"><img src="assets/readme/pages.png" width="100%" alt="Les dix pages, cinq avec verre et cinq sans : Musique, Notes, Tâches, Focus, Notifications, Santé, Météo, Calendrier, Limites, LocalSend"></p>

| Page | Rôle |
|---|---|
| Musique | Pochette, paroles synchronisées, commandes et barre de temps pour médias Windows, iTunes et foobar2000. Le fond s'accorde à la pochette. |
| Notes | Notes et rendez-vous dans une liste (ex. « Appel 20:00 » ou « Dentiste 28/10 14:30 »). Les retards passent au rouge ; ⚙ règle les rappels. |
| Tâches | Tâches hebdomadaires, mensuelles ou trimestrielles avec barre de semaine. À l'heure dite, une carte propose Fait ou Plus tard. |
| Focus | Cycle Pomodoro (4 tours de 25 min avec pauses). Pendant le chrono, la bulle affiche les minutes restantes. |
| Notifications | Liste environ 30 notifications Windows récentes ; cliquez pour ouvrir l'app. « Tout effacer » les masque seulement dans le notch. |
| Santé | Rappels d'eau et de pause debout dans la bulle. Cliquez le bouton rond pour noter ou ⚙ pour changer l'intervalle. |
| Météo | Saisissez une ville une fois pour voir température, courbe sur 5 créneaux, humidité, vent (°C \| °F) et course du soleil ou de la lune. |
| Calendrier | Grille mensuelle dès le lundi, avec bascule Solaire \| Lunaire dans les régions concernées. |
| Limites | Affiche les limites 5 h et hebdomadaires de Claude, Codex et Antigravity (apps installées seulement) et avertit à 80% et 95%. |
| LocalSend | Envoyez et recevez photos, fichiers ou texte sur le même Wi-Fi via [LocalSend](https://localsend.org). La réception reste coupée tant que la page est fermée. |

La page Limites lit uniquement des données locales sur votre PC et n'envoie rien sur le réseau.

## Mémoire et CPU

| État | RAM | CPU |
|---|---|---|
| Notch au repos | 7,3 Mo | 0% |
| Musique en lecture, pilule fermée | 14,5 Mo | 0,4% |
| Page musique ouverte avec aurore | 21,6 Mo | 0,5% |

Mesuré dans le Gestionnaire des tâches sur une machine ; les chiffres varient selon le PC.

<details>
<summary>Captures du Gestionnaire des tâches</summary>

![Au repos](assets/screenshots/task-manager.png)<br>
![Musique en lecture](assets/screenshots/task-manager-music-pill.png)<br>
![Page musique ouverte](assets/screenshots/task-manager-music-page.png)

</details>

## Activités en direct

Activez dans Réglages > Fonctions > Activités en direct (désactivé par défaut). Pendant une tâche, la bulle affiche un anneau de progression puis prévient à la fin :

- Explorateur : suit copies, déplacements, suppressions et extractions en pourcentage.
- Téléchargements : surveille le dossier Téléchargements de Windows ainsi que Edge, Chrome et Brave. Cliquez la bannière pour ouvrir le dossier.
- Builds : suit les compilations dans le terminal et annonce succès ou échec.

## Connecter des apps IA (optionnel)

Ouvrez Réglages > Fonctions > Connecter des apps IA et activez Claude Code / Desktop, Codex ou Antigravity.

- Le notch sauvegarde votre configuration avant d'ajouter le hook, et ne retire que ce qu'il a ajouté si vous coupez l'option.
- Pour Codex, ouvrez Codex après activation et tapez `/hooks` une fois pour l'approuver.
- Les limites d'usage des trois apps sont lues automatiquement sans réglage.
- Les bannières résument simplement l'action demandée (commande, lecture/édition de fichier, accès web ou outil). Sans réponse à temps ou si le notch est fermé, l'app demande dans sa propre fenêtre.

<details>
<summary>Configuration manuelle (avancé)</summary>

Copiez `puw-notch-approve.ps1` (et `puw-notch-statusline.ps1` pour Claude Code en terminal) depuis `tools/` vers `~/.claude/`, puis mettez à jour le fichier adapté (remplacez `<name>` par votre nom d'utilisateur Windows) :

- Claude (`~/.claude/settings.json`) :
```json
"statusLine": { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-statusline.ps1" },
"hooks": {
  "PermissionRequest": [
    { "matcher": "*", "hooks": [ { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-approve.ps1", "timeout": 60 } ] }
  ]
}
```
- Codex (`~/.codex/hooks.json`) : ajoutez `-App Codex`.
- Antigravity (`~/.gemini/config/hooks.json`) : ajoutez `PreToolUse` avec `matcher: "run_command"` et `-App Antigravity`.

</details>

## Compiler

```bash
cargo build --release
target/release/puw_notch.exe

# Générer l'installateur dans dist/
powershell -ExecutionPolicy Bypass -File tools/build-dist.ps1
# -> dist/puw-notch-setup-v<ver>-x64.exe
```

Lancez les tests avec `cargo test`. Les réglages sont stockés dans `%APPDATA%\PuwNotch\` avec `notch.log`.

Les notifications viennent du centre de notifications Windows, gardez-les donc activées. Pour masquer les popups en coin, activez Ne pas déranger dans Paramètres > Système > Notifications ; le notch les affichera toujours.

## Crédits

Les données météo viennent de [Open-Meteo](https://open-meteo.com) (CC BY 4.0) et [wttr.in](https://wttr.in). Les icônes météo et batterie viennent de [Lucide](https://lucide.dev) (ISC), celles des bannières de [Tabler Icons](https://tabler.io/icons) (MIT). PUW Notch est publié sous [licence MIT](LICENSE).

Les images de cette page sont rendues depuis la vraie interface avec des données d'exemple.

## Contributeurs

Merci à toutes celles et ceux qui aident à améliorer PUW Notch.

<a href="https://github.com/erikpuw/puw_notch/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=erikpuw/puw_notch" alt="Contributeurs" />
</a>

## Soutien

Si PUW Notch vous est utile, vous pouvez m'offrir un café sur [paypal.me/erikpuw](https://paypal.me/erikpuw).
