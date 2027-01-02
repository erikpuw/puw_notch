<p align="center">
  <img src="assets/puw_1024.png" width="96" alt="PUW Notch のアイコン">
</p>

<h1 align="center">PUW Notch</h1>

<p align="center"><b>Windows で使える Dynamic Island 風ノッチ。</b></p>

<p align="center">
  音楽、タスク、通知、天気、カレンダー、そして小さなロボットが画面の上端に収まります。<br>
  無料のオープンソースで、Rust で書かれています。
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-CN.md">简体中文</a> · <b>日本語</b> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.ru.md">Русский</a> · <a href="README.fr.md">Français</a> · <a href="https://github.com/erikpuw/puw_notch/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puw_notch?label=%E6%9C%80%E6%96%B0%E7%89%88" alt="最新版" valign="middle"></a></p>

<p align="center"><img src="assets/readme/tour.gif" width="100%" alt="左右に並んだ2つのデスクトップ。左はすりガラスあり、右はなし。マウスを乗せるとノッチが開き、10ページを順に表示"></p>

<p align="center"><sub>同じノッチの2つの外観です。左はすりガラス（既定）、右は黒一色。設定 > 外観 で切り替えられます。</sub></p>

> PUW Notch は、このリポジトリ（[github.com/erikpuw/puw_notch](https://github.com/erikpuw/puw_notch)）の [Releases](https://github.com/erikpuw/puw_notch/releases) からのみダウンロードしてください。ほかのサイトのものは改変されている可能性があります。

[インストール](#インストール) · [ガラス効果](#ガラス効果) · [できること](#できること) · [10のページ](#10のページ) · [メモリと CPU](#メモリと-cpu) · [AIアプリとの接続（任意）](#aiアプリとの接続任意) · [ビルド](#ビルド)

## インストール

[最新版](https://github.com/erikpuw/puw_notch/releases/latest)から `puw-notch-setup-*-x64.exe`（約 1.2 MB）をダウンロードして実行します。PUW Notch が起動中の場合は、先にトレイアイコンを右クリックして「終了」を選んでください。

<details>
<summary>初回起動時に Windows の警告が出る場合</summary>

アプリにはまだコード署名がないため、実行前に Windows が確認を求めることがあります。

- SmartScreen（「Windows によって PC が保護されました」）：「詳細情報」をクリックし、「実行」を選びます。
- ダウンロードしたファイルとしてブロックされている場合：ファイルを右クリックして「プロパティ」を開き、「許可する」にチェックを入れて OK を押します。
- スマート アプリ コントロール（Windows 11 でアプリがブロックされたと表示される場合）：Windows はアプリごとの例外を認めていないため、PUW Notch はこの機能がオフのときだけ動作します（設定 > プライバシーとセキュリティ > Windows セキュリティ > アプリとブラウザーの制御 > スマート アプリ コントロールの設定）。オフにすると PC 全体の保護が弱くなるので、よく考えてから変更してください。自分でビルドしたものも署名がないため、同じようにブロックされることがあります。

</details>

## ガラス効果

ノッチ越しにデスクトップが透けて見えます。すりガラスは背後をぼかし、Liquid Glass はさらに縁の背景をレンズのように屈折させます。

<p align="center"><img src="assets/readme/glass.gif" width="100%" alt="ノッチの角の拡大。背後の図形は、左のすりガラスではやわらかくぼけ、右の Liquid Glass では縁で曲がる"></p>

設定 > 外観 でスタイルを選べます。すりガラスは既定でオンになっていて、色調は3種類（システム、ライト、ダーク）です。縁の光をなくしてぼかしだけ残す「フラット」もあります。

<table>
<tr>
<td width="50%" valign="top"><img src="assets/readme/look-raised.png" alt="細い光の縁がある立体ガラスの角"><br><b>立体（既定）</b><br>縁に細い光が入ったすりガラスです。</td>
<td width="50%" valign="top"><img src="assets/readme/look-black.png" alt="ガラスをオフにした黒一色のノッチの角"><br><b>黒一色</b><br>ガラス効果をオフにした状態です。どの壁紙でもパネルは黒のままです。</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/look-liquid-glass.png" alt="縁の背後を屈折させる Liquid Glass の角"><br><b>Liquid Glass</b><br>縁の背後にあるものが曲がって見えます。画面録画ソフトによっては、この効果を録画できません。</td>
<td width="50%" valign="top"><img src="assets/readme/look-pill.png" alt="上端から離れて浮くカプセルの角"><br><b>カプセル型</b><br>画面の上端から少し離れて浮き、四隅が丸い形です。ガラスの有無は選べます。既定は「ノッチ型」です。</td>
</tr>
</table>

## できること

左の列はガラスあり、右の列はガラスなしです。機能はどちらも同じです。

<table>
<tr><th>ガラスあり（既定）</th><th>ガラスなし</th></tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/banners.gif" alt="メッセージ、Bluetooth 機器、Wi-Fi のバナー"><br><b>バナー</b><br>Windows の通知、音量、明るさ、マイク、Caps/Num Lock、バッテリー、USB、Wi-Fi、Bluetooth、機内モードを表示します。重なったときは順番に1件ずつ出ます。</td>
<td width="50%" valign="top"><img src="assets/readme/approve.gif" alt="承認の確認に「許可」をクリックして答える様子"><br><b>ノッチ上で承認</b><br>Claude、Codex、Antigravity の許可の確認に、その場で「許可」か「拒否」で答えられます。最初に<a href="#aiアプリとの接続任意">一度だけ設定</a>が必要です。</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/bubble.gif" alt="集中の残り分数、水滴、歩く人の順に変わるバブル"><br><b>バブル</b><br>ノッチの横に分かれて、集中の残り時間、水分補給、立ち上がる時間を知らせます。クリックするとそのページが開きます。</td>
<td width="50%" valign="top"><img src="assets/readme/live-tasks.gif" alt="ダウンロードに合わせてバブルの円が埋まり、完了のバナーが出る様子"><br><b>ライブアクティビティ</b><br>ファイルのコピー、ダウンロード、ビルドの進み具合を表示します。既定はオフです。<a href="#ライブアクティビティ">オンにする方法</a></td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/localsend.gif" alt="画像をノッチにドロップしてスマホに送る様子"><br><b>LocalSend</b><br>ファイルをノッチにドロップし、同じ Wi-Fi のスマホや PC を選ぶと送れます。<a href="https://localsend.org">LocalSend</a> と一緒に使います。</td>
<td width="50%" valign="top"><img src="assets/readme/robot.gif" alt="ロボットが辺りを見回し、首をかしげて笑顔になる様子"><br><b>ロボット</b><br>音楽を再生せずに30秒たつと、時計の代わりにロボットの顔が出ます。満充電ではうれしそうに、残量が少ないと悲しそうになります。</td>
</tr>
</table>

そのほか：

- 下の文字に重なると小さくなり、全画面のゲームや動画の間は自動で隠れます。
- トレイアイコンをクリックすると設定が開き、右クリックでは設定、情報、終了のメニューが出ます。設定の変更はすぐに反映され、自動で保存されます。
- 表示言語はベトナム語、英語、簡体字中国語、日本語、韓国語、タイ語、スペイン語、ポルトガル語、ドイツ語、ロシア語、フランス語です。設定 > システム > 言語 で選べます。インストーラーも同じ11言語に対応し、右上のメニューで切り替えます。このページの画像は英語の画面です。
- 「Windowsと同時に起動」をオンにするときだけ、管理者の許可を一度求めます。

## 10のページ

‹ › でページを切り替えるか、点にマウスを乗せてアイコンを選びます。設定で非表示にしたページは完全に停止します。

<p align="center"><img src="assets/readme/pages.png" width="100%" alt="10のページ。5つはガラスあり、5つはなし：音楽、メモ、タスク、集中、通知、健康、天気、カレンダー、利用上限、LocalSend"></p>

| ページ | 内容 |
|---|---|
| 音楽 | Windows のメディア、iTunes、foobar2000 のジャケット、同期歌詞、再生ボタン、シークバー。背景はジャケットの色に合わせて変わります。 |
| メモ | メモと予定を1つのリストで管理します（例：「会議 20:00」「歯医者 10/28 14:30」）。期限を過ぎると赤くなります。⚙ で通知を設定します。 |
| タスク | 毎週、毎月、四半期ごとの用事を1週間の帯と一緒に表示します。期限が来ると画面中央にカードが出て、完了にするか後で通知するかを選べます。 |
| 集中 | ポモドーロ1セット（25分×4回と休憩）を1本の帯で表示します。計測中はバブルに残り時間が出ます。 |
| 通知 | 最近の Windows 通知を約30件表示し、クリックするとアプリが開きます。「すべて消去」はノッチの中で隠すだけです。 |
| 健康 | 水分補給と立ち上がる時間をバブルで知らせます。丸いボタンで記録し、⚙ で間隔を変えます。 |
| 天気 | 都市を一度入力すると、気温、5つの時間帯の予報グラフ、湿度、風（°C \| °F）、太陽または月の軌道が見られます。 |
| カレンダー | 月曜始まりの月表示です。旧暦を使う地域では 新暦 \| 旧暦 を切り替えられます。 |
| 利用上限 | Claude、Codex、Antigravity の5時間と1週間の利用上限を表示し（インストール済みのアプリのみ）、80% と 95% で知らせます。 |
| LocalSend | [LocalSend](https://localsend.org) を使い、同じ Wi-Fi の近くの端末と写真、ファイル、テキストを送受信します。このページを開くまで受信はオフです。 |

利用上限のページは PC 内のデータを読むだけで、ネットワークには何も送りません。

## メモリと CPU

| 状態 | メモリ | CPU |
|---|---|---|
| 待機中 | 7.3 MB | 0% |
| 音楽を再生中、ノッチは閉じた状態 | 14.5 MB | 0.4% |
| 音楽ページを表示中、オーロラ背景あり | 21.6 MB | 0.5% |

1台の PC のタスクマネージャーで測った値です。実際の数値は PC によって変わります。

<details>
<summary>タスクマネージャーの画面</summary>

![待機中](assets/screenshots/task-manager.png)<br>
![音楽を再生中](assets/screenshots/task-manager-music-pill.png)<br>
![音楽ページを表示中](assets/screenshots/task-manager-music-page.png)

</details>

## ライブアクティビティ

設定 > 機能 > ライブアクティビティ でオンにします（既定はオフ）。作業中はバブルに進み具合の円が出て、終わると知らせます。

- エクスプローラー：コピー、移動、削除、展開の進み具合をパーセントで表示します。
- ダウンロード：Windows のダウンロードフォルダーと Edge、Chrome、Brave を見ています。完了のバナーをクリックするとフォルダーが開きます。
- ビルド：ターミナルでのビルドを追い、終わると成功か失敗かを知らせます。

## AIアプリとの接続（任意）

設定 > 機能 > AIアプリとの接続 を開き、Claude Code / Desktop、Codex、Antigravity のスイッチをオンにします。

- hook を追加する前に今の設定をバックアップします。スイッチをオフにすると、追加した分だけを取り除きます。
- Codex の場合は、オンにした後で Codex を開き、`/hooks` を一度実行して信頼してください。
- 3つのアプリの利用上限は自動で読み取られ、追加の設定はいりません。
- 承認のバナーには、アプリが何をしたいのか（コマンドの実行、ファイルの編集や読み取り、Web を開く、ツールの呼び出し）が簡単に表示されます。時間内に答えなかったときやノッチを終了しているときは、アプリが自分のウィンドウで確認します。

<details>
<summary>手動での設定（上級者向け）</summary>

`tools/` の `puw-notch-approve.ps1`（ターミナルで Claude Code を使う場合は `puw-notch-statusline.ps1` も）を `~/.claude/` にコピーし、対応する設定ファイルを編集します（`<name>` は Windows のユーザー名に置き換えます）。

- Claude (`~/.claude/settings.json`):
```json
"statusLine": { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-statusline.ps1" },
"hooks": {
  "PermissionRequest": [
    { "matcher": "*", "hooks": [ { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-approve.ps1", "timeout": 60 } ] }
  ]
}
```
- Codex (`~/.codex/hooks.json`)：`-App Codex` を渡します。
- Antigravity (`~/.gemini/config/hooks.json`)：`PreToolUse` を追加し、`matcher: "run_command"` と `-App Antigravity` を指定します。

</details>

## ビルド

```bash
cargo build --release
target/release/puw_notch.exe

# インストーラーを dist/ に作成
powershell -ExecutionPolicy Bypass -File tools/build-dist.ps1
# -> dist/puw-notch-setup-v<ver>-x64.exe
```

テストは `cargo test` で実行します。設定は `%APPDATA%\PuwNotch\` に保存され、`notch.log` も同じ場所にあります。

通知は Windows の通知センターから届くので、Windows の通知はオンのままにしてください。隅に出るポップアップを消したいときは、Windows の 設定 > システム > 通知 で「応答不可」をオンにします。ノッチには引き続き表示されます。

## クレジット

天気のデータは [Open-Meteo](https://open-meteo.com)（CC BY 4.0）と [wttr.in](https://wttr.in)、天気とバッテリーのアイコンは [Lucide](https://lucide.dev)（ISC）、バナーのアイコンは [Tabler Icons](https://tabler.io/icons)（MIT）のものです。PUW Notch は [MIT ライセンス](LICENSE)で公開しています。

このページの画像は、アプリの実際のレイアウトをサンプルデータで描画したものです。

## コントリビューター

PUW Notch の改善に協力してくれた皆さんに感謝します。

<a href="https://github.com/erikpuw/puw_notch/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=erikpuw/puw_notch" alt="Contributors" />
</a>

## 支援

PUW Notch が役に立ったら、[paypal.me/erikpuw](https://paypal.me/erikpuw) でコーヒーをごちそうしてください。
