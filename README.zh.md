<p align="center">
  <img src="assets/puw_1024.png" width="96" alt="PUW Notch icon">
</p>

<h1 align="center">PUW Notch</h1>

<p align="center"><b>Windows 上的动态岛风格刘海。</b></p>

<p align="center">
  音乐、任务、通知、天气、日历，还有一个趴在屏幕顶边的小机器人。<br>
  免费、开源，使用 Rust 编写。
</p>

<p align="center"><a href="https://github.com/erikpuw/puw_notch/releases/latest"><b>下载 Windows 版</b></a> · <a href="README.md">English</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="https://github.com/erikpuw/puw_notch/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puw_notch?label=Latest" alt="最新版本" valign="middle"></a></p>

<p align="center"><img src="assets/readme/tour.gif" width="100%" alt="两个桌面并排展示：左侧开启毛玻璃，右侧关闭；刘海在悬停时展开并依次展示它的十个页面"></p>

<p align="center"><sub>同一个刘海，两种外观：左侧为毛玻璃（默认），右侧为纯黑。可在 设置 > 外观 中切换。</sub></p>

> 请仅从本仓库（[github.com/erikpuw/puw_notch](https://github.com/erikpuw/puw_notch)）的 [Releases](https://github.com/erikpuw/puw_notch/releases) 页面下载 PUW Notch。其他网站上的副本可能已被修改。

[安装](#安装) · [玻璃效果](#玻璃效果) · [功能一览](#功能一览) · [十个页面](#十个页面) · [内存与 CPU](#内存与-cpu) · [连接 AI 应用](#连接-ai-应用可选) · [构建](#构建)

## 安装

从 [最新版本](https://github.com/erikpuw/puw_notch/releases/latest) 下载 `puw-notch-setup-*-x64.exe`（约 1.2 MB）并运行。如果 PUW Notch 已经在运行，请先右键托盘图标并选择「退出」将其关闭。

<details>
<summary>首次运行时 Windows 弹出警告？</summary>

该应用尚未进行代码签名，因此 Windows 在运行前可能会要求确认：

- SmartScreen（「Windows 已保护你的电脑」）：点击「更多信息」，然后选择「仍要运行」。
- 文件被标记为「来自网络」：右键文件 → 属性 → 勾选「解除锁定」→ 确定。
- Smart App Control（Windows 11 显示「应用已被阻止」）：Windows 在这里不支持按应用设置例外，所以只有在关闭 Smart App Control 时 PUW Notch 才能运行（设置 > 隐私和安全性 > Windows 安全中心 > 应用和浏览器控制 > Smart App Control 设置）。关闭它会降低整台电脑的防护，请权衡后再决定。你自己编译的版本同样没有签名，也可能被拦截。

</details>

## 玻璃效果

刘海可以让桌面透出来。毛玻璃会把后方的画面模糊，而液态玻璃还会像透镜一样沿边缘折射背景。

<p align="center"><img src="assets/readme/glass.gif" width="100%" alt="刘海边角特写：从后方经过的图形在左侧毛玻璃下变得柔和，在右侧液态玻璃边缘处发生弯折"></p>

在 设置 > 外观 中选择样式。毛玻璃默认开启，提供三种色调（跟随 Windows、浅色或深色）。还有一个「平面」选项，保留模糊但不加边缘。

<table>
<tr>
<td width="50%" valign="top"><img src="assets/readme/look-raised.png" alt="凸起毛玻璃的边角，带一圈细亮边"><br><b>凸起（默认）</b><br>毛玻璃，边缘有一圈细亮的描边。</td>
<td width="50%" valign="top"><img src="assets/readme/look-black.png" alt="纯黑刘海的边角，玻璃已关闭"><br><b>纯黑</b><br>关闭毛玻璃。无论什么壁纸，面板都保持黑色。</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/look-liquid-glass.png" alt="液态玻璃的边角，后方画面在边缘处弯折"><br><b>液态玻璃</b><br>边缘会折射其后方的任意内容。部分录屏软件无法录下这种效果。</td>
<td width="50%" valign="top"><img src="assets/readme/look-pill.png" alt="胶囊的边角，悬浮在屏幕顶边下方"><br><b>胶囊样式</b><br>悬浮在顶边下方，四角圆润，可开可关玻璃效果。耳朵样式仍是默认。</td>
</tr>
</table>

## 功能一览

左列为开启玻璃效果，右列为关闭。两者功能完全相同。

<table>
<tr><th>开启玻璃（默认）</th><th>关闭玻璃</th></tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/banners.gif" alt="消息、蓝牙设备和 Wi-Fi 的横幅"><br><b>横幅</b><br>显示 Windows 通知、音量、亮度、麦克风、Caps/Num Lock、电池、USB、Wi-Fi、蓝牙和飞行模式。多个提醒会排队依次出现。</td>
<td width="50%" valign="top"><img src="assets/readme/approve.gif" alt="点击「允许」回答的审批请求"><br><b>在刘海上审批</b><br>直接通过「允许」或「拒绝」处理 Claude、Codex 和 Antigravity 的权限请求。需要先做<a href="#连接-ai-应用可选">一次性设置</a>。</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/bubble.gif" alt="一个气泡先显示专注分钟数，再显示水滴，再显示行走小人"><br><b>气泡</b><br>从刘海旁分离出来，显示专注剩余分钟数、喝水提醒或起身提示。点击可直接跳到对应页面。</td>
<td width="50%" valign="top"><img src="assets/readme/live-tasks.gif" alt="下载进度填满气泡里的圆环，随后横幅提示已完成"><br><b>实时活动</b><br>跟踪文件复制、下载和构建。默认关闭，详见<a href="#实时活动">如何开启</a>。</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/localsend.gif" alt="一张图片被拖到刘海上并发送到手机"><br><b>LocalSend</b><br>把文件拖到刘海上，选择同一 Wi-Fi 下的手机或电脑发送。配合 <a href="https://localsend.org">LocalSend</a> 使用。</td>
<td width="50%" valign="top"><img src="assets/readme/robot.gif" alt="机器人四处张望、歪头，然后变得开心"><br><b>机器人</b><br>空闲 30 秒且没有在放音乐时，机器人脸会取代时钟。电量充足时它很开心，电量低时会难过。</td>
</tr>
</table>

其他细节：

- 刘海盖住下方文字时会自动缩小，全屏游戏和视频播放时会自动隐藏。
- 右键托盘图标可打开「设置」「关于」和「退出」。设置里的改动立即生效并自动保存。
- 开启「随 Windows 启动」时会请求一次管理员权限。

## 十个页面

用 ‹ › 切换页面，或把鼠标停在页面圆点上挑一个图标。在设置里隐藏的页面会完全停止运行。

<p align="center"><img src="assets/readme/pages.png" width="100%" alt="十个页面，五个开启玻璃、五个关闭玻璃：音乐、笔记、任务、专注、通知、健康、天气、日历、用量限额、LocalSend"></p>

| 页面 | 功能 |
|---|---|
| 音乐 | 支持 Windows 媒体、iTunes 和 foobar2000 的封面、同步歌词、播放控制和进度条。背景会跟随封面配色。 |
| 笔记 | 笔记和日程合在一个列表里（例如「20:00 打电话」或「10/28 14:30 看牙」）。逾期项会变红；点击 ⚙ 可设置提醒。 |
| 任务 | 按周、按月或按季度重复的琐事，配一条周视图。到期时会弹出居中的卡片，可标记「完成」或「稍后提醒」。 |
| 专注 | 一条进度条上的番茄钟循环（4 轮 25 分钟 + 休息）。计时期间气泡会显示剩余分钟数。 |
| 通知 | 列出最近约 30 条 Windows 通知；点击某条可打开对应应用。「全部清除」只会在刘海内隐藏它们。 |
| 健康 | 喝水与起身提醒会出现在气泡里。点击圆形按钮记录，或打开 ⚙ 修改间隔。 |
| 天气 | 输入一次城市即可看到温度、5 格预报曲线、湿度、风速（°C \| °F）以及太阳或月亮轨迹。 |
| 日历 | 以周一开头的月历网格，在使用农历的地区提供 公历 \| 农历 切换。 |
| 用量限额 | 显示 Claude、Codex 和 Antigravity 的 5 小时与每周用量限额（只显示已安装的应用），在 80% 和 95% 时提醒。 |
| LocalSend | 通过 [LocalSend](https://localsend.org) 与同一 Wi-Fi 下的附近设备互发照片、文件或文本。打开此页面之前，接收功能保持关闭。 |

用量限额页面只读取本机的本地数据，不会向网络发送任何内容。

## 内存与 CPU

| 状态 | 内存 | CPU |
|---|---|---|
| 刘海静止 | 7.3 MB | 0% |
| 播放音乐，胶囊收起 | 14.5 MB | 0.4% |
| 音乐页面打开，带极光效果 | 21.6 MB | 0.5% |

在一台电脑上通过任务管理器测得；实际数值因电脑而异。

<details>
<summary>任务管理器截图</summary>

![静止](assets/screenshots/task-manager.png)<br>
![播放音乐](assets/screenshots/task-manager-music-pill.png)<br>
![音乐页面打开](assets/screenshots/task-manager-music-page.png)

</details>

## 实时活动

在 设置 > 功能 > 实时活动 中开启（默认关闭）。任务运行期间气泡会显示进度环，并在完成时提示：

- 资源管理器：跟踪复制、移动、删除和解压，并显示百分比。
- 下载：监视 Windows 的「下载」文件夹以及 Edge、Chrome 和 Brave。点击完成横幅可打开该文件夹。
- 构建：跟踪终端构建，并在结束时报告成功或失败。

## 连接 AI 应用（可选）

打开 设置 > 功能 > 连接 AI 应用，然后为 Claude Code / Desktop、Codex 或 Antigravity 打开对应开关。

- 刘海在添加 hook 之前会先备份你现有的配置，关闭开关时只会移除它自己添加的内容。
- 对 Codex，开启开关后请打开 Codex 并运行一次 `/hooks` 以确认信任。
- 这三个应用的用量限额会自动读取，无需额外设置。
- 审批横幅会用简洁的语言说明应用想做什么（运行命令、编辑或读取文件、访问网络或调用工具）。如果你没有及时回应或刘海处于关闭状态，应用会退回到自己的窗口里询问。

<details>
<summary>手动设置（进阶）</summary>

把 `tools/` 里的 `puw-notch-approve.ps1`（以及终端里用 Claude Code 时的 `puw-notch-statusline.ps1`）复制到 `~/.claude/`，然后修改对应的配置文件（把 `<name>` 换成你的 Windows 用户名）：

- Claude（`~/.claude/settings.json`）：
```json
"statusLine": { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-statusline.ps1" },
"hooks": {
  "PermissionRequest": [
    { "matcher": "*", "hooks": [ { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-approve.ps1", "timeout": 60 } ] }
  ]
}
```
- Codex（`~/.codex/hooks.json`）：加上 `-App Codex`。
- Antigravity（`~/.gemini/config/hooks.json`）：添加 `PreToolUse`，`matcher: "run_command"`，并加上 `-App Antigravity`。

</details>

## 构建

```bash
cargo build --release
target/release/puw_notch.exe

# 把安装包构建到 dist/
powershell -ExecutionPolicy Bypass -File tools/build-dist.ps1
# -> dist/puw-notch-setup-v<ver>-x64.exe
```

用 `cargo test` 运行测试。设置保存在 `%APPDATA%\PuwNotch\`，同目录下还有 `notch.log`。

通知来自 Windows 通知中心，所以需要保持 Windows 通知开启。如果想隐藏角落弹窗，可在 设置 > 系统 > 通知 里打开「请勿打扰」；刘海仍会照常显示它们。

## 致谢

天气数据来自 [Open-Meteo](https://open-meteo.com)（CC BY 4.0）和 [wttr.in](https://wttr.in)。天气和电池图标来自 [Lucide](https://lucide.dev)（ISC），横幅图标来自 [Tabler Icons](https://tabler.io/icons)（MIT）。PUW Notch 以 [MIT 许可证](LICENSE) 发布。

本页面中的图片是使用示例数据、按应用的真实布局渲染的。

## 支持

如果 PUW Notch 对你有帮助，可以在 [paypal.me/erikpuw](https://paypal.me/erikpuw) 请我喝杯咖啡。
