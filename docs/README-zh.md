[English](../README.md) | [日本語](README-ja.md) | [简体中文](README-zh.md) | [繁體中文](README-zh-TW.md)

# KU-1255 固件修改器

这款工具提供图形界面，用于自定义 **[联想 ThinkPad 紧凑型 USB 键盘（带 TrackPoint）](https://support.lenovo.com/jp/ja/solutions/pd026745-thinkpad-compact-usb-keyboard-with-trackpoint-overview-and-service-parts)** 的固件。\
你可以重新映射键盘上的任意按键，例如让左下角的 `Fn` 键位触发 `Ctrl`。

还可以自定义以下功能。

- 多层键位映射：设置按住 Mod 键时各按键的功能。
- 按键宏：按一个键即可触发由 Ctrl、Shift、Alt 和 Win 键组成的组合键。
- 媒体键：分配音量调节、媒体播放控制等特殊功能。
- TrackPoint 速度：提高 TrackPoint（小红点）的加速度，突破联想官方驱动的设置上限。

由于所有修改都直接写入键盘**固件**，因此**无需在系统中另行配置**。无论连接到哪台设备、使用什么操作系统，键位布局都能保持一致。

![图形界面总览](gui-overview.png)

---

## 兼容机型

**[联想 ThinkPad 紧凑型 USB 键盘（KU-1255，带 TrackPoint）](https://support.lenovo.com/us/en/solutions/pd026745-thinkpad-compact-usb-keyboard-with-trackpoint-overview-and-service-parts)**

**部件编号（Part Number）**为 0B47190, 0B47191, 0B47192, 0B47194, 0B47195, 0B47197, 0B47198, 0B47200, 0B47201, 0B47202, 0B47204, 0B47205, 0B47206, 0B47207, 0B47208, 0B47209, 0B47210, 0B47211, 0B47212, 0B47213, 0B47215, 0B47216, 0B47217, 0B47218, 0B47219, 0B47220, 0B47221, 0B47222, 0B47223, 0B47224, 0B47225。

## 系统要求

- **Windows** 10 / 11（x64）
- **Linux**（x64）：Debian、Ubuntu 及其衍生发行版使用 `.deb` 软件包，其他发行版使用 AppImage。
- **macOS**：暂不支持。已能为 Apple Silicon 构建应用，固件刷写仍待验证。目前的正式发行版未提供 macOS 下载包。
- 刷写完成后，键盘可在**多数操作系统**上使用，无论当时在哪个系统上刷写。
- 首次运行应用时需联网下载联想官方固件安装程序。

## 下载与运行

从[最新发行版](https://github.com/haborite/ku1255-firmware-modifier/releases/latest)下载适用于你的操作系统的文件。

**Windows（便携版）**

1. 下载 `*_x64-portable.zip` 并解压。

2. 运行 `ku1255-firmware-modifier.exe`，无需安装。
   - 便携包自带一个 `data` 文件夹。应用会把数据写入此处，包括 WebView2 用户数据。把 exe 和 `data` 文件夹一起移到 U 盘等位置时，应用数据会随文件夹一起移动。请确保应用可以写入 `data` 文件夹。
   - 如果 Microsoft Defender SmartScreen 显示“Windows 已保护你的电脑”（Windows protected your PC），点击**更多信息**（More info），然后点击**仍要运行**（Run anyway）。
   - 应用需要 WebView2 运行时，Windows 10 / 11 自带此组件。如果应用无法启动，请从 [Microsoft 官网](https://developer.microsoft.com/microsoft-edge/webview2/)安装该运行时，或使用下方的安装程序。

**Windows（安装版）**

1. 下载并运行安装程序（`*-setup.exe`）。
   - 如果缺少 WebView2 运行时，安装程序会自动下载。

2. 从 Windows「开始」菜单启动 `Ku1255FirmwareModifier`。

**Linux（Debian / Ubuntu）**

1. 下载 `.deb` 安装包，在下载目录运行以下命令。

   ```
   sudo apt install ./ku1255-firmware-modifier_*_amd64.deb
   ```

   安装时会一并添加 udev 规则，使你无需 root 权限即可刷写键盘固件。

2. 拔下并重新连接键盘，然后从应用程序菜单启动 `Ku1255FirmwareModifier`。

**Linux（其他发行版）**

1. 下载 `.AppImage` 文件，再运行 `chmod +x ku1255-firmware-modifier*.AppImage` 添加执行权限。

2. 下载 [udev 规则 `70-ku1255.rules`](../packaging/linux/70-ku1255.rules)，在规则文件所在目录运行以下命令。安装规则后，无需 root 权限即可刷写固件。

   ```
   sudo cp 70-ku1255.rules /etc/udev/rules.d/
   sudo udevadm control --reload && sudo udevadm trigger
   ```

3. 运行 AppImage。

**文件保存位置**

下载的官方固件安装程序、示例配置和固件中间文件保存在以下位置。

- Windows：安装版默认使用 `%LOCALAPPDATA%\ku1255-firmware-modifier`。exe 旁有 `data` 文件夹时，应用会使用该文件夹。
- Linux：`~/.local/share/ku1255-firmware-modifier`

## 界面总览

下文按 v0.11.4 的英文界面标注控件名称。图中的 `Language:` 用于选择键盘布局。若侧栏顶部有 **Language / 语言**，可在此切换界面语言。切换语言不会改变键位映射，此时选择键盘布局请用 `Keyboard layout:`（键盘布局）。

![界面各区域示意图](interface-overview.png)

1. **键盘选择（`Keyboard:`）**\
   在下拉菜单中选择你的键盘型号。美式布局请选择 `0B47190 (84 keys - ANSI)`。

2. **键盘布局（`Language:`）**\
   选择与键帽标识相符的布局。常见的美式键盘请选择 `US / English`（美式英语）。

3. **主层（`Main Layer`）**\
   在侧栏 `⌨ Key mapping`（键位映射）页面设置默认键位。点击要更改的按键，然后在弹出的下拉菜单中选择该键要触发的按键。

4. **第二层（`2nd Layer`）**\
   设置按键与 **Mod** 键同时按下时的功能。
   - 主层默认未分配 Mod 键，需先分配才能使用第二层。
   - 必须在主层和第二层的同一键位上都分配 Mod 键。

5. **按键宏（`⚙ Macro keys`）**\
   可将 Ctrl、Shift、Alt 和 Win 键的组合设为按键宏，最多可设置 24 个。

6. **媒体键（`⚙ Media keys`）**\
   设置音量调节、屏幕亮度调节等媒体键功能，最多可设置 11 项。

7. **小红点设置（`⚙ Trackpoint`）**\
   在 `Manual settings`（手动设置）中，可以自行调整小红点偏转幅度与光标移动速度之间的对应关系。也可以在 `Easy settings`（简易设置）中选用 `Preset 1` 至 `Preset 4`（预设 1 至 4）。\
   `Speed 1` 至 `Speed 9`（第 1 至第 9 档）对应联想驱动控制面板中的九档速度。系统未安装联想官方驱动时，键盘会使用 `Speed 5`（第 5 档）。如需在驱动侧查找，联想手册将相关选项卡和控件分别称为「外接键盘」（External Keyboard）和「指针速度」（Pointer speed）。

![小红点速度设置示意图](trackpoint-overview.png)

8. **其他设置（`⚙ Other settings`）**\
   通过 `● Fn / Media trigger:`（Fn／媒体功能触发键）为选定按键附加 Fn 键功能，同时保留其原有功能。通过 `● Single 'Mod' key behavior:`（单按 Mod 键时的功能）设置单独按下 Mod 键时触发的操作。勾选 `● Force to disable Thinkpad preferred scrolling:`（关闭 ThinkPad 首选滚动）可启用中键单击。也可以分别勾选 `● Disable left button click:`（禁用左键单击）、`● Disable right button click:`（禁用右键单击）或 `● Disable middle button click:`（禁用中键单击）。

9. **加载配置（`Load config`）**\
   点击此按钮，在 `Select key-remapping file`（选择键位映射文件）对话框中打开保存了键位映射的 `.json` 文件。对话框会默认打开数据目录下的 `examples` 文件夹。

10. **保存配置（`Save config`）**\
    点击此按钮，在 `Set config filepath`（选择配置文件的保存位置）对话框中将当前键位映射保存为 `.json` 文件。

11. **安装固件（`Install firmware`）**\
    点击此按钮会生成固件并打开同名对话框。看到 `Make sure that the keyboard is plugged in.`（请确认键盘已连接）后，请检查键盘连接，再点击 `Start`（开始）刷写。\
    刷写期间会显示 `IN PROGRESS. DO NOT unplug the keyboard.`（正在刷写，请勿拔下键盘）。\
    安装完成后，拔下并重新连接键盘，使更改生效。

## 示例：交换 Fn 与 Ctrl

1. 点击 `Load config`（加载配置），打开 `examples/Swap-Fn-Ctrl.json`。

2. 在 `Keyboard:`（键盘）下拉菜单中选择你使用的键盘型号。

3. 在 `Main Layer`（主层）中确认 `Fn` 与 `LCtrl`（左 Ctrl）的键位已互换。\
   互换的按键会**高亮显示为蓝色**。

4. 点击 `Install firmware`（安装固件）。

5. 在 `Install firmware`（安装固件）对话框中点击 `Start`（开始）。

6. 显示 `✓ Flashing finished. Unplug and reconnect the keyboard.`（刷写完成，请拔下并重新连接键盘）后，点击 `Finish`（完成）。

7. 拔下并重新连接键盘，使新的键位映射生效。

## 固件恢复

- 键盘固件可以反复刷写。
- 刷写中途失败时，键盘会进入固件更新模式。若对话框显示 `✖ Flashing failed. You can retry, or restore with the official Lenovo installer.`（刷写失败，可以重试，也可以使用联想官方安装程序恢复固件），可点击 `Retry`（重试）重新刷写。
- 要恢复键盘的出厂固件，请使用[联想官方固件安装程序](https://support.lenovo.com/us/en/solutions/pd026745-thinkpad-compact-usb-keyboard-with-trackpoint-overview-and-service-parts)。

## 自定义固件模板（高级）

应用会使用自带的模板（`template/diff.json` 和 `template/comments.txt`）生成固件。

如需使用自定义模板，请把下列文件放到数据目录下的 `template` 文件夹中。数据目录见上文的**文件保存位置**。

- `template/diff.json`（必需）
- `template/comments.txt`（可选，未提供时使用应用自带的文件）

如果存在自定义的 `diff.json`，`Install firmware`（安装固件）对话框的日志会显示 `⚠ Built with the CUSTOM template {路径}.`（已使用所示路径的自定义模板生成固件）。删除自定义的 `diff.json` 即可重新使用应用自带的模板。

自定义模板不会随应用更新。模板有问题时，可能会生成无法正常工作的固件。必要时可用联想官方安装程序恢复。

制作方法见[开发指南](../dev/README.md)。

---

## 开发

参见[开发文档](../dev/README.md)。

## 许可证

本项目采用 [MIT 许可证](../LICENSE)。

## 致谢

本项目的固件二进制分析方法参考了以下资料。

- https://github.com/lentinj/tp-compact-keyboard/issues/32
- https://hohlerde.org/rauch/en/elektronik/projekte/tpkbd-fix

本项目还参考了以下 USB HID 用法 ID（Usage ID）与名称对照表。

- https://bsakatu.net/doc/usb-hid-to-scancode/

这款应用可以扩展，支持更多语言的键盘布局。\
欢迎添加你所使用的键盘布局！
