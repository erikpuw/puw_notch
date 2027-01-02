<p align="center">
  <img src="assets/puw_1024.png" width="96" alt="Biểu tượng PUW Notch">
</p>

<h1 align="center">PUW Notch</h1>

<p align="center"><b>Chiếc notch kiểu Dynamic Island cho Windows.</b></p>

<p align="center">
  Nhạc, việc cần làm, thông báo, thời tiết, lịch và một chú robot nhỏ nằm gọn ở mép trên màn hình.<br>
  Miễn phí, mã nguồn mở, viết bằng Rust.
</p>

<p align="center"><a href="README.md">English</a> · <b>Tiếng Việt</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.ru.md">Русский</a> · <a href="README.fr.md">Français</a> · <a href="https://github.com/erikpuw/puw_notch/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puw_notch?label=B%E1%BA%A3n%20m%E1%BB%9Bi%20nh%E1%BA%A5t" alt="Bản mới nhất" valign="middle"></a></p>

<p align="center"><img src="assets/readme/tour.gif" width="100%" alt="Hai màn hình cạnh nhau, bên trái bật kính mờ, bên phải tắt: notch mở khi rê chuột rồi đi qua mười trang"></p>

<p align="center"><sub>Cùng một notch nhưng có hai kiểu giao diện: bên trái bật kính mờ (mặc định), bên phải tắt kính. Bạn đổi trong Cài đặt > Giao diện.</sub></p>

