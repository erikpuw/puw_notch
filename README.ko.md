<p align="center">
  <img src="assets/puw_1024.png" width="96" alt="PUW Notch 아이콘">
</p>

<h1 align="center">PUW Notch</h1>

<p align="center"><b>Windows용 다이내믹 아일랜드 스타일 노치.</b></p>

<p align="center">
  음악, 할 일, 알림, 날씨, 캘린더와 작은 로봇이 화면 위쪽 가장자리에 들어 있습니다.<br>
  무료 오픈 소스이며 Rust로 만들었습니다.
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <b>한국어</b> · <a href="README.th.md">ไทย</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.ru.md">Русский</a> · <a href="README.fr.md">Français</a> · <a href="https://github.com/erikpuw/puw_notch/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puw_notch?label=%EC%B5%9C%EC%8B%A0%20%EB%B2%84%EC%A0%84" alt="최신 버전" valign="middle"></a></p>

<p align="center"><img src="assets/readme/tour.gif" width="100%" alt="나란히 놓인 두 데스크톱. 왼쪽은 반투명 유리 켜짐, 오른쪽은 꺼짐. 마우스를 올리면 노치가 열리고 열 페이지를 차례로 보여 줌"></p>

<p align="center"><sub>같은 노치의 두 가지 모양입니다. 왼쪽은 반투명 유리(기본값), 오른쪽은 검은색입니다. 설정 > 모양에서 바꿀 수 있습니다.</sub></p>

