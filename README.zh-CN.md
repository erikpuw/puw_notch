<p align="center">
  <img src="assets/puw_1024.png" width="96" alt="PUW Notch 图标">
</p>

<h1 align="center">PUW Notch</h1>

<p align="center"><b>Windows 上的灵动岛风格刘海。</b></p>

<p align="center">
  音乐、任务、通知、天气、日历，还有一个小机器人，都收在屏幕上边缘。<br>
  免费开源，用 Rust 编写。
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.vi.md">Tiếng Việt</a> · <b>简体中文</b> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.ru.md">Русский</a> · <a href="README.fr.md">Français</a> · <a href="https://github.com/erikpuw/puw_notch/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puw_notch?label=%E6%9C%80%E6%96%B0%E7%89%88" alt="最新版" valign="middle"></a></p>

<p align="center"><img src="assets/readme/tour.gif" width="100%" alt="两个桌面并排，左边开启毛玻璃，右边关闭：鼠标移上去后刘海展开，依次显示十个页面"></p>

<p align="center"><sub>同一个刘海，两种外观：左边是毛玻璃（默认），右边是纯黑。在 设置 > 外观 中切换。</sub></p>

> 请只从本仓库（[github.com/erikpuw/puw_notch](https://github.com/erikpuw/puw_notch)）的 [Releases](https://github.com/erikpuw/puw_notch/releases) 下载 PUW Notch。其他网站的版本可能被改动过。

[安装](#安装) · [玻璃效果](#玻璃效果) · [功能](#功能) · [十个页面](#十个页面) · [内存和 CPU](#内存和-cpu) · [连接 AI 应用（可选）](#连接-ai-应用可选) · [构建](#构建)

## 安装

从[最新版](https://github.com/erikpuw/puw_notch/releases/latest)下载 `puw-notch-setup-*-x64.exe`（约 1.2 MB）并运行。如果 PUW Notch 正在运行，请先右键点击托盘图标，选择“退出”。

<details>
<summary>首次运行时 Windows 弹出警告？</summary>

应用还没有代码签名，运行前 Windows 可能会要求确认：

- SmartScreen（“Windows 已保护你的电脑”）：点击“更多信息”，再点“仍要运行”。
- 文件被标记为来自网络：右键点击文件，打开“属性”，勾选“解除锁定”，然后点“确定”。
- 智能应用控制（Windows 11 提示应用已被阻止）：Windows 不允许为单个应用设置例外，所以只有关闭智能应用控制后 PUW Notch 才能运行（设置 > 隐私和安全性 > Windows 安全中心 > 应用和浏览器控制 > 智能应用控制设置）。关闭它会降低整台电脑的防护，请考虑清楚再改。自己编译的版本同样没有签名，也可能被阻止。

</details>

## 玻璃效果

透过刘海可以看到桌面。毛玻璃会模糊背后的内容，Liquid Glass 还会像透镜一样让边缘的背景弯折。

<p align="center"><img src="assets/readme/glass.gif" width="100%" alt="刘海一角的特写：背后的图形在左边的毛玻璃下变得柔和，在右边 Liquid Glass 的边缘弯折"></p>

在 设置 > 外观 中选择样式。毛玻璃默认开启，有三种色调（跟随系统、浅色、深色）。另有“平面玻璃”，保留模糊但没有亮边。

<table>
<tr>
<td width="50%" valign="top"><img src="assets/readme/look-raised.png" alt="立体玻璃的一角，带细亮边"><br><b>立体玻璃（默认）</b><br>毛玻璃，边缘有一圈细亮边。</td>
<td width="50%" valign="top"><img src="assets/readme/look-black.png" alt="关闭玻璃后纯黑刘海的一角"><br><b>纯黑</b><br>关闭玻璃，无论什么壁纸，面板都是黑色。</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/look-liquid-glass.png" alt="Liquid Glass 的一角，边缘背后的内容被弯折"><br><b>Liquid Glass</b><br>边缘会让背后的内容弯折。部分录屏软件录不到这个效果。</td>
<td width="50%" valign="top"><img src="assets/readme/look-pill.png" alt="悬浮在上边缘下方的胶囊一角"><br><b>胶囊样式</b><br>悬浮在屏幕上边缘下方，四角都是圆角，有无玻璃都可以。默认仍是“刘海”样式。</td>
</tr>
</table>

## 功能

左列开启玻璃，右列关闭玻璃，功能完全一样。

<table>
<tr><th>开启玻璃（默认）</th><th>关闭玻璃</th></tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/banners.gif" alt="消息、蓝牙设备和 Wi-Fi 的横幅"><br><b>横幅</b><br>显示 Windows 通知、音量、亮度、麦克风、大写/数字锁定、电池、USB、Wi-Fi、蓝牙和飞行模式。多条提醒会排队，逐条出现。</td>
<td width="50%" valign="top"><img src="assets/readme/approve.gif" alt="点击“允许”回应批准请求"><br><b>在刘海上审批</b><br>Claude、Codex 和 Antigravity 请求权限时，直接点“允许”或“拒绝”。需要先做<a href="#连接-ai-应用可选">一次设置</a>。</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/bubble.gif" alt="气泡依次显示专注剩余分钟、水滴和行走的小人"><br><b>气泡</b><br>从刘海旁边分出来，显示专注剩余分钟、喝水提醒或起身提醒。点击即可跳到对应页面。</td>
<td width="50%" valign="top"><img src="assets/readme/live-tasks.gif" alt="下载进度填满气泡里的圆环，然后横幅提示完成"><br><b>实时活动</b><br>跟踪文件复制、下载和构建。默认关闭，请看<a href="#实时活动">如何开启</a>。</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/localsend.gif" alt="把图片拖到刘海上发送到手机"><br><b>LocalSend</b><br>把文件拖到刘海上，选择同一 Wi-Fi 下的手机或电脑即可发送。配合 <a href="https://localsend.org">LocalSend</a> 使用。</td>
<td width="50%" valign="top"><img src="assets/readme/robot.gif" alt="机器人四处张望，歪歪头，然后露出开心的表情"><br><b>机器人</b><br>空闲 30 秒且没有播放音乐时，机器人的脸会代替时钟。充满电时开心，电量低时难过。</td>
</tr>
</table>

其他细节：

- 挡住下方文字时刘海会缩小，全屏玩游戏或看视频时自动隐藏。
- 左键点击托盘图标打开设置，右键弹出菜单：设置、关于、退出。设置的改动立即生效并自动保存。
- 界面支持越南语、英语、简体中文、日语、韩语、泰语、西班牙语、葡萄牙语、德语、俄语和法语，在 设置 > 系统 > 语言 中选择。安装程序也有这十一种语言，在右上角的菜单里选。本页图片使用英文界面。
- 开启“随 Windows 启动”时，会请求一次管理员权限。

## 十个页面

用 ‹ › 切换页面，或把鼠标移到圆点上再选图标。在设置中隐藏的页面会完全停止运行。

<p align="center"><img src="assets/readme/pages.png" width="100%" alt="十个页面，五个开启玻璃，五个关闭：音乐、备忘、任务、专注、通知、健康、天气、日历、额度、LocalSend"></p>

| 页面 | 功能 |
|---|---|
| 音乐 | 封面、同步歌词、播放控制和进度条，支持 Windows 媒体、iTunes 和 foobar2000。背景随封面颜色变化。 |
| 备忘 | 备忘和约会放在一个列表里（例如“开会 20:00”或“看牙 10/28 14:30”）。过期项目变红，点击 ⚙ 设置提醒。 |
| 任务 | 每周、每月或每季度重复的事，附一周日期条。到期时屏幕中央弹出卡片，可以标记完成或稍后提醒。 |
| 专注 | 一条进度条显示整个番茄钟（4 轮，每轮 25 分钟，加休息）。计时期间气泡显示剩余分钟。 |
| 通知 | 列出最近约 30 条 Windows 通知，点击可打开对应应用。“全部清除”只在刘海里隐藏它们。 |
| 健康 | 喝水和起身提醒会出现在气泡里。点圆形按钮记录，点 ⚙ 修改间隔。 |
| 天气 | 输入一次城市，就能看到温度、五个时段的预报曲线、湿度、风速（°C \| °F）以及太阳或月亮的轨迹。 |
| 日历 | 月历从周一开始，在使用农历的地区可以切换公历 \| 农历。 |
| 额度 | 显示 Claude、Codex 和 Antigravity 的 5 小时和每周用量上限（只显示已安装的应用），到 80% 和 95% 时提醒。 |
| LocalSend | 通过 [LocalSend](https://localsend.org) 与同一 Wi-Fi 下的附近设备收发照片、文件或文字。打开这个页面之前不会接收。 |

“额度”页面只读取电脑上的本地数据，不会通过网络发送任何内容。

## 内存和 CPU

| 状态 | 内存 | CPU |
|---|---|---|
| 刘海空闲 | 7.3 MB | 0% |
| 播放音乐，刘海收起 | 14.5 MB | 0.4% |
| 打开音乐页面，带极光背景 | 21.6 MB | 0.5% |

在一台电脑上用任务管理器测得，实际数值因电脑而异。

<details>
<summary>任务管理器截图</summary>

![空闲](assets/screenshots/task-manager.png)<br>
![播放音乐](assets/screenshots/task-manager-music-pill.png)<br>
![打开音乐页面](assets/screenshots/task-manager-music-page.png)

</details>

## 实时活动

在 设置 > 功能 > 实时活动 中开启（默认关闭）。任务进行时，气泡显示进度圆环，完成后会提示：

- 资源管理器：显示复制、移动、删除和解压的百分比。
- 下载：关注 Windows 的“下载”文件夹以及 Edge、Chrome 和 Brave。点击完成横幅可打开文件夹。
- 构建：跟踪终端里的构建，结束时提示成功或失败。

## 连接 AI 应用（可选）

打开 设置 > 功能 > 连接 AI 应用，开启 Claude Code / Desktop、Codex 或 Antigravity 的开关。

- 添加 hook 之前会先备份你现有的配置，关闭开关时只删除它自己添加的内容。
- 使用 Codex 时，开启开关后打开 Codex，运行一次 `/hooks` 以信任它。
- 三个应用的用量上限会自动读取，无需额外设置。
- 批准横幅会用简单的文字说明应用想做什么（运行命令、编辑或读取文件、打开网页、调用工具）。如果没有及时回应，或刘海已关闭，应用会改在自己的窗口里询问。

<details>
<summary>手动设置（进阶）</summary>

把 `tools/` 里的 `puw-notch-approve.ps1`（在终端使用 Claude Code 时还需要 `puw-notch-statusline.ps1`）复制到 `~/.claude/`，然后修改对应的配置文件（把 `<name>` 换成你的 Windows 用户名）：

- Claude (`~/.claude/settings.json`):
```json
"statusLine": { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-statusline.ps1" },
"hooks": {
  "PermissionRequest": [
    { "matcher": "*", "hooks": [ { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-approve.ps1", "timeout": 60 } ] }
  ]
}
```
- Codex (`~/.codex/hooks.json`)：传入 `-App Codex`。
- Antigravity (`~/.gemini/config/hooks.json`)：添加 `PreToolUse`，设置 `matcher: "run_command"` 和 `-App Antigravity`。

</details>

## 构建

```bash
cargo build --release
target/release/puw_notch.exe

# 构建安装程序到 dist/
powershell -ExecutionPolicy Bypass -File tools/build-dist.ps1
# -> dist/puw-notch-setup-v<ver>-x64.exe
```

用 `cargo test` 运行测试。设置保存在 `%APPDATA%\PuwNotch\`，`notch.log` 也在那里。

通知来自 Windows 通知中心，所以 Windows 通知需要保持开启。如果不想看到角落的弹窗，请在 Windows 的 设置 > 系统 > 通知 中打开“勿扰”，刘海仍会显示通知。

## 致谢

天气数据来自 [Open-Meteo](https://open-meteo.com)（CC BY 4.0）和 [wttr.in](https://wttr.in)。天气和电池图标来自 [Lucide](https://lucide.dev)（ISC），横幅图标来自 [Tabler Icons](https://tabler.io/icons)（MIT）。PUW Notch 以 [MIT 许可证](LICENSE)发布。

本页图片由应用的真实布局渲染，内容为示例数据。

## 贡献者

感谢所有为 PUW Notch 做出贡献的朋友。

<a href="https://github.com/erikpuw/puw_notch/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=erikpuw/puw_notch" alt="Contributors" />
</a>

## 支持

如果 PUW Notch 对你有用，可以在 [paypal.me/erikpuw](https://paypal.me/erikpuw) 请我喝杯咖啡。
