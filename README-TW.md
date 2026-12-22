# nidin-mcp

[English](./README.md) | 繁體中文

[你訂（`order.nidin.shop`）](https://order.nidin.shop/) 非官方 Rust SDK 與 MCP Server Workspace。

> **免責聲明**：本專案為非官方開源工具，使用前請先閱讀 [DISCLAIMER-TW.md](./DISCLAIMER-TW.md)。透過 AI / MCP 執行下單或取消等操作會影響真實門市訂單，請務必於 MCP Client 開啟人工確認機制，並妥善保管本機 `session.json` 檔案。

## 專案結構

- `crates/nidin-sdk`：非同步 Rust SDK，封裝你訂 shopper v2 API（`https://loctw-service-api.nidin.shop/shopper/v2`）。
- `crates/nidin-mcp`：Stdio MCP Server（`nidin-mcp` 執行檔），提供 35 個你訂工具，並自動持久化 30 天有效期的登入 session（Linux 預設 `~/.config/nidin-mcp/session.json`，macOS 預設 `~/Library/Application Support/nidin-mcp/session.json`，Windows 預設 `%APPDATA%\nidin-mcp\session.json`，可用環境變數 `NIDIN_SESSION_PATH` 自訂）。

## 支援功能（`nidin-sdk`）

- **登入與個人資料**
  - `login_web` / `login_with_phone`（`POST /user/loginWeb`）：自動保存 `MC-API-Token` 與 `MC-API-User`，支援 `Session` JSON 存取與 `token_need_replace` 自動換發（`GET /user/{user_id}/replaceToken`）
  - `logout_web`（`POST /user/{user_id}/logoutWeb`）
  - `user_info` / `user_info_by_id`（`GET /user/{user_id}/info`）、`update_user_info`（`PUT /user/{user_id}/info`）
  - `favorite_carriers`（常用載具）、`unread_notification_total`（未讀通知數）
  - `favorite_stores` / `add_favorite_store` / `remove_favorite_store`（常用商店）
  - `favorite_addresses`（常用地址）、`ordered_addresses`（歷史訂購地址）
- **會員卡、點數與優惠券**
  - 會員卡：`membership_list`、`membership_detail`、`membership_score_list`、`store_membership_list`、`membership_brand_list`、`membership_group_detail`
  - 點數：`point_list`、`point_history`、`point_expiration`、`transfer_points`
  - 優惠券／票券：`coupon_summary`、`voucher_summary`、`coupon_list`、`voucher_list`、`claim_code`
- **品牌與定位**
  - `brands`、`brand_info`、`search_brands`（支援關鍵字、經緯度與縣市行政區條件）
  - `city_area_list`（縣市行政區列表）、`banner_list`
  - `geo_address_list`（台灣地址轉經緯度）、`check_address_distance`
- **門市查詢**
  - `stores_by_position`、`stores_by_position_new`（支援 `distance_km` 距離半徑篩選）、`stores_by_default`、`pinned_stores`、`store_info`
- **菜單與商品**
  - `menu_version`、`on_shelf_menu`（自動解析你訂 schema 索引壓縮菜單為強型別 `MenuCategory`、`MenuProduct`、`MenuAdjust`、`MenuOption`、`MenuBlock`、`MenuCombine`、`MenuGroup`）、`product_images`、`product_settings`
- **購物車與訂單**
  - 購物車：`cart_amount`、`cart_list`、`create_cart`、`add_cart_product`、`update_cart_product`、`delete_cart_product`、`delete_cart`
  - 訂單：`order_list`、`order_info`、`update_order_info`、`submit_order`、`start_trade`、`check_trade`、`void_trade`、`cancel_order`
- **揪團**
  - `convert_to_group_buy`、`group_buy_brief`、`group_buy_info`、`update_group_buying_status`

MCP 工具請見 [MCP 工具列表](./docs/TOOLS-TW.md)，各端點的驗證狀態請見 [API 端點與驗證狀態](./docs/API-TW.md)。

## 建置與預編譯執行檔

透過 GitHub Actions（`.github/workflows/ci.yml` 與 `v*` tag 觸發的 `.github/workflows/release.yml`）自動產出 **macOS**（`arm64` / `x86_64`）、**Linux**（`x86_64`）與 **Windows**（`x86_64`）預編譯執行檔。

另提供 **MCPB** 套件，可在 Claude Desktop 直接安裝：`nidin-mcp-macos.mcpb`（Apple 晶片與 Intel 通用）、`nidin-mcp-windows-x86_64.mcpb`、`nidin-mcp-linux-x86_64.mcpb`。套件尚未簽章，系統可能會顯示安全性警告。

自行從原始碼建置：

```bash
cargo build --release -p nidin-mcp
```

## MCP Client 設定範例

```json
{
  "mcpServers": {
    "nidin": {
      "command": "/path/to/nidin-mcp"
    }
  }
}
```

## 執行測試

```bash
# 單元測試
cargo test --workspace

# 線上公開 API 整合測試
cargo test -p nidin-sdk -- --ignored live_public_store_and_menu_apis --nocapture

# 線上登入與會員資料整合測試
NIDIN_PHONE=09xxxxxxxx NIDIN_PASSWORD=xxxx cargo test -p nidin-sdk -- --ignored live_login_and_user_info --nocapture
```

## 授權條款

採用 [MIT License](./LICENSE) 授權。風險與法律聲明請見 [DISCLAIMER-TW.md](./DISCLAIMER-TW.md)。
