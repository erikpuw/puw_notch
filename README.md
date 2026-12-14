<p align="center">
  <img src="assets/puw_1024.png" width="112" alt="Biểu tượng PUW Notch">
</p>

<h1 align="center">PUW Notch</h1>

<p align="center"><b>Chiếc notch sống ngay trên Windows của bạn.</b></p>

<p align="center">
  Nhạc, việc, thông báo, thời tiết, lịch và một chú robot nhỏ, gói gọn ở mép trên màn hình theo kiểu Dynamic Island.<br>
  Viết bằng Rust, exe ~1235 KB, không WebView, không cần cài Visual C++ Redistributable.
</p>

<p align="center"><b>Tiếng Việt</b> · <a href="README.en.md">English</a> · <a href="https://github.com/erikpuw/puw_notch/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puw_notch?label=B%E1%BA%A3n%20m%E1%BB%9Bi%20nh%E1%BA%A5t" alt="Bản mới nhất" valign="middle"></a></p>

> **Chỉ tải từ nguồn của tác giả.** PUW Notch do tác giả (erikpuw) phát hành duy nhất tại [github.com/erikpuw/puw_notch](https://github.com/erikpuw/puw_notch). Bản tải từ nơi khác (trang chia sẻ, kho khác, bản đóng gói lại, tệp gửi qua mạng) không do tác giả kiểm soát và không được đảm bảo: có thể đã bị sửa đổi hoặc chèn thêm mã. Hãy chỉ dùng bản ở mục [Releases](https://github.com/erikpuw/puw_notch/releases) của kho này.

## Tính năng

| Tính năng | Làm gì |
|---|---|
| **Notch** | Giờ, vòng pin và sóng nhạc. Rê chuột để mở bảng. Hai kiểu, chọn trong Cài đặt: tai thỏ hoặc viên thuốc nổi. |
| **Bong bóng** | Khi đang Tập trung, có tác vụ nền hoặc tới giờ nhắc, một bong bóng tròn tách khỏi notch như giọt nước và nằm bên phải. Bấm vào để mở trang tương ứng. Mở bảng hay có banner thì bong bóng nhập lại, xong thì tách ra lại. |
| **Tự né** | Thu mini khi đè lên chữ bên dưới, ẩn khi chơi game hoặc xem phim toàn màn hình. Vẫn hiện khi quay hoặc chia sẻ màn hình, trừ khi dùng kính Liquid Glass. |
| **Banner** | Thông báo Windows, âm lượng, độ sáng, mic, Caps/Num Lock, pin, USB, Wi-Fi, Bluetooth, máy bay. Nhiều thông báo đến cùng lúc thì hiện lần lượt. |
| **Banner mạng** | Wi-Fi, Bluetooth và máy bay mỗi thứ một banner. Wi-Fi bật hoặc máy bay tắt thì banner liệt kê từng bước (kết nối mạng, VPN, thiết bị Bluetooth), tích xanh khi xong. Bật tắt nhanh chỉ giữ trạng thái cuối. |
| **Tác vụ trực tiếp** | Sao chép, xóa tệp, tải file và build đang chạy hiện trong bong bóng, xong thì banner báo kết quả. Mặc định tắt, [chi tiết](#tác-vụ-nền-trực-tiếp). |
| **Duyệt trên notch** | Câu hỏi của Claude Code, Codex và Antigravity hiện thành banner, bấm **Đồng ý** / **Không**. Không tự duyệt. [Cách thiết lập](#thiết-lập-cho-claude-code-tuỳ-chọn). |
| **Robot** | 30 giây không đụng máy thì mặt robot thay đồng hồ: mừng khi pin đầy, buồn khi pin yếu. Bật / tắt trong Cài đặt. |
| **Nhẹ** | Khi nghỉ chừng 7 MB RAM và 0% CPU, phát nhạc chừng 14 MB, mở trang Nhạc chừng 22 MB ([ảnh Task Manager](#nhẹ-và-menu-tray)). |
| **Tray** | Cài đặt…, Giới thiệu, Thoát. Cài đặt mở một cửa sổ riêng gồm Tổng quan, Giao diện, Trang hiển thị, Tính năng, Hệ thống và Giới thiệu. |

Trang đã ẩn trong Cài đặt thì ngừng hẳn.

**Khởi động cùng Windows** hỏi quyền quản trị khi bật. Task mở notch qua Windows Shell sau khi đăng nhập 15 giây, hỗ trợ cả bản ký số có `uiAccess`. Nếu task được tạo bằng bản cũ, tắt rồi bật lại tùy chọn sau khi cập nhật. Bỏ tick thì tắt.

**10 trang**, chuyển bằng ‹ › hoặc rê chuột vào chấm trang: chấm mở thành hàng biểu tượng để chọn thẳng một trang.

| Trang | Làm gì |
|---|---|
| **Nhạc** | Ảnh bìa, lời đồng bộ, điều khiển phát, kéo thanh để tua (Windows, iTunes, foobar2000). Nút lời mở rộng bảng; nền theo màu bìa. |
| **Ghi chú** | Ghi chú và lịch hẹn trong một danh sách. Gõ "Họp 20:00" hay "Khám răng 28/10 14:30". Quá giờ tô đỏ; ⚙ chọn nhắc trước. |
| **Task** | Việc lặp theo tuần, tháng hoặc quý, kèm lịch tuần có chấm màu. Báo đúng giờ hạn đã đặt (và nhắc khi mở máy từ 7 ngày trước hạn nếu bật) bằng hộp giữa màn hình, phía sau mờ đi. "Đã làm" là xong kỳ đó; "Nhắc lại sau" thì báo tiếp sau 30 phút (chỉnh được). |
| **Tập trung** | Pomodoro: cả chu kỳ (4 vòng 25 phút, nghỉ 5 và 15) trên một thanh. Đang đếm thì bong bóng hiện số phút còn lại. Hết đoạn thì banner báo và đoạn kế tự chạy. |
| **Thông báo** | ~30 thông báo Windows gần nhất, bấm để mở app. "Xóa hết" chỉ ẩn trong notch. |
| **Sức khỏe** | Nhắc uống nước và đứng dậy bằng bong bóng, nút tròn để ghi nhận, chỉnh ở ⚙. |
| **Thời tiết** | Gõ tên thành phố một lần: nhiệt độ, 5 mốc giờ tới trên một đường cong kèm khả năng mưa, cảm giác, độ ẩm, gió, °C \| °F. Nút mặt trời đổi sang đường đi của mặt trời. Dữ liệu Open-Meteo, khi Open-Meteo hết lượt thì lấy từ wttr.in. |
| **Lịch** | Một tháng, tuần từ thứ Hai, ngày chọn hiện lớn bên trái. Không có ngày lễ. Ở máy đặt vùng Việt Nam, Trung Quốc, Hồng Kông, Ma Cao, Đài Loan hoặc Hàn Quốc có nút **Dương \| Âm** để xem âm lịch. |
| **Giới hạn** | Hạn mức 5 giờ và tuần của Claude, Codex, Antigravity, mỗi app một tab, chỉ hiện app có trên máy. Banner báo khi qua 80% và 95%. |
| **LocalSend** | Gửi và nhận ảnh, tệp hay đoạn chữ với điện thoại và máy tính cùng Wi-Fi qua app [LocalSend](https://localsend.org) (có sẵn trên App Store và Google Play). Chỉ mở nhận khi bạn vào trang này để tránh bị gửi nhầm; kéo tệp lên mép trên là notch tự mở để thả, còn khi đang truyền mà đóng bảng thì tiến độ chuyển ra bong bóng bên cạnh. |

Trang Giới hạn chỉ đọc dữ liệu trên máy, không gửi đi đâu: Claude đọc file do app desktop ghi (Claude Code ở terminal qua `statusLine`), Codex đọc log phiên trong `~/.codex`, Antigravity hỏi chính app khi nó đang mở.

Ghi công: dữ liệu thời tiết [Open-Meteo](https://open-meteo.com) (CC BY 4.0) và [wttr.in](https://wttr.in), icon thời tiết và pin [Lucide](https://lucide.dev) (ISC), icon banner [Tabler Icons](https://tabler.io/icons) (MIT).

## Tác vụ nền trực tiếp

Bật ở **Cài đặt → Tính năng → Tác vụ nền trực tiếp** (mặc định tắt). Trong lúc chạy, bong bóng cạnh notch hiện vòng phần trăm; tải file và build không có phần trăm thì vòng quay. Mỗi lần theo một tác vụ, ưu tiên Explorer, rồi tải file, rồi build. Xong thì banner báo kết quả.

- **Explorer:** sao chép, di chuyển, xóa và giải nén, kèm phần trăm. Không bắt được thao tác quá nhanh hoặc không có cửa sổ tiến trình.
- **Tải file:** thư mục Downloads của Windows và thư mục tải của Edge, Chrome, Brave. Tải xong banner hiện tên file và dung lượng, bấm vào để mở thư mục. Không có phần trăm, chưa hỗ trợ Firefox.
- **Build:** cargo, msbuild, dotnet, make, cmake, ninja, go chạy từ terminal. Kết thúc báo dấu tích xanh hoặc dấu ✕ đỏ theo mã thoát.

## Ảnh chụp

| Ảnh chụp | Ảnh chụp |
|---|---|
| ![Nhạc](assets/screenshots/page-music.png)<br>**Nhạc**: ảnh bìa, tên bài, lời, nền và đường aurora theo màu bìa | ![Nhạc khi không phát](assets/screenshots/page-music-empty.png)<br>**Nhạc** khi chưa phát gì |
| ![Ghi chú](assets/screenshots/page-tasks.png)<br>**Ghi chú**: ghi chú và lịch hẹn trong một danh sách | ![Thông báo](assets/screenshots/page-notifications.png)<br>**Thông báo**: kèm icon của từng app |
| ![Tập trung](assets/screenshots/page-focus.png)<br>**Tập trung**: cả chu kỳ Pomodoro trên một thanh | ![Pill đang đếm giờ](assets/screenshots/pill-focus.png)<br>**Bong bóng** khi đang đếm: số phút còn lại |
| ![Sức khỏe](assets/screenshots/page-health.png)<br>**Sức khỏe**: nhắc uống nước, đứng dậy | ![Banner](assets/screenshots/banner.png)<br>**Banner** thông báo |

![Nhạc với lời](assets/screenshots/page-music-lyrics.png)<br>**Nhạc** với lời bài hát: bảng giãn ngang, dòng đang hát sáng ở giữa, đường aurora lượn dọc đáy bảng

![Chọn trang nhanh](assets/screenshots/page-nav.png)<br>**Chọn trang nhanh**: rê chuột vào chấm trang, chấm mở thành hàng biểu tượng, bấm một biểu tượng để sang thẳng trang đó

| ![Thời tiết](assets/screenshots/page-weather.png)<br>**Thời tiết**: icon lớn, nhiệt độ, đường cong 5 mốc giờ tới kèm khả năng mưa, chấm xanh ở giờ hiện tại, nút °C / °F | ![Đường đi của mặt trời ban ngày](assets/screenshots/page-weather-sun.png)<br>**Ban ngày**: cung xanh từ lúc mọc đến lặn, mặt trời đứng đúng giờ hiện tại | ![Đường đi của mặt trời ban đêm](assets/screenshots/page-weather-night.png)<br>**Ban đêm**: trăng khuyết đi dọc cung từ lúc lặn đến lúc mọc |
|---|---|---|

| ![Lịch](assets/screenshots/page-calendar.png)<br>**Lịch**: ngày lớn, tuần từ thứ Hai, ‹ › đổi tháng | ![Lịch âm](assets/screenshots/page-calendar-lunar.png)<br>**Âm lịch**: nút Dương \| Âm đổi số trên lưới (chỉ ở vùng có âm lịch) |
|---|---|

| ![Task](assets/screenshots/page-task.png)<br>**Task**: tuần này với chấm màu cho từng ngày, bên phải là các task đã lên lịch | ![LocalSend](assets/screenshots/page-localsend.png)<br>**LocalSend**: thả tệp hoặc dán chữ bên trái, bấm chọn điện thoại hay máy tính bên phải để gửi |
|---|---|

| ![Bật Wi-Fi](assets/screenshots/banner-wifi.png)<br>**Bật Wi-Fi**: kết nối mạng, rồi VPN đã chạy trước đó | ![Tắt chế độ máy bay](assets/screenshots/banner-airplane-off.png)<br>**Tắt chế độ máy bay**: các bước hiện sẵn, tích dần khi xong |
|---|---|
| ![Bật chế độ máy bay](assets/screenshots/banner-airplane-on.png)<br>**Bật chế độ máy bay**: Wi-Fi, Bluetooth, VPN tắt theo | ![Hai thiết bị Bluetooth](assets/screenshots/banner-bluetooth.png)<br>**Bluetooth**: hai thiết bị trở lên, mỗi thiết bị một dòng kèm pin |

**Giới hạn** của Claude, Codex và Antigravity. Tab Codex ghi gói của tài khoản đang dùng, gói free tính theo 30 ngày:

| Claude | Codex (gói free, 30 ngày) | Antigravity |
|---|---|---|
| ![](assets/screenshots/page-usage-claude.png) | ![](assets/screenshots/page-usage-codex.png) | ![](assets/screenshots/page-usage-antigravity.png) |

**Nhắc uống nước và đứng dậy**: tới giờ thì bong bóng giọt nước hoặc người đi bộ tách ra cạnh notch và ở đó tới khi ghi nhận ở trang Sức khỏe (có sẵn "Để sau 10 phút") hoặc bấm vào bong bóng. Đạt mục tiêu nước trong ngày thì banner báo:

| Đến giờ uống | Ngồi lâu | Đạt mục tiêu |
|---|---|---|
| ![](assets/screenshots/bubble-water.png) | ![](assets/screenshots/bubble-standup.png) | ![](assets/screenshots/banner-water-goal.png) |

**Duyệt ngay trên notch**: bấm là trả lời.

| Claude (câu hỏi chọn) | Antigravity (xin quyền dùng công cụ) |
|---|---|
| ![](assets/screenshots/banner-approve-claude.png) | ![](assets/screenshots/banner-approve-antigravity.png) |

**Kính mờ cho trang** (Cài đặt, Giao diện): trang mở rộng trong suốt, nền phía sau mờ nhẹ và có viền sáng chạy quanh. Tai thỏ để hở cạnh trên nên không có vạch sáng sát mép màn hình. Mục **Kiểu kính** có ba lựa chọn: **Kính nổi** (mặc định, có viền và ánh sáng ở mép), **Kính phẳng** (không viền, chỉ có nền mờ) và **Liquid Glass** (mép kính bẻ cong hình phía sau như thủy tinh thật). Mục **Màu kính** có ba lựa chọn: **Theo Windows** (mặc định, đổi sáng hoặc tối cùng hệ thống), **Sáng** (kính như thường) và **Tối** (thêm một lớp đen lên kính, vẫn trong suốt). Bảng Cài đặt luôn tối.

| Tai thỏ | Viên thuốc |
|---|---|
| ![](assets/screenshots/glass-ears.png) | ![](assets/screenshots/glass-pill.png) |

**Liquid Glass**: giữa kính mờ theo thanh trượt **Độ mờ kính**, còn mép kính vẫn nét và bẻ cong những gì nằm phía sau. Viền sáng chỉ nằm ở mép trên và hai góc bo phía trên, hai cạnh dọc và đáy không có vạch sáng. Chữ, icon và đường kẻ trên kính tự đổi màu theo độ sáng của thứ nằm phía sau: nền sáng thì chữ tối, nền tối thì chữ trắng, nên đặt notch trên desktop sáng vẫn đọc được. Các màu riêng như pin, nút duyệt hay vòng tiến độ giữ màu và đậm lên trên nền sáng. Để làm được vậy, notch tự đọc hình desktop phía sau nó qua Desktop Duplication và chỉ ẩn mình khỏi đường đọc đó. Ảnh chụp màn hình và phần lớn công cụ quay hay chia sẻ màn hình vẫn thấy notch, trừ công cụ cũng đọc màn hình bằng Desktop Duplication (ví dụ OBS Display Capture ở chế độ DXGI). Hai ảnh dưới đây chụp thẳng từ màn hình: trang Ghi chú trên một hình nền nhiều màu.

| Tai thỏ | Viên thuốc |
|---|---|
| ![](assets/screenshots/liquid-ears.png) | ![](assets/screenshots/liquid-pill.png) |

**Kiểu viên thuốc** (Cài đặt, Giao diện, Kiểu notch): nổi cách mép trên màn hình, bo tròn đủ bốn góc. Mặc định vẫn là tai thỏ.

| Thu gọn | Đang phát nhạc | Trang mở rộng |
|---|---|---|
| ![](assets/screenshots/style-pill-idle.png) | ![](assets/screenshots/style-pill-music.png) | ![](assets/screenshots/style-pill-page.png) |

Viên thuốc thu gọn:

| Đang phát nhạc | Bình thường | Robot khi để yên | Robot vui |
|---|---|---|---|
| ![](assets/screenshots/pill-music.png) | ![](assets/screenshots/pill-idle.png) | ![](assets/screenshots/robot.png) | ![](assets/screenshots/robot-happy.png) |

Có thời tiết:

| Bình thường | Đang phát nhạc |
|---|---|
| ![](assets/screenshots/weather-pill.png) | ![](assets/screenshots/weather-pill-music.png) |

## Nhẹ và menu tray

Task Manager ở ba trạng thái (đo trên một máy, số thay đổi theo máy):

| Notch đang nghỉ | Phát nhạc, dạng pill | Mở trang Nhạc, có aurora |
|---|---|---|
| ![](assets/screenshots/task-manager.png)<br>0% CPU, 7,3 MB RAM | ![](assets/screenshots/task-manager-music-pill.png)<br>0,4% CPU, 14,5 MB RAM | ![](assets/screenshots/task-manager-music-page.png)<br>0,5% CPU, 21,6 MB RAM |

Chuột phải vào biểu tượng ở khay hệ thống có ba mục: **Cài đặt…**, **Giới thiệu** và **Thoát**. Mọi tùy chọn nằm trong cửa sổ cài đặt, chia sáu mục: Tổng quan (thẻ tóm tắt và ba công tắc hay dùng), Giao diện, Trang hiển thị, Tính năng, Hệ thống và Giới thiệu. Thay đổi có hiệu lực ngay và tự lưu. Mục Giới thiệu tóm tắt tính năng và có nút ủng hộ PayPal.

![](assets/screenshots/tray-vi.png)

![](assets/screenshots/settings.png)

## Tải về và chạy

Tải bản cài đặt `puw-notch-setup-*-x64.exe` (~1081 KB, chọn thư mục, tự khởi động cùng Windows và gỡ trong Settings → Apps) ở [Releases (bản mới nhất)](https://github.com/erikpuw/puw_notch/releases/latest) rồi chạy để cài (chỉ tải ở đây, xem lưu ý ở đầu trang). Nếu PUW Notch đang chạy, hãy tắt trước khi cài đặt hoặc cập nhật (chuột phải biểu tượng ở khay hệ thống → **Thoát**).

App chưa có chữ ký số, nên không có gì khác ngoài nguồn này để xác nhận file là của tác giả, và Windows có thể chặn:

Exe đã gồm sẵn thư viện C của Visual C++ (liên kết tĩnh), nên máy mới cài Windows chạy được ngay, không cần cài vcredist.

- **SmartScreen** ("Windows protected your PC"): bấm **More info** → **Run anyway**.
- **File bị đánh dấu tải từ mạng**: chuột phải vào file → **Properties** → tick **Unblock** → OK.
- **Smart App Control** (Windows 11, hiện "App blocked" và không có nút chạy tiếp): tắt ở Settings → Privacy & security → Windows Security → App & browser control → Smart App Control settings → **Off**. Tắt rồi không bật lại được nếu không cài lại Windows. Cách khác là tự build từ mã nguồn.

## Build

```bash
cargo build --release
target/release/puw_notch.exe

# Tạo bản cài đặt vào thư mục dist/
powershell -ExecutionPolicy Bypass -File tools/build-dist.ps1
# -> dist/puw-notch-setup-v<ver>-x64.exe
```

Test: `cargo test`. Cài đặt lưu ở `%APPDATA%\PuwNotch\`, nhật ký ở `notch.log` cùng thư mục.

Thông báo đọc từ trung tâm thông báo Windows, nên phải bật thông báo Windows. Muốn không hiện banner ở góc phải màn hình, bật **Không làm phiền** (Cài đặt → Hệ thống → Thông báo): notch vẫn hiện như thường.

## Thiết lập cho Claude Code (tuỳ chọn)

**Cách nhanh:** vào **Cài đặt → Tính năng → Kết nối với app AI** và bật công tắc duyệt lệnh cho Claude Code, Codex hoặc Antigravity. Hạn mức thì notch tự đọc từ app Claude, Codex và Antigravity, không cần công tắc nào (riêng Claude Code ở terminal cần `statusLine`, làm tay theo phần dưới). PUW Notch tự chép script và thêm hook vào file cấu hình của app đó, sao lưu file cũ thành `.puw-notch.bak` và không đụng các hook khác. Tắt công tắc thì chỉ gỡ phần của notch. Không làm được (app chưa cài, file không phải JSON thường, đã có `statusLine` khác) thì hiện lỗi ngay dưới nhóm. Claude Code và Antigravity nhận hook ở phiên mới; Codex vẫn cần gõ `/hooks` để tin cậy. Cách làm tay bên dưới vẫn dùng được.

Phần duyệt ngay trên notch và số giới hạn của Claude Code ở terminal cần hai script nhỏ trong `tools/`. Chép chúng vào `~/.claude/` rồi thêm vào `~/.claude/settings.json` (thay `<tên>` bằng tên người dùng Windows):

```json
"statusLine": { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<tên>/.claude/puw-notch-statusline.ps1" },
"hooks": {
  "PermissionRequest": [
    { "matcher": "*", "hooks": [ { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<tên>/.claude/puw-notch-approve.ps1", "timeout": 60 } ] }
  ]
}
```

- `puw-notch-approve.ps1` (hook): gửi yêu cầu duyệt tới notch. Notch không chạy, không bấm trong 50 giây hoặc bấm **Trong app** thì Claude hỏi như bình thường.
- `puw-notch-statusline.ps1` (statusLine): chỉ cần khi dùng Claude Code ở terminal.
- Antigravity và hạn mức của Codex không cần thiết lập. Duyệt lệnh Codex xem phần dưới.

## Thiết lập cho Codex (tuỳ chọn)

Hạn mức của Codex notch đọc thẳng từ `~/.codex`, không cần thiết lập. Để **duyệt lệnh của Codex ngay trên notch**, dùng chung script `puw-notch-approve.ps1` với Claude Code: chép nó vào `~/.claude/` (hoặc chỗ bạn thích) rồi thêm một mục `PermissionRequest` vào `~/.codex/hooks.json` (thay `<tên>` bằng tên người dùng Windows):

```json
{
  "hooks": {
    "PermissionRequest": [
      { "hooks": [ { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<tên>/.claude/puw-notch-approve.ps1 -App Codex" } ] }
    ]
  }
}
```

- Nếu `hooks.json` đã có mục `PermissionRequest`, thêm nhóm trên vào **cuối** mảng để không đổi vị trí các hook cũ.
- Codex chỉ chạy hook đã được tin cậy: mở Codex, gõ `/hooks` và tin cậy hook mới.
- Từ đó khi Codex xin quyền, banner **Codex** hiện trên notch; bấm **Đồng ý** hoặc **Không**. Notch không chạy hoặc không bấm trong 50 giây thì Codex hỏi như bình thường.
- `-App` là tên hiện trên banner. `-Log` ghi những gì hook nhận vào `%TEMP%\puw-notch-hook.log` để xem một app gửi gì; đừng để bật thường xuyên vì nó lưu cả lệnh.

## Thiết lập cho Antigravity (tuỳ chọn)

Để **duyệt lệnh của Antigravity ngay trên notch** qua cơ chế Hook chính thức (nhanh và ổn định hơn đọc tiến trình), dùng chung script `puw-notch-approve.ps1` rồi thêm vào `~/.gemini/config/hooks.json` (thay `<tên>` bằng tên người dùng Windows):

```json
{
  "puw-notch-approve": {
    "PreToolUse": [
      {
        "matcher": "run_command",
        "hooks": [
          {
            "type": "command",
            "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<tên>/.claude/puw-notch-approve.ps1 -App Antigravity",
            "timeout": 60
          }
        ]
      }
    ]
  }
}
```

- Lệnh chạy trong sandbox được cho qua ngay; chỉ lệnh cần thoát sandbox (`BypassSandbox: true`) mới bật banner **Antigravity** trên notch.
- Notch không chạy, đang mở bảng hoặc quá 20 giây chưa bấm thì hook trả `{"decision":"ask"}` để Antigravity hỏi lại như bình thường.

## Ủng hộ

Nếu PUW Notch có ích, mời tôi một ly cà phê ☕ [paypal.me/erikpuw](https://paypal.me/erikpuw)
