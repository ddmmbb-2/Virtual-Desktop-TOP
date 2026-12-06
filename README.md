# Virtual Desktop TOP

**讓 Windows 虛擬桌面切換更直覺。**

A lightweight Windows Task View launcher for your screen's top edge.

Virtual Desktop TOP（VDTOP）是一款以 Rust 開發的輕量 Windows 常駐工具。不必記住快捷鍵，只要將滑鼠移至螢幕上方邊界，即可透過浮動按鈕快速開啟 Windows 原生工作檢視（Win + Tab）。

本工具不取代 Windows 虛擬桌面，也不自行管理桌面、視窗或捷徑，讓使用者保留熟悉的 Windows 操作方式。

## 下載 / Download

**[前往 GitHub Releases 下載 EXE](https://github.com/ddmmbb-2/Virtual-Desktop-TOP/releases)**

執行檔名稱：`VirtualDesktopTOP.exe`

EXE 發佈後即可於 Releases 頁面下載。一般使用者不需要自行編譯或安裝 Rust；若目前尚無發佈檔案，亦可下載原始碼自行建置。

## 使用方式

1. 執行 `VirtualDesktopTOP.exe`，程式會常駐於 Windows 右下角系統匣。
2. 將滑鼠移至螢幕最上方邊界，浮動按鈕便會出現。
3. 點擊按鈕立即開啟工作檢視，或將滑鼠停留至倒數結束（預設 3 秒）。
4. 在 Windows 原生工作檢視中選擇、新增或管理虛擬桌面。
5. 右鍵點擊系統匣圖示，可調整等待時間、暫停功能或設定登入時自動啟動。

滑鼠沿上緣移動時，按鈕會跟隨滑鼠並重新倒數；離開上緣及按鈕範圍後，按鈕即會消失。

## 主要功能

- 螢幕上方熱邊界觸發，浮動按鈕不搶焦點。
- 點擊立即開啟，或停留倒數後自動開啟。
- 等待時間可設定為 0.5 秒、1 至 10 秒（逐秒），亦可選擇僅點擊模式。
- 系統匣常駐、暫停／恢復及設定記憶。
- 可選擇登入 Windows 時自動啟動。
- 支援上方角落排除、全螢幕暫停及拖曳防誤觸。
- 多螢幕邊界辨識，避免在上下相鄰的實體螢幕之間誤觸發。
- 使用 Windows 原生 Win + Tab 工作檢視，無須額外伺服器或網路連線。

## 系統相容性

| 作業系統 | 測試狀態 |
| --- | --- |
| Windows 10 | v0.3.1 已實機測試通過 |
| Windows 11 | 尚未實機測試，歡迎回報使用結果 |

目前原始碼版本為 **v0.3.3**。v0.3.2 新增專屬圖示，v0.3.3 正式更名為 Virtual Desktop TOP，核心操作邏輯沿用 v0.3.1；更名及資源建置後的版本仍需實機驗證。

## 自行編譯 / Build from source

建置環境：

- Windows
- Rust stable（建議 MSVC toolchain）
- Visual Studio C++ Build Tools 與 Windows SDK（包含 `rc.exe`）

下載完整原始碼，確認 `assets/virtual-desktop-top.ico` 存在，再於專案根目錄執行：

```powershell
cargo test
cargo build --release
```

Cargo 產生的執行檔位於：

```text
target\release\virtual-desktop-top.exe
```

若使用完整專案內的 `build.bat`，則會自動執行測試、編譯並將成品複製至：

```text
dist\VirtualDesktopTOP.exe
```

## 更新與移除

更新前請先從系統匣結束舊版，再替換執行檔。若曾啟用登入時自動啟動，且執行檔位置已變更，請於新版系統匣取消自啟後重新勾選。

為相容早期 DeskSpace 版本，設定仍保存在：

```text
%LOCALAPPDATA%\DeskSpace\hotedge.ini
```

若不再使用本工具，可先關閉登入時自動啟動、結束程式，再刪除 EXE。原有 Windows 虛擬桌面不會被移除。

## 技術架構與限制

本專案採用 Rust、Win32 API、windows-sys 與 winresource。透過滑鼠位置偵測及 SendInput 送出 Win + Tab，不使用 Windows 私有虛擬桌面 COM API，也不修改 Windows 系統檔案。

在特殊全螢幕程式、權限不同的視窗或不同 Windows 版本中，邊界及工作檢視偵測可能有所差異。

更多測試與升級說明請參閱 [README.txt](README.txt)。

## 回報問題 / Feedback

歡迎透過 [GitHub Issues](https://github.com/ddmmbb-2/Virtual-Desktop-TOP/issues) 回報問題，並附上 Windows 版本、程式版本、螢幕配置及重現步驟。

---

**Virtual Desktop TOP** — Simple access to your Windows virtual desktops.