> Chỉ tải PUW Notch từ kho chính thức tại [github.com/erikpuw/puw_notch](https://github.com/erikpuw/puw_notch), mục [Releases](https://github.com/erikpuw/puw_notch/releases). Các bản tải từ nguồn khác có thể đã bị chỉnh sửa.

[Cài đặt](#cài-đặt) · [Hiệu ứng kính](#hiệu-ứng-kính) · [Làm được gì](#làm-được-gì) · [Mười trang](#mười-trang) · [RAM và CPU](#ram-và-cpu) · [Kết nối app AI](#kết-nối-app-ai-tùy-chọn) · [Build](#build)

Ảnh minh họa trên trang này dùng giao diện tiếng Anh. App có tiếng Việt, Anh, Trung (giản thể), Nhật, Hàn, Thái, Tây Ban Nha, Bồ Đào Nha, Đức, Nga và Pháp, đổi ở Cài đặt > Hệ thống > Ngôn ngữ. Bộ cài cũng có đủ mười một ngôn ngữ, chọn ở góc trên bên phải.

## Cài đặt

Tải bộ cài `puw-notch-setup-*-x64.exe` (~1,2 MB) từ [bản mới nhất](https://github.com/erikpuw/puw_notch/releases/latest) rồi chạy. Nếu PUW Notch đang mở, hãy tắt trước bằng cách chuột phải vào biểu tượng ở khay hệ thống và chọn Thoát.

<details>
<summary>Windows hiện cảnh báo khi mở lần đầu?</summary>

App chưa có chữ ký số nên Windows có thể hỏi xác nhận trước khi chạy:

- SmartScreen ("Windows protected your PC"): bấm More info rồi chọn Run anyway.
- File tải từ mạng bị khóa: chuột phải vào file, mở Properties, tích Unblock rồi bấm OK.
- Smart App Control (Windows 11 báo "App blocked"): tính năng này không cho tạo ngoại lệ cho từng app, nên PUW Notch chỉ chạy khi bạn tắt nó đi (Settings > Privacy & security > Windows Security > App & browser control > Smart App Control settings). Tắt đi sẽ giảm mức bảo vệ chung của máy, bạn tự cân nhắc trước khi đổi. Bản tự build từ mã nguồn cũng chưa có chữ ký số nên vẫn có thể gặp cảnh báo tương tự.

</details>

## Hiệu ứng kính

Notch cho hình nền phía sau xuyên qua. Kính mờ làm nhòe phần nền bên dưới, còn Liquid Glass bẻ cong hình ảnh ở phần mép giống như một thấu kính.

<p align="center"><img src="assets/readme/glass.gif" width="100%" alt="Cận cảnh góc notch: hình chạy phía sau nhòe đi dưới kính mờ ở bên trái và bị bẻ cong ở mép Liquid Glass bên phải"></p>

Bạn chọn kiểu kính trong Cài đặt > Giao diện. Kính mờ bật sẵn với ba tông màu (Theo Windows, Sáng hoặc Tối). Ngoài ra còn có kiểu Kính phẳng giữ lại lớp mờ nhưng bỏ phần viền sáng.

<table>
<tr>
<td width="50%" valign="top"><img src="assets/readme/look-raised.png" alt="Góc kính nổi với viền sáng mảnh"><br><b>Kính nổi (mặc định)</b><br>Kính mờ kèm viền sáng mảnh dọc theo mép.</td>
<td width="50%" valign="top"><img src="assets/readme/look-black.png" alt="Góc notch đen đặc khi tắt kính"><br><b>Đen đặc</b><br>Tắt hiệu ứng kính. Bảng luôn giữ nền đen trên mọi hình nền.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/look-liquid-glass.png" alt="Góc Liquid Glass bẻ cong hình phía sau"><br><b>Liquid Glass</b><br>Mép kính bẻ cong phần hình ảnh phía sau. Một số phần mềm quay màn hình không ghi lại được hiệu ứng này.</td>
<td width="50%" valign="top"><img src="assets/readme/look-pill.png" alt="Góc viên thuốc nổi cách mép trên"><br><b>Kiểu viên thuốc</b><br>Nổi tách khỏi mép trên và bo tròn bốn góc, dùng được cả khi bật lẫn tắt kính. Mặc định vẫn là kiểu tai thỏ.</td>
</tr>
</table>

## Làm được gì

Cột trái bật kính, cột phải tắt kính. Mọi tính năng hoạt động giống nhau ở cả hai kiểu.

<table>
<tr><th>Bật kính (mặc định)</th><th>Tắt kính</th></tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/banners.gif" alt="Banner tin nhắn, thiết bị Bluetooth và Wi-Fi"><br><b>Banner</b><br>Hiện thông báo Windows, âm lượng, độ sáng, mic, Caps/Num Lock, pin, USB, Wi-Fi, Bluetooth và chế độ máy bay. Nếu nhiều thông báo đến cùng lúc, chúng sẽ hiện lần lượt.</td>
<td width="50%" valign="top"><img src="assets/readme/approve.gif" alt="Một yêu cầu được trả lời bằng nút Allow"><br><b>Duyệt trên notch</b><br>Hiện yêu cầu cấp quyền từ Claude, Codex và Antigravity để bấm Đồng ý hoặc Không ngay trên notch. Cần <a href="#kết-nối-app-ai-tùy-chọn">thiết lập một lần</a>.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/bubble.gif" alt="Bong bóng hiện số phút tập trung, giọt nước, rồi người đi bộ"><br><b>Bong bóng</b><br>Tách ra bên cạnh notch để báo số phút Tập trung còn lại, nhắc uống nước hoặc nhắc đứng dậy. Bấm vào bong bóng để mở thẳng trang tương ứng.</td>
<td width="50%" valign="top"><img src="assets/readme/live-tasks.gif" alt="Vòng tiến độ tải file đầy dần, rồi banner báo tải xong"><br><b>Tác vụ trực tiếp</b><br>Theo dõi tiến độ sao chép, tải file và build. Tính năng này tắt sẵn, xem <a href="#tác-vụ-nền-trực-tiếp">cách bật</a>.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/localsend.gif" alt="Một tấm ảnh được thả vào notch và gửi sang điện thoại"><br><b>LocalSend</b><br>Kéo thả file vào notch rồi chọn điện thoại hoặc máy tính cùng Wi-Fi để gửi. Tương thích với <a href="https://localsend.org">LocalSend</a>.</td>
<td width="50%" valign="top"><img src="assets/readme/robot.gif" alt="Robot nhìn quanh, nghiêng đầu rồi vui mừng"><br><b>Robot</b><br>Sau 30 giây không thao tác và không phát nhạc, mặt robot sẽ thay cho đồng hồ. Robot vui khi pin đầy và buồn lúc pin yếu.</td>
</tr>
</table>

Một vài điểm khác:

- Notch tự thu nhỏ khi che chữ bên dưới và tự ẩn khi bạn chơi game hay xem phim toàn màn hình.
- Bấm chuột trái vào biểu tượng ở khay hệ thống để mở Cài đặt. Chuột phải thì có menu Cài đặt, Giới thiệu và Thoát. Mọi thay đổi trong cửa sổ cài đặt có hiệu lực ngay và được lưu tự động.
- Bật Khởi động cùng Windows chỉ cần cấp quyền quản trị một lần.

## Mười trang

Chuyển trang bằng ‹ › hoặc rê chuột vào hàng chấm trang rồi chọn biểu tượng. Trang nào bị ẩn trong Cài đặt sẽ ngừng chạy hẳn.

<p align="center"><img src="assets/readme/pages.png" width="100%" alt="Mười trang, năm trang bật kính và năm trang tắt kính: Nhạc, Ghi chú, Task, Tập trung, Thông báo, Sức khỏe, Thời tiết, Lịch, Giới hạn, LocalSend"></p>

| Trang | Làm gì |
|---|---|
| Nhạc | Ảnh bìa, lời bài hát đồng bộ, nút điều khiển và thanh kéo tua cho Windows, iTunes và foobar2000. Màu nền đổi theo ảnh bìa. |
| Ghi chú | Gom ghi chú và lịch hẹn vào một danh sách (ví dụ "Họp 20:00", "Khám răng 28/10 14:30"). Việc quá giờ sẽ tô đỏ; bấm ⚙ để hẹn nhắc trước. |
| Task | Theo dõi việc lặp theo tuần, tháng hoặc quý kèm thanh lịch tuần. Đến hạn sẽ hiện thẻ nhắc giữa màn hình để đánh dấu Đã làm hoặc Nhắc lại sau. |
| Tập trung | Chu kỳ Pomodoro 4 vòng 25 phút kèm nghỉ ngắn và nghỉ dài trên một thanh. Trong lúc đếm, bong bóng hiển thị số phút còn lại. |
| Thông báo | Lưu khoảng 30 thông báo Windows gần nhất, bấm vào để mở app tương ứng. Nút "Xóa hết" chỉ ẩn danh sách trong notch. |
| Sức khỏe | Nhắc uống nước và đứng dậy qua bong bóng, bấm nút tròn để ghi nhận và chỉnh lịch nhắc ở biểu tượng ⚙. |
| Thời tiết | Nhập tên thành phố một lần để xem nhiệt độ, biểu đồ dự báo 5 mốc giờ tới, độ ẩm, gió (°C \| °F) và đường đi mặt trời hoặc mặt trăng. |
| Lịch | Lịch tháng bắt đầu từ thứ Hai, có nút chuyển Dương \| Âm ở những vùng dùng âm lịch như Việt Nam. |
| Giới hạn | Xem hạn mức 5 giờ và theo tuần của Claude, Codex và Antigravity (chỉ hiện app có cài trên máy), cảnh báo khi chạm 80% và 95%. |
| LocalSend | Gửi và nhận ảnh, tệp hoặc chữ với điện thoại và máy tính cùng Wi-Fi qua [LocalSend](https://localsend.org). Chế độ nhận chỉ bật khi bạn mở trang này để tránh bị gửi nhầm. |

Trang Giới hạn chỉ đọc dữ liệu ngay trên máy, không gửi thông tin ra ngoài.

## RAM và CPU

| Trạng thái | RAM | CPU |
|---|---|---|
| Notch đang nghỉ | 7,3 MB | 0% |
| Phát nhạc, thu gọn | 14,5 MB | 0,4% |
| Mở trang Nhạc, có aurora | 21,6 MB | 0,5% |

Số liệu đo từ Task Manager trên một máy thực tế và sẽ thay đổi tùy cấu hình.

<details>
<summary>Ảnh chụp Task Manager</summary>

![Đang nghỉ](assets/screenshots/task-manager.png)<br>
![Phát nhạc](assets/screenshots/task-manager-music-pill.png)<br>
![Mở trang Nhạc](assets/screenshots/task-manager-music-page.png)

</details>

## Tác vụ nền trực tiếp

Bật ở Cài đặt > Tính năng > Tác vụ nền trực tiếp (mặc định tắt). Khi có tác vụ chạy, bong bóng bên cạnh hiện vòng tiến độ và báo kết quả lúc xong:

- Explorer: hiện phần trăm khi sao chép, di chuyển, xóa hoặc giải nén file.
- Tải file: theo dõi thư mục Downloads của Windows cùng Edge, Chrome và Brave. Tải xong bấm vào banner để mở thư mục.
- Build: theo dõi các lệnh build chạy trong terminal và báo thành công hay lỗi khi kết thúc.

## Kết nối app AI (tùy chọn)

Mở Cài đặt > Tính năng > Kết nối với app AI rồi bật công tắc cho Claude Code / Desktop, Codex hoặc Antigravity.

- Notch tự sao lưu cấu hình cũ trước khi thêm kết nối; khi tắt công tắc, app chỉ gỡ đúng phần đã thêm.
- Với Codex, sau khi bật công tắc bạn mở Codex và gõ `/hooks` một lần để xác nhận tin cậy.
- Hạn mức sử dụng của cả 3 app được đọc tự động, không cần thiết lập thêm.
- Khi app xin quyền chạy lệnh, sửa hoặc đọc tệp hay gọi công cụ, banner sẽ tóm tắt rõ việc cần duyệt. Nếu bạn không bấm kịp hoặc notch đang đóng, app vẫn hỏi lại trong cửa sổ như bình thường.

<details>
<summary>Thiết lập thủ công (dành cho người dùng nâng cao)</summary>

Chép `puw-notch-approve.ps1` (và `puw-notch-statusline.ps1` nếu dùng Claude Code ở terminal) từ `tools/` vào `~/.claude/`, rồi thêm vào file cấu hình tương ứng (thay `<tên>` bằng tên người dùng Windows):

- Claude (`~/.claude/settings.json`):
```json
"statusLine": { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<tên>/.claude/puw-notch-statusline.ps1" },
"hooks": {
  "PermissionRequest": [
    { "matcher": "*", "hooks": [ { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<tên>/.claude/puw-notch-approve.ps1", "timeout": 60 } ] }
  ]
}
```
- Codex (`~/.codex/hooks.json`): dùng `-App Codex`.
- Antigravity (`~/.gemini/config/hooks.json`): gắn `PreToolUse` với `matcher: "run_command"` và `-App Antigravity`.

</details>

## Build

```bash
cargo build --release
target/release/puw_notch.exe

# Tạo bản cài đặt vào thư mục dist/
powershell -ExecutionPolicy Bypass -File tools/build-dist.ps1
# -> dist/puw-notch-setup-v<ver>-x64.exe
```

Chạy kiểm thử bằng `cargo test`. File cài đặt lưu ở `%APPDATA%\PuwNotch\`, kèm file nhật ký `notch.log` cùng thư mục.

Thông báo được lấy từ trung tâm thông báo Windows, nên bạn cần giữ thông báo Windows ở trạng thái bật. Nếu không muốn hiện banner mặc định ở góc phải màn hình, hãy bật Không làm phiền trong Cài đặt > Hệ thống > Thông báo; notch vẫn hiển thị bình thường.

## Ghi công

Dữ liệu thời tiết lấy từ [Open-Meteo](https://open-meteo.com) (CC BY 4.0) và [wttr.in](https://wttr.in). Bộ icon thời tiết và pin dùng từ [Lucide](https://lucide.dev) (ISC), icon banner từ [Tabler Icons](https://tabler.io/icons) (MIT). PUW Notch phát hành theo [giấy phép MIT](LICENSE).

Các hình ảnh trên trang này được dựng từ đúng bố cục của app với dữ liệu mẫu.

## Đóng góp

Cảm ơn tất cả mọi người đã góp sức cho PUW Notch.

<a href="https://github.com/erikpuw/puw_notch/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=erikpuw/puw_notch" alt="Contributors" />
</a>

## Ủng hộ

Nếu PUW Notch giúp ích cho bạn, có thể mời mình một ly cà phê tại [paypal.me/erikpuw](https://paypal.me/erikpuw).