> PUW Notch는 이 저장소([github.com/erikpuw/puw_notch](https://github.com/erikpuw/puw_notch))의 [Releases](https://github.com/erikpuw/puw_notch/releases)에서만 받으세요. 다른 사이트의 파일은 변조되었을 수 있습니다.

[설치](#설치) · [유리 효과](#유리-효과) · [주요 기능](#주요-기능) · [열 개의 페이지](#열-개의-페이지) · [메모리와 CPU](#메모리와-cpu) · [AI 앱 연결(선택)](#ai-앱-연결선택) · [빌드](#빌드)

## 설치

[최신 버전](https://github.com/erikpuw/puw_notch/releases/latest)에서 `puw-notch-setup-*-x64.exe`(약 1.2MB)를 받아 실행하세요. PUW Notch가 이미 실행 중이면 먼저 트레이 아이콘을 오른쪽 클릭하고 종료를 선택하세요.

<details>
<summary>처음 실행할 때 Windows 경고가 뜨나요?</summary>

앱에 아직 코드 서명이 없어서 실행하기 전에 Windows가 확인을 요청할 수 있습니다.

- SmartScreen("Windows의 PC 보호"): 추가 정보를 클릭한 다음 실행을 누릅니다.
- 다운로드한 파일로 표시된 경우: 파일을 오른쪽 클릭해 속성을 열고 차단 해제에 체크한 뒤 확인을 누릅니다.
- 스마트 앱 컨트롤(Windows 11에서 앱이 차단되었다고 표시될 때): Windows는 앱별 예외를 허용하지 않으므로 이 기능이 꺼져 있을 때만 PUW Notch가 실행됩니다(설정 > 개인 정보 및 보안 > Windows 보안 > 앱 및 브라우저 컨트롤 > 스마트 앱 컨트롤 설정). 끄면 PC 전체의 보호 수준이 낮아지니 잘 생각하고 바꾸세요. 직접 빌드한 파일도 서명이 없어 똑같이 차단될 수 있습니다.

</details>

## 유리 효과

노치 너머로 바탕 화면이 비칩니다. 반투명 유리는 뒤쪽을 흐리게 하고, Liquid Glass는 가장자리의 배경을 렌즈처럼 굴절시킵니다.

<p align="center"><img src="assets/readme/glass.gif" width="100%" alt="노치 모서리 확대. 뒤로 지나가는 도형이 왼쪽 반투명 유리에서는 흐려지고 오른쪽 Liquid Glass에서는 가장자리에서 휘어짐"></p>

설정 > 모양에서 스타일을 고릅니다. 반투명 유리는 기본으로 켜져 있고 색조는 세 가지(Windows 설정, 밝게, 어둡게)입니다. 흐림 효과만 남기고 테두리를 없앤 평면도 있습니다.

<table>
<tr>
<td width="50%" valign="top"><img src="assets/readme/look-raised.png" alt="얇고 밝은 테두리가 있는 입체 유리의 모서리"><br><b>입체(기본값)</b><br>가장자리에 얇고 밝은 테두리가 있는 반투명 유리입니다.</td>
<td width="50%" valign="top"><img src="assets/readme/look-black.png" alt="유리를 끈 검은색 노치의 모서리"><br><b>검은색</b><br>유리 효과를 끈 상태입니다. 어떤 배경 화면에서도 패널이 검은색으로 보입니다.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/look-liquid-glass.png" alt="가장자리 뒤쪽을 휘어 보이게 하는 Liquid Glass의 모서리"><br><b>Liquid Glass</b><br>가장자리 뒤에 있는 것이 휘어 보입니다. 일부 화면 녹화 프로그램에서는 이 효과가 녹화되지 않습니다.</td>
<td width="50%" valign="top"><img src="assets/readme/look-pill.png" alt="위쪽 가장자리 아래에 떠 있는 알약의 모서리"><br><b>알약형</b><br>위쪽 가장자리 아래에 떠 있고 네 모서리가 둥급니다. 유리 효과는 켜도 되고 꺼도 됩니다. 기본값은 노치형입니다.</td>
</tr>
</table>

## 주요 기능

왼쪽 열은 유리 켜짐, 오른쪽 열은 유리 꺼짐입니다. 기능은 똑같습니다.

<table>
<tr><th>유리 켜짐(기본값)</th><th>유리 꺼짐</th></tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/banners.gif" alt="메시지, 블루투스 기기, Wi-Fi 배너"><br><b>배너</b><br>Windows 알림, 볼륨, 밝기, 마이크, Caps/Num Lock, 배터리, USB, Wi-Fi, 블루투스, 비행기 모드를 보여 줍니다. 여러 개가 겹치면 하나씩 차례로 나타납니다.</td>
<td width="50%" valign="top"><img src="assets/readme/approve.gif" alt="허용을 클릭해 승인 요청에 답하는 모습"><br><b>노치에서 승인</b><br>Claude, Codex, Antigravity의 권한 요청에 바로 허용 또는 거부로 답합니다. <a href="#ai-앱-연결선택">처음 한 번 설정</a>이 필요합니다.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/bubble.gif" alt="집중 남은 시간, 물방울, 걷는 사람이 차례로 나오는 말풍선"><br><b>말풍선</b><br>노치 옆으로 떨어져 나와 집중 남은 시간, 물 마시기, 일어서기 알림을 보여 줍니다. 클릭하면 해당 페이지로 이동합니다.</td>
<td width="50%" valign="top"><img src="assets/readme/live-tasks.gif" alt="다운로드에 따라 말풍선의 고리가 채워지고 완료 배너가 나옴"><br><b>실시간 활동</b><br>파일 복사, 다운로드, 빌드 진행 상황을 보여 줍니다. 기본은 꺼짐입니다. <a href="#실시간-활동">켜는 방법</a></td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/localsend.gif" alt="사진을 노치에 놓아 휴대폰으로 보내는 모습"><br><b>LocalSend</b><br>파일을 노치에 놓고 같은 Wi-Fi의 휴대폰이나 컴퓨터를 고르면 전송됩니다. <a href="https://localsend.org">LocalSend</a>와 함께 사용합니다.</td>
<td width="50%" valign="top"><img src="assets/readme/robot.gif" alt="로봇이 주위를 둘러보고 고개를 갸웃한 뒤 웃는 모습"><br><b>로봇</b><br>음악 없이 30초 동안 가만히 두면 시계 대신 로봇 얼굴이 나옵니다. 완전히 충전되면 웃고, 배터리가 부족하면 슬퍼합니다.</td>
</tr>
</table>

그 밖에:

- 아래 글자를 가리면 노치가 작아지고, 전체 화면 게임이나 동영상 중에는 자동으로 숨습니다.
- 트레이 아이콘을 클릭하면 설정이 열리고, 오른쪽 클릭하면 설정, 정보, 종료 메뉴가 나옵니다. 설정을 바꾸면 바로 적용되고 자동으로 저장됩니다.
- 화면 언어는 베트남어, 영어, 중국어 간체, 일본어, 한국어, 태국어, 스페인어, 포르투갈어, 독일어, 러시아어, 프랑스어입니다. 설정 > 시스템 > 언어에서 고르세요. 설치 프로그램도 같은 11개 언어를 지원하며 오른쪽 위 메뉴에서 바꿉니다. 이 페이지의 이미지는 영어 화면입니다.
- "Windows 시작 시 실행"을 켤 때 관리자 권한을 한 번 요청합니다.

## 열 개의 페이지

‹ ›로 페이지를 넘기거나, 점에 마우스를 올려 아이콘을 고르세요. 설정에서 숨긴 페이지는 완전히 멈춥니다.

<p align="center"><img src="assets/readme/pages.png" width="100%" alt="열 개의 페이지. 다섯 개는 유리 켜짐, 다섯 개는 꺼짐: 음악, 메모, 할 일, 집중, 알림, 건강, 날씨, 캘린더, 사용 한도, LocalSend"></p>

| 페이지 | 기능 |
|---|---|
| 음악 | Windows 미디어, iTunes, foobar2000의 앨범 표지, 싱크 가사, 재생 버튼, 탐색 막대. 배경은 표지 색에 맞춰 바뀝니다. |
| 메모 | 메모와 약속을 한 목록에서 관리합니다(예: "회의 20:00", "치과 10/28 14:30"). 시간이 지난 항목은 빨갛게 표시됩니다. ⚙에서 알림을 설정합니다. |
| 할 일 | 매주, 매월, 분기마다 반복되는 일을 한 주 띠와 함께 보여 줍니다. 때가 되면 화면 가운데에 카드가 떠서 완료하거나 나중에 알림을 받을 수 있습니다. |
| 집중 | 포모도로 한 세트(25분 4라운드와 휴식)를 띠 하나로 보여 줍니다. 타이머가 도는 동안 말풍선에 남은 시간이 나옵니다. |
| 알림 | 최근 Windows 알림을 약 30개 보여 주고, 클릭하면 해당 앱이 열립니다. "모두 지우기"는 노치 안에서만 숨깁니다. |
| 건강 | 물 마시기와 일어서기 알림이 말풍선에 나옵니다. 둥근 버튼으로 기록하고 ⚙에서 간격을 바꿉니다. |
| 날씨 | 도시를 한 번 입력하면 기온, 다섯 시간대 예보 곡선, 습도, 바람(°C \| °F), 해나 달의 경로를 볼 수 있습니다. |
| 캘린더 | 월요일부터 시작하는 월간 달력입니다. 음력을 쓰는 지역에서는 양력 \| 음력을 바꿀 수 있습니다. |
| 사용 한도 | Claude, Codex, Antigravity의 5시간 및 주간 사용 한도를 보여 주고(설치된 앱만 표시) 80%와 95%에서 알려 줍니다. |
| LocalSend | [LocalSend](https://localsend.org)로 같은 Wi-Fi의 주변 기기와 사진, 파일, 텍스트를 주고받습니다. 이 페이지를 열기 전에는 받기가 꺼져 있습니다. |

사용 한도 페이지는 PC에 있는 데이터만 읽고 네트워크로 아무것도 보내지 않습니다.

## 메모리와 CPU

| 상태 | 메모리 | CPU |
|---|---|---|
| 대기 중 | 7.3 MB | 0% |
| 음악 재생 중, 노치 닫힘 | 14.5 MB | 0.4% |
| 음악 페이지 열림, 오로라 배경 | 21.6 MB | 0.5% |

PC 한 대의 작업 관리자에서 잰 값이며, 실제 수치는 PC마다 다릅니다.

<details>
<summary>작업 관리자 화면</summary>

![대기 중](assets/screenshots/task-manager.png)<br>
![음악 재생 중](assets/screenshots/task-manager-music-pill.png)<br>
![음악 페이지 열림](assets/screenshots/task-manager-music-page.png)

</details>

## 실시간 활동

설정 > 기능 > 실시간 활동에서 켭니다(기본은 꺼짐). 작업 중에는 말풍선에 진행 고리가 나오고, 끝나면 알려 줍니다.

- 파일 탐색기: 복사, 이동, 삭제, 압축 풀기 진행률을 퍼센트로 보여 줍니다.
- 다운로드: Windows 다운로드 폴더와 Edge, Chrome, Brave를 지켜봅니다. 완료 배너를 클릭하면 폴더가 열립니다.
- 빌드: 터미널 빌드를 지켜보다가 끝나면 성공 또는 실패를 알려 줍니다.

## AI 앱 연결(선택)

설정 > 기능 > AI 앱 연결을 열고 Claude Code / Desktop, Codex, Antigravity 스위치를 켭니다.

- hook을 추가하기 전에 기존 설정을 백업하고, 스위치를 끄면 추가한 부분만 지웁니다.
- Codex는 스위치를 켠 뒤 Codex를 열고 `/hooks`를 한 번 실행해 신뢰하도록 해 주세요.
- 세 앱의 사용 한도는 자동으로 읽으며 따로 설정할 필요가 없습니다.
- 승인 배너에는 앱이 하려는 일(명령 실행, 파일 편집이나 읽기, 웹 열기, 도구 호출)이 쉬운 말로 나옵니다. 제때 답하지 않거나 노치가 꺼져 있으면 앱이 자기 창에서 다시 묻습니다.

<details>
<summary>수동 설정(고급)</summary>

`tools/`의 `puw-notch-approve.ps1`(터미널에서 Claude Code를 쓰면 `puw-notch-statusline.ps1`도)을 `~/.claude/`에 복사한 뒤 해당 설정 파일을 고칩니다(`<name>`은 Windows 사용자 이름으로 바꾸세요).

- Claude (`~/.claude/settings.json`):
```json
"statusLine": { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-statusline.ps1" },
"hooks": {
  "PermissionRequest": [
    { "matcher": "*", "hooks": [ { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-approve.ps1", "timeout": 60 } ] }
  ]
}
```
- Codex (`~/.codex/hooks.json`): `-App Codex`를 넘깁니다.
- Antigravity (`~/.gemini/config/hooks.json`): `PreToolUse`를 추가하고 `matcher: "run_command"`와 `-App Antigravity`를 지정합니다.

</details>

## 빌드

```bash
cargo build --release
target/release/puw_notch.exe

# 설치 프로그램을 dist/에 만들기
powershell -ExecutionPolicy Bypass -File tools/build-dist.ps1
# -> dist/puw-notch-setup-v<ver>-x64.exe
```

테스트는 `cargo test`로 실행합니다. 설정은 `%APPDATA%\PuwNotch\`에 저장되며 `notch.log`도 같은 곳에 있습니다.

알림은 Windows 알림 센터에서 가져오므로 Windows 알림을 켜 두어야 합니다. 구석에 뜨는 팝업을 숨기려면 Windows의 설정 > 시스템 > 알림에서 방해 금지를 켜세요. 노치에는 계속 표시됩니다.

## 크레딧

날씨 데이터는 [Open-Meteo](https://open-meteo.com)(CC BY 4.0)와 [wttr.in](https://wttr.in)에서 가져옵니다. 날씨와 배터리 아이콘은 [Lucide](https://lucide.dev)(ISC), 배너 아이콘은 [Tabler Icons](https://tabler.io/icons)(MIT)입니다. PUW Notch는 [MIT 라이선스](LICENSE)로 배포됩니다.

이 페이지의 이미지는 앱의 실제 화면 구성을 예시 데이터로 그린 것입니다.

## 기여자

PUW Notch를 개선하는 데 도움을 주신 모든 분께 감사드립니다.

<a href="https://github.com/erikpuw/puw_notch/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=erikpuw/puw_notch" alt="Contributors" />
</a>

## 후원

PUW Notch가 도움이 되었다면 [paypal.me/erikpuw](https://paypal.me/erikpuw)에서 커피 한 잔 사 주세요.
