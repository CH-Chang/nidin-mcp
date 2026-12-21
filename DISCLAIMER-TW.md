# 免責聲明與風險說明

[English](./DISCLAIMER.md) | 繁體中文

## 1. 非官方專案聲明

本專案（`nidin-sdk` / `nidin-mcp`）為社群開發之**非官方**開源工具，與「你訂（Nidin / `order.nidin.shop`）」及其所屬公司或任何合作餐飲品牌**無任何官方合作、授權或從屬關係**。所有品牌名稱、商標與菜單資料均歸各原權利人所有。

## 2. 實際交易與下單風險

本工具包含可寫入或影響真實狀態的 API 與 MCP 工具，例如：

- 建立與修改購物車（`nidin_create_cart`、`nidin_add_cart_product`、`nidin_delete_cart`）
- 送出正式訂單（`nidin_submit_order`）
- 取消訂單（`nidin_cancel_order`）
- 兌換碼領取與點數轉贈（`nidin_claim_code`、`transfer_points`）
- 更新個人資料（`nidin_update_user_info`）

**請特別注意**：
- 透過 AI Agent / MCP 執行下單操作**會在真實門市成立實際訂單並產生消費責任**。
- 若店家已接單製作，取消訂單 API 可能會被拒絕，需自行聯繫門市處理。
- 強烈建議在 MCP Client（如 Claude Desktop、Cursor、Antigravity 等）中，將涉及下單、取消、點數與個人資料修改的 tools 設為**需人工確認（Require Approval）**，避免模型誤操作造成損失。

## 3. 帳號安全與 Session 權杖保存

- 登入成功後，`nidin-mcp` 會將約 30 天效期的 JWT Token 儲存於本機設定檔（Unix 預設 `~/.config/nidin-mcp/session.json`，權限 `0600`；Windows 預設 `%APPDATA%\nidin-mcp\session.json`）。
- 請妥善保管該檔案與帳號密碼，**切勿將 `session.json` 提交至 Git 倉庫或分享給他人**。
- 若懷疑憑證外洩，請立即至官方網站或 App 變更密碼並登出裝置。

## 4. API 穩定性與風控限制

- 本專案串接之介面係依據公開網頁端行為整理，非官方公開承諾的穩定 API，隨時可能因官方改版而失效或產生非預期行為。
- 請勿用於高頻率爬蟲、惡意刷單、大量併發請求或任何違反服務條款之用途，否則可能導致帳號遭到限流、鎖定或停權。

## 5. 責任限制

本軟體依 [MIT License](./LICENSE) 以「現狀（AS IS）」提供，不附帶任何明示或暗示之擔保。因使用本專案所產生之任何直接或間接損失（包含但不限於誤下單、金錢損失、帳號異常或資料錯誤），均由使用者自行承擔，專案作者與貢獻者概不負責。
