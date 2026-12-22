# nidin-mcp

English | [繁體中文](./README-TW.md)

Unofficial Rust workspace for the [Nidin (`order.nidin.shop`)](https://order.nidin.shop/) shopper API SDK and MCP server.

> **Disclaimer**: This is an unofficial open-source project. Please read [DISCLAIMER.md](./DISCLAIMER.md) before use. Placing or cancelling orders through AI/MCP affects real stores—enable human approval in your MCP client and keep your local `session.json` file private.

## Crates

- `crates/nidin-sdk`: Async Rust SDK for Nidin shopper v2 API (`https://loctw-service-api.nidin.shop/shopper/v2`).
- `crates/nidin-mcp`: Stdio MCP server (`nidin-mcp` binary) exposing 35 Nidin tools with automatic 30-day session persistence (`~/.config/nidin-mcp/session.json` on Linux, `~/Library/Application Support/nidin-mcp/session.json` on macOS, `%APPDATA%\nidin-mcp\session.json` on Windows, overridable via `NIDIN_SESSION_PATH`).

## Supported APIs (`nidin-sdk`)

- **Auth / Profile**
  - `login_web` / `login_with_phone` (`POST /user/loginWeb`) — automatically stores `MC-API-Token` & `MC-API-User`, supports `Session` JSON persistence & automatic `token_need_replace` refresh (`GET /user/{user_id}/replaceToken`)
  - `logout_web` (`POST /user/{user_id}/logoutWeb`)
  - `user_info` / `user_info_by_id` (`GET /user/{user_id}/info`), `update_user_info` (`PUT /user/{user_id}/info`)
  - `favorite_carriers` (`GET /user/{user_id}/favorite/carrier`), `unread_notification_total` (`GET /notification/unReadTotal`)
  - `favorite_stores`, `add_favorite_store`, `remove_favorite_store` (`GET/PUT/DELETE /user/{user_id}/favorite/store`)
  - `favorite_addresses` (`GET /user/{user_id}/favorite/address`), `ordered_addresses` (`GET /user/listOrderedAddress`)
- **Membership / Points / Coupons**
  - `membership_list`, `membership_detail`, `membership_score_list`, `store_membership_list`, `membership_brand_list`, `membership_group_detail`
  - `point_list`, `point_history`, `point_expiration`, `transfer_points`
  - `coupon_summary`, `voucher_summary`, `coupon_list`, `voucher_list`, `claim_code`
- **Platform / Brands / Location**
  - `brands`, `brand_info`, `search_brands` (supports keyword, coordinates, and city/area filters)
  - `city_area_list`, `banner_list`
  - `geo_address_list` (address geocoding to lat/lng), `check_address_distance`
- **Stores**
  - `stores_by_position`, `stores_by_position_new` (supports `distance_km` radius filter), `stores_by_default`, `pinned_stores`, `store_info`
- **Menu / Products**
  - `menu_version`, `on_shelf_menu` (decodes schema-indexed columnar menu into typed `MenuCategory`, `MenuProduct`, `MenuAdjust`, `MenuOption`, `MenuBlock`, `MenuCombine`, `MenuGroup`), `product_images`, `product_settings`
- **Cart / Orders**
  - `cart_amount`, `cart_list`, `create_cart`, `add_cart_product`, `update_cart_product`, `delete_cart_product`, `delete_cart`
  - `order_list`, `order_info`, `update_order_info`, `submit_order`, `start_trade`, `check_trade`, `void_trade`, `cancel_order`
- **Group buy**
  - `convert_to_group_buy`, `group_buy_brief`, `group_buy_info`, `update_group_buying_status`

## Building & Prebuilt Binaries

Prebuilt binaries for **macOS** (`arm64` / `x86_64`), **Linux** (`x86_64`), and **Windows** (`x86_64`) are built via GitHub Actions (`.github/workflows/ci.yml` and `.github/workflows/release.yml` on `v*` tags).

**MCPB** bundles for one-click installation in Claude Desktop are also produced: `nidin-mcp-macos.mcpb` (universal), `nidin-mcp-windows-x86_64.mcpb` and `nidin-mcp-linux-x86_64.mcpb`. The bundles are unsigned, so the OS may show a security warning.

To build from source:

```bash
cargo build --release -p nidin-mcp
```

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

## Running Tests

```bash
# Unit tests
cargo test --workspace

# Live public API integration test
cargo test -p nidin-sdk -- --ignored live_public_store_and_menu_apis --nocapture

# Live login + user/member info test
NIDIN_PHONE=09xxxxxxxx NIDIN_PASSWORD=xxxx cargo test -p nidin-sdk -- --ignored live_login_and_user_info --nocapture
```

## License

Licensed under the [MIT License](./LICENSE). See [DISCLAIMER.md](./DISCLAIMER.md) for usage risks and legal notices.
