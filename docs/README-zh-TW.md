[English](../README.md) | [日本語](README-ja.md) | [简体中文](README-zh.md) | [繁體中文](README-zh-TW.md)

# KU-1255 韌體修改工具

這款圖形介面工具可用於自訂 **[Lenovo ThinkPad Compact USB Keyboard with TrackPoint（搭載 TrackPoint 指標桿的 ThinkPad 精巧型 USB 鍵盤）](https://support.lenovo.com/jp/ja/solutions/pd026745-thinkpad-compact-usb-keyboard-with-trackpoint-overview-and-service-parts)** 的韌體。你可以重新對應鍵盤上的任意按鍵，例如讓左下角的 `Fn` 鍵位觸發 `Ctrl`。

此外，你也可以自訂以下功能。

- 多層按鍵對應：設定按住 Mod 鍵時各按鍵的功能。
- 按鍵巨集：按下單一按鍵，即可觸發由 Ctrl、Shift、Alt 和 Win 鍵組成的組合鍵。
- 媒體鍵：指派音量調整、媒體播放控制等特殊功能。
- TrackPoint 速度：提高 TrackPoint（小紅點）的加速度，突破 Lenovo 官方驅動程式的設定上限。

所有修改都直接寫入鍵盤**韌體**，因此**不需要在作業系統中另外設定**。無論連接哪部裝置或使用哪種作業系統，按鍵配置都能維持一致。

![圖形介面總覽](gui-overview.png)

---

## 相容機型

**[Lenovo ThinkPad Compact USB Keyboard with TrackPoint（KU-1255）](https://support.lenovo.com/us/en/solutions/pd026745-thinkpad-compact-usb-keyboard-with-trackpoint-overview-and-service-parts)**

**零件編號（Part Number）**：0B47190, 0B47191, 0B47192, 0B47194, 0B47195, 0B47197, 0B47198, 0B47200, 0B47201, 0B47202, 0B47204, 0B47205, 0B47206, 0B47207, 0B47208, 0B47209, 0B47210, 0B47211, 0B47212, 0B47213, 0B47215, 0B47216, 0B47217, 0B47218, 0B47219, 0B47220, 0B47221, 0B47222, 0B47223, 0B47224, 0B47225。

## 系統需求

- **Windows** 10 / 11（x64）
- **Linux**（x64）：Debian、Ubuntu 及其衍生發行版本使用 `.deb` 套件，其他發行版本使用 AppImage。
- **macOS**：尚未支援。目前已能為 Apple Silicon 編譯應用程式，但尚未驗證韌體寫入，正式發行版本也未提供 macOS 下載套件。
- 韌體寫入完成後，鍵盤在**多數作業系統**上都能使用，不受寫入時所使用的系統限制。
- 首次執行應用程式時需要網路連線，以下載 Lenovo 官方韌體安裝程式。

## 下載與執行

從[最新發行版本](https://github.com/haborite/ku1255-firmware-modifier/releases/latest)下載符合你所使用作業系統的檔案。

**Windows（可攜式版本）**

1. 下載 `*_x64-portable.zip` 並解壓縮。
2. 執行 `ku1255-firmware-modifier.exe`，不需要安裝。
   - 應用程式會將資料（包括 WebView2 使用者資料）儲存在執行檔旁的 `data` 資料夾，並可連同整個資料夾移至 USB 隨身碟等位置。請確認應用程式有權寫入 `data` 資料夾。
   - 若 Microsoft Defender SmartScreen 顯示「Windows 已保護您的電腦」（Windows protected your PC），請先確認下載來源為官方發行頁面，再依畫面指示選擇是否繼續執行。
   - 應用程式需要 WebView2 執行階段，Windows 10 / 11 通常已內建。若無法啟動，請從 [Microsoft 官方網站](https://developer.microsoft.com/microsoft-edge/webview2/) 安裝該元件，或改用下方的安裝程式。

**Windows（安裝版）**

1. 下載並執行安裝程式（`*-setup.exe`）。若缺少 WebView2 執行階段，安裝程式會下載該元件。
2. 從 Windows「開始」選單啟動 `Ku1255FirmwareModifier`。

**Linux（Debian / Ubuntu）**

1. 下載 `.deb` 套件，並在下載目錄執行下列指令：

   ```
   sudo apt install ./ku1255-firmware-modifier_*_amd64.deb
   ```

   安裝時也會加入 udev 規則，以便在不具備 root 權限的情況下寫入鍵盤韌體。
2. 拔下並重新連接鍵盤，再從應用程式選單啟動 `Ku1255FirmwareModifier`。

**Linux（其他發行版本）**

1. 下載 `.AppImage` 檔案，並執行 `chmod +x ku1255-firmware-modifier*.AppImage` 賦予執行權限。
2. 下載 [udev 規則 `70-ku1255.rules`](../packaging/linux/70-ku1255.rules)，並在檔案所在目錄執行以下指令，以便在沒有 root 權限的情況下寫入韌體：

   ```
   sudo cp 70-ku1255.rules /etc/udev/rules.d/
   sudo udevadm control --reload && sudo udevadm trigger
   ```

3. 執行 AppImage。

**資料儲存位置**

下載的官方韌體安裝程式、範例設定與韌體中間檔案儲存在：

- Windows：`%LOCALAPPDATA%\ku1255-firmware-modifier`。若執行檔旁有 `data` 資料夾，則使用該資料夾。
- Linux：`~/.local/share/ku1255-firmware-modifier`

## 介面總覽

下文以繁體中文說明各項功能，並附上 v0.11.4 的英文介面名稱，方便對照。圖中的 `Language:` 用來選擇鍵盤配置。

若左側欄頂端有 **Language / 語言** 選單，可在此切換介面語言。切換語言不會改變按鍵對應。這類版本請用 `Keyboard layout:`（鍵盤配置）選擇鍵盤配置。

![介面各區域示意圖](interface-overview.png)

1. **鍵盤（`Keyboard:`）**\
   從下拉式選單選擇鍵盤型號。美式配置請選擇 `0B47190 (84 keys - ANSI)`。
2. **鍵盤配置（`Language:`）**\
   選擇符合鍵帽標示的配置。常見的美式鍵盤請選擇「美式英文」（US / English）。
3. **主層（`Main Layer`）**\
   在左側「⌨ 按鍵對應」（Key mapping）中設定預設按鍵對應。按一下要更改的按鍵，再從下拉式選單選擇該鍵要觸發的功能。
4. **第二層（`2nd Layer`）**\
   設定按鍵與 **Mod** 鍵同時按下時的功能。主層預設未指派 Mod 鍵，須先指派才能使用第二層。主層與第二層必須在同一鍵位指派 Mod 鍵。
5. **按鍵巨集（`⚙ Macro keys`）**\
   可使用 Ctrl、Shift、Alt 和 Win 鍵的組合建立按鍵巨集，最多 24 組。
6. **媒體鍵（`⚙ Media keys`）**\
   可設定音量調整、顯示器亮度等功能，最多 11 項。
7. **小紅點（`⚙ Trackpoint`）**\
   在「手動設定」（Manual settings）中，可調整小紅點傾斜幅度與游標速度之間的關係。也可以在「簡易設定」（Easy settings）中使用「預設 1」到「預設 4」。速度第 1 級至第 9 級對應 Lenovo 驅動程式控制台中的九級速度設定；若作業系統未安裝官方驅動程式，就會使用第 5 級速度。

   ![小紅點速度設定示意圖](trackpoint-overview.png)

8. **其他設定（`⚙ Other settings`）**\
   透過「Fn／媒體功能觸發鍵」（Fn / Media trigger）為選定的按鍵附加 Fn 鍵功能，同時保留原功能。「單按 Mod 鍵時的功能」（Single 'Mod' key behavior）可設定單獨按下 Mod 鍵時的功能。勾選「停用 ThinkPad 預設捲動（啟用中鍵點擊）」（Force to disable Thinkpad preferred scrolling）即可使用滑鼠中鍵的點按功能。也可以分別停用左鍵、右鍵或中鍵點擊。
9. **載入設定（`Load config`）**\
   在「選擇按鍵對應設定檔」（Select key-remapping file）對話方塊中載入之前儲存的 `.json` 檔案。預設會開啟資料目錄下的 `examples` 資料夾。
10. **儲存設定（`Save config`）**\
    在「選擇設定檔的儲存位置」（Set config filepath）對話方塊中將目前的按鍵對應儲存為 `.json` 檔案。
11. **安裝韌體（`Install firmware`）**\
    產生韌體並開啟安裝對話方塊。確認鍵盤已連接後，按一下「開始」（Start）寫入韌體。寫入期間請勿拔下鍵盤。完成後，拔下並重新連接鍵盤，讓修改生效。

## 範例：交換 Fn 與 Ctrl 鍵

1. 按一下「載入設定」（Load config），開啟 `examples/Swap-Fn-Ctrl.json`。
2. 在「鍵盤」（Keyboard）下拉式選單中選擇你的鍵盤型號。
3. 在「主層」（Main Layer）確認 `Fn` 與「左 Ctrl」（LCtrl）的鍵位已經交換。變更過的按鍵將以**藍色反白顯示**。
4. 按一下「安裝韌體」（Install firmware）。
5. 在安裝對話方塊中確認鍵盤已連接，再按一下「開始」（Start）。
6. 看到「Flashing finished」（韌體寫入完成）後按一下「完成」（Finish）。
7. 拔下並重新連接鍵盤，新的按鍵對應即會生效。

## 韌體還原

- 鍵盤韌體可以重複寫入。
- 若寫入中途失敗，鍵盤會以韌體更新模式啟動。看到寫入失敗的訊息時，可以按一下「重試」（Retry）重新寫入。
- 若要還原鍵盤的出廠韌體，請使用 [Lenovo 官方韌體安裝程式](https://support.lenovo.com/us/en/solutions/pd026745-thinkpad-compact-usb-keyboard-with-trackpoint-overview-and-service-parts)。

## 自訂韌體範本（進階）

應用程式使用內建的範本（`template/diff.json` 和 `template/comments.txt`）產生韌體。

若要使用自己的範本，請將下列檔案放到資料目錄下的 `template` 資料夾。資料目錄請參考前方的**資料儲存位置**。

- `template/diff.json`（必要）
- `template/comments.txt`（選用，未提供時使用內建的檔案）

如果存在自訂的 `diff.json`，安裝韌體對話方塊的記錄就會顯示使用自訂範本的警告及範本路徑。移除自訂的 `diff.json` 即可重新使用內建範本。

自訂範本不會隨應用程式更新。錯誤的範本可能產生無法運作的韌體，必要時請使用官方安裝程式還原。如何製作範本，請參考[開發指南](../dev/README.md)。

---

## 開發

請參考[開發文件](../dev/README.md)。

## 授權條款

本專案採用 [MIT 授權條款](../LICENSE)。

## 致謝

韌體二進位資料分析方法參考了以下資料：

- https://github.com/lentinj/tp-compact-keyboard/issues/32
- https://hohlerde.org/rauch/en/elektronik/projekte/tpkbd-fix

本專案亦參考以下 USB HID 使用方式識別碼（Usage ID）與名稱對照表：

- https://bsakatu.net/doc/usb-hid-to-scancode/

應用程式採可延伸設計，能支援更多語言的鍵盤配置，歡迎貢獻你所使用的鍵盤配置。
