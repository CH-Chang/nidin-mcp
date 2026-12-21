# nidin-mcp

Unofficial Rust workspace for Nidin (`https://order.nidin.shop/`) SDK and MCP server.

> **免責聲明 / Disclaimer**：本專案為非官方開源工具，使用前請先閱讀 [DISCLAIMER.md](./DISCLAIMER.md)。透過 AI / MCP 執行下單或取消等操作會影響真實門市訂單，請務必開啟人工確認機制並妥善保管本機 session 檔。

## Crates

- `crates/nidin-sdk`: Async Rust SDK for Nidin shopper v2 API (`https://loctw-service-api.nidin.shop/shopper/v2`).
- `crates/nidin-mcp`: Stdio MCP server (`nidin-mcp` binary) exposing Nidin tools with automatic 30-day session persistence (`~/.config/nidin-mcp/session.json` on Unix, `%APPDATA%\nidin-mcp\session.json` on Windows, override via `NIDIN_SESSION_PATH`).

## Building `nidin-mcp`

```bash
cargo build --release -p nidin-mcp
```

Cross-platform release binaries for **macOS** (`arm64` / `x86_64`), **Linux** (`x86_64`), and **Windows** (`x86_64`) are built automatically via GitHub Actions (`.github/workflows/ci.yml` and `.github/workflows/release.yml` on `v*` tags).

## MCP Client Configuration

```json
{
  "mcpServers": {
    "nidin": {
      "command": "/path/to/nidin-mcp"
    }
  }
}
```

### Supported APIs

- **Auth / Profile**
  - `login_web` / `login_with_phone` (`POST /user/loginWeb`) — automatically stores `MC-API-Token` & `MC-API-User`, supports `Session` JSON persistence & automatic `token_need_replace` refresh (`GET /user/{user_id}/replaceToken`)
  - `user_info` / `user_info_by_id` (`GET /user/{user_id}/info`), `update_user_info` (`PUT /user/{user_id}/info`)
  - `favorite_carriers` (`GET /user/{user_id}/favorite/carrier`), `unread_notification_total` (`GET /notification/unReadTotal`)
  - `favorite_stores`, `add_favorite_store`, `remove_favorite_store` (`GET/PUT/DELETE /user/{user_id}/favorite/store`)
  - `favorite_addresses` (`GET /user/{user_id}/favorite/address`), `ordered_addresses` (`GET /user/listOrderedAddress`)
- **Membership / Points / Coupons**
  - `membership_list` (`GET /user/{user_id}/membership/list`), `membership_detail` (`GET /user/{user_id}/membership/{group_id}`), `membership_score_list`, `store_membership_list`, `membership_brand_list`, `membership_group_detail`
  - `point_list` (`GET /user/{user_id}/point/list`), `point_history` (`GET /user/{user_id}/point/{point_id}/`), `point_expiration`, `transfer_points`
  - `coupon_summary`, `voucher_summary`, `coupon_list` (`GET /user/{user_id}/couponShallowList`), `voucher_list`, `claim_code`
- **Platform / Brands / Location**
  - `brands` (`GET /brands`)
  - `brand_info` (`GET /brand/info`)
  - `search_brands` (`POST /search/brand`) — supports keyword, coordinates, and city/area filters
  - `city_area_list` (`GET /platform/cityAreaList`)
  - `banner_list` (`GET /platform/bannerList`)
  - `geo_address_list` (`GET /platform/geoAddressList`) — address geocoding to lat/lng
  - `check_address_distance` (`POST /platform/checkAddressDistance`)
- **Stores**
  - `stores_by_position` (`GET /store/listByPosition`)
  - `stores_by_position_new` (`GET /store/listByPositionNew`) — supports `distance_km` filter
  - `stores_by_default` (`GET /store/listByDefault`)
  - `pinned_stores` (`GET /store/listByPin`)
  - `store_info` (`GET /store/{store_id}/info`)
- **Menu / Products**
  - `menu_version` (`GET /store/{store_id}/onShelfMenuVer`)
  - `on_shelf_menu` (`GET /store/{store_id}/onShelfMenu`) — decodes schema-indexed columnar menu into typed `MenuCategory`, `MenuProduct`, `MenuAdjust`, `MenuOption`, `MenuBlock`, `MenuCombine`, `MenuGroup`
  - `product_images` (`GET /store/{store_id}/productImages`)
  - `product_settings` (`GET /store/{store_id}/productSetting`)
- **Cart / Orders**
  - `cart_amount` (`GET /carts/amount`), `cart_list` (`POST /carts/list`)
  - `create_cart` (`POST /carts/item`), `add_cart_product` (`POST /carts/{order_id}/productItem`), `update_cart_product` (`PUT /carts/{order_id}/productItem/{item_set_uid}`), `delete_cart_product` (`DELETE /carts/{order_id}/productItem/{item_set_uid}`), `delete_cart` (`DELETE /carts/{order_id}`)
  - `order_list` (`GET /order/list`), `order_info` (`GET /order/{order_id}/info`)
  - `update_order_info` (`PUT /order/{order_id}/infoCouponFlow`)
  - `submit_order` (`POST /order/productCouponFlow`)
  - `start_trade` (`POST /order/{order_id}/startTrade`), `void_trade` (`POST /order/{order_id}/voidTrade`)
  - `cancel_order` (`PUT /order/{order_id}/cancelTest`)

## Running Tests

```bash
# Unit tests
cargo test

# Live public API integration test
cargo test -- --ignored live_public_store_and_menu_apis --nocapture

# Live login + user info test
NIDIN_PHONE=09xxxxxxxx NIDIN_PASSWORD=xxxx cargo test -- --ignored live_login_and_user_info --nocapture
```

## License

Licensed under the [MIT License](./LICENSE). See [DISCLAIMER.md](./DISCLAIMER.md) for usage risks and legal notices.
