<p align="center">
  <img src="assets/puw_1024.png" width="112" alt="Biểu tượng PUW Notch">
</p>

<h1 align="center">PUW Notch</h1>

<p align="center"><b>Chiếc notch sống ngay trên Windows của bạn.</b></p>

<p align="center">
  Nhạc, việc, thông báo, thời tiết, lịch và một chú robot nhỏ, gói gọn ở mép trên màn hình theo kiểu Dynamic Island.<br>
  Viết bằng Rust, gọn nhẹ (~1,4 MB), tải về là chạy ngay.
</p>

<p align="center"><b>Tiếng Việt</b> · <a href="README.en.md">English</a> · <a href="https://github.com/erikpuw/puw_notch/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puw_notch?label=B%E1%BA%A3n%20m%E1%BB%9Bi%20nh%E1%BA%A5t" alt="Bản mới nhất" valign="middle"></a></p>

> **Chỉ tải từ nguồn của tác giả.** PUW Notch chỉ phát hành tại [github.com/erikpuw/puw_notch](https://github.com/erikpuw/puw_notch). Các bản tải từ nơi khác có thể đã bị chỉnh sửa; hãy chỉ dùng file ở mục [Releases](https://github.com/erikpuw/puw_notch/releases) của kho này.

## Tính năng

| Tính năng | Làm gì |
|---|---|
| **Notch** | Giờ, vòng pin và sóng nhạc. Rê chuột để mở bảng. Hai kiểu dáng: tai thỏ hoặc viên thuốc nổi. |
| **Bong bóng** | Khi đang Tập trung, có tác vụ nền hoặc tới giờ nhắc, một bong bóng tròn tách ra bên phải để mở nhanh trang tương ứng. |
| **Tự né** | Thu nhỏ khi đè lên chữ bên dưới và tự ẩn khi chơi game hay xem phim toàn màn hình. |
| **Banner** | Thông báo Windows, âm lượng, độ sáng, mic, Caps/Num Lock, pin, USB, Wi-Fi, Bluetooth, máy bay. Nhiều thông báo đến cùng lúc sẽ hiện lần lượt. |
| **Banner mạng** | Theo dõi từng bước khi bật Wi-Fi, tắt chế độ máy bay (kết nối mạng, VPN, Bluetooth) và tích xanh khi xong. |
| **Tác vụ trực tiếp** | Hiện tiến độ sao chép, tải file và build ngay trong bong bóng, xong báo kết quả. Mặc định tắt, [chi tiết](#tác-vụ-nền-trực-tiếp). |
| **Duyệt trên notch** | Yêu cầu của Claude, Codex và Antigravity hiện thành banner rõ việc cần làm, bấm **Đồng ý** / **Không**. [Cách kết nối](#kết-nối-app-ai-tuỳ-chọn). |
| **Robot** | Sau 30 giây không đụng máy, mặt robot thay đồng hồ: mừng khi pin đầy, buồn khi pin yếu. Bật/tắt trong Cài đặt. |
| **Nhẹ** | Khi nghỉ tốn khoảng 7 MB RAM và 0% CPU ([ảnh Task Manager](#nhẹ-và-menu-tray)). |
| **Tray** | Chuột phải biểu tượng khay hệ thống để mở **Cài đặt…**, **Giới thiệu** hoặc **Thoát**. |

Trang đã ẩn trong Cài đặt thì ngừng hẳn.

**Khởi động cùng Windows** chỉ cần cấp quyền quản trị một lần khi bật; bỏ chọn là tắt.

**10 trang**, chuyển bằng ‹ › hoặc rê chuột vào chấm trang để chọn nhanh.

| Trang | Làm gì |
|---|---|
| **Nhạc** | Ảnh bìa, lời bài hát đồng bộ, điều khiển phát và kéo tua (Windows, iTunes, foobar2000). Nền đổi theo màu bìa. |
| **Ghi chú** | Ghi chú và lịch hẹn trong một danh sách (ví dụ "Họp 20:00", "Khám răng 28/10 14:30"). Quá giờ tô đỏ; bấm ⚙ để chọn nhắc trước. |
| **Task** | Việc lặp theo tuần, tháng hoặc quý kèm lịch tuần. Tới hạn sẽ hiện thẻ nhắc giữa màn hình để đánh dấu **Đã làm** hoặc **Nhắc lại sau**. |
| **Tập trung** | Pomodoro 4 vòng 25 phút kèm nghỉ ngắn/dài trên một thanh. Bong bóng hiện số phút còn lại khi đang đếm. |
| **Thông báo** | Xem ~30 thông báo Windows gần nhất, bấm để mở app. "Xóa hết" chỉ ẩn trong notch. |
| **Sức khỏe** | Nhắc uống nước và đứng dậy bằng bong bóng, bấm nút tròn để ghi nhận, chỉnh giờ ở ⚙. |
| **Thời tiết** | Nhập tên thành phố để xem nhiệt độ, dự báo 5 mốc giờ tới, độ ẩm, gió (°C \| °F) và đường đi mặt trời/trăng. |
| **Lịch** | Lịch tháng (tuần từ thứ Hai), hỗ trợ nút **Dương \| Âm** ở các vùng có dùng âm lịch (như Việt Nam). |
| **Giới hạn** | Hạn mức 5 giờ và theo tuần của Claude, Codex, Antigravity (chỉ hiện app có trên máy). Cảnh báo khi qua 80% và 95%. |
| **LocalSend** | Gửi/nhận ảnh, tệp hoặc chữ với điện thoại và máy tính cùng Wi-Fi qua [LocalSend](https://localsend.org). Chỉ mở nhận khi vào trang này để tránh gửi nhầm. |

Trang Giới hạn chỉ đọc dữ liệu ngay trên máy, không gửi đi đâu.

Ghi công: dữ liệu thời tiết [Open-Meteo](https://open-meteo.com) (CC BY 4.0) và [wttr.in](https://wttr.in), icon thời tiết và pin [Lucide](https://lucide.dev) (ISC), icon banner [Tabler Icons](https://tabler.io/icons) (MIT).

## Tác vụ nền trực tiếp

Bật ở **Cài đặt → Tính năng → Tác vụ nền trực tiếp** (mặc định tắt). Khi có việc chạy, bong bóng bên cạnh hiện vòng tiến độ và báo kết quả khi xong:

- **Explorer:** sao chép, di chuyển, xóa và giải nén kèm phần trăm.
- **Tải file:** theo dõi thư mục Downloads của Windows, Edge, Chrome, Brave; xong bấm vào banner để mở thư mục.
- **Build:** theo dõi các lệnh build chạy từ terminal và báo thành công hay lỗi khi kết thúc.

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

**Kính mờ cho trang** (Cài đặt → Giao diện): chọn giữa **Kính nổi** (có viền sáng), **Kính phẳng** (chỉ làm mờ nền) và **Liquid Glass**, cùng 3 tông màu (**Theo Windows**, **Sáng** hoặc **Tối**).

| Tai thỏ | Viên thuốc |
|---|---|
| ![](assets/screenshots/glass-ears.png) | ![](assets/screenshots/glass-pill.png) |

**Liquid Glass**: mép kính bẻ cong hình nền phía sau như thủy tinh thật, chữ và icon tự đổi sáng/tối theo màu nền để luôn dễ đọc (một số phần mềm quay màn hình có thể không thu được hiệu ứng kính này).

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

Tải bộ cài `puw-notch-setup-*-x64.exe` (~1,1 MB) ở [Releases (bản mới nhất)](https://github.com/erikpuw/puw_notch/releases/latest) rồi chạy để cài. Nếu PUW Notch đang mở, hãy tắt trước (chuột phải biểu tượng ở khay hệ thống → **Thoát**).

Vì app chưa có chữ ký số, Windows có thể hỏi xác nhận khi mở lần đầu:

- **SmartScreen** ("Windows protected your PC"): bấm **More info** → **Run anyway**.
- **File tải từ mạng**: chuột phải vào file → **Properties** → tick **Unblock** → OK.
- **Smart App Control** (Windows 11 báo "App blocked"): tắt ở Settings → Privacy & security → Windows Security → App & browser control → Smart App Control settings → **Off** (hoặc tự build từ mã nguồn).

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

## Kết nối app AI (tuỳ chọn)

Mở **Cài đặt → Tính năng → Kết nối với app AI** rồi bật công tắc cho **Claude Code / Desktop**, **Codex** hoặc **Antigravity**.

- Notch tự sao lưu cấu hình cũ và tự thêm kết nối, tắt công tắc là gỡ sạch phần đã thêm.
- Với **Codex**, sau khi bật công tắc hãy mở Codex và gõ `/hooks` một lần để xác nhận tin cậy.
- Hạn mức sử dụng của cả 3 app được notch tự đọc, không cần bật thêm gì.
- Khi app xin quyền chạy lệnh, sửa/đọc tệp hay dùng công cụ, banner sẽ tóm tắt rõ việc cần duyệt. Nếu bạn không bấm kịp hoặc notch đang đóng, app vẫn hỏi lại trong cửa sổ như bình thường.

<details>
<summary>Thiết lập thủ công (dành cho người dùng nâng cao)</summary>

Chép `puw-notch-approve.ps1` (và `puw-notch-statusline.ps1` nếu dùng Claude Code ở terminal) từ `tools/` vào `~/.claude/`, rồi thêm vào file cấu hình tương ứng (thay `<tên>` bằng tên người dùng Windows):

- **Claude (`~/.claude/settings.json`):**
```json
"statusLine": { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<tên>/.claude/puw-notch-statusline.ps1" },
"hooks": {
  "PermissionRequest": [
    { "matcher": "*", "hooks": [ { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<tên>/.claude/puw-notch-approve.ps1", "timeout": 60 } ] }
  ]
}
```
- **Codex (`~/.codex/hooks.json`):** dùng `-App Codex`.
- **Antigravity (`~/.gemini/config/hooks.json`):** gắn `PreToolUse` với `matcher: "run_command"` và `-App Antigravity`.

</details>

## Ủng hộ

Nếu PUW Notch có ích, mời tôi một ly cà phê ☕ [paypal.me/erikpuw](https://paypal.me/erikpuw)
