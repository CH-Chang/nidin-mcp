# API 端點與驗證狀態

Base URL：`https://loctw-service-api.nidin.shop/shopper/v2`

驗證 header：`MC-API-Token`、`MC-API-User`

最後驗證日期：2026-12-22

## 驗證狀態

| 狀態 | 說明 |
|---|---|
| ✅ SDK 實測 | 由 Rust SDK 實際呼叫，回應解析成功 |
| 🌐 網頁實測 | 在已登入的網頁送出相同請求，回應型別與 SDK model 相符 |
| 🔎 僅比對原始碼 | 只與網頁前端 JS 比對，未實際成功執行 |

64 個公開方法的 HTTP 方法、路徑與請求欄位皆已和網頁前端 JS 比對。

## 登入與個人資料

| SDK 方法 | 端點 | 狀態 | 備註 |
|---|---|---|---|
| `login_web`、`login_with_phone` | `POST /user/loginWeb` | 🌐 | 擷取真實登入流量比對 |
| `logout_web` | `POST /user/{user_id}/logoutWeb` | 🌐 | SDK 僅以無效 token 確認請求可送達 |
| `replace_token` | `GET /user/{user_id}/replaceToken` | 🔎 | |
| `user_info`、`user_info_by_id` | `GET /user/{user_id}/info` | ✅ | |
| `update_user_info` | `PUT /user/{user_id}/info` | 🔎 | 會修改個人資料 |
| `favorite_carriers` | `GET /user/{user_id}/favorite/carrier` | 🌐 | |
| `unread_notification_total` | `GET /notification/unReadTotal` | 🌐 | |
| `favorite_stores` | `GET /user/{user_id}/favorite/store` | ✅ | |
| `add_favorite_store` | `PUT /user/{user_id}/favorite/store/{store_id}` | 🔎 | SDK 僅以無效 token 確認請求可送達 |
| `remove_favorite_store` | `DELETE /user/{user_id}/favorite/store/{store_id}` | 🔎 | SDK 僅以無效 token 確認請求可送達 |
| `favorite_addresses` | `GET /user/{user_id}/favorite/address` | ✅ | |
| `ordered_addresses` | `GET /user/listOrderedAddress` | ✅ | |

## 會員、點數與優惠券

| SDK 方法 | 端點 | 狀態 | 備註 |
|---|---|---|---|
| `membership_list` | `GET /user/{user_id}/membership/list` | ✅ | |
| `membership_detail` | `GET /user/{user_id}/membership/{membership_group_id}` | ✅ | |
| `membership_score_list` | `GET /user/{user_id}/membership/{membership_group_id}/score/list` | 🌐 | |
| `store_membership_list` | `GET /user/{user_id}/storeMembership/{brand_id}/list` | 🔎 | |
| `membership_brand_list` | `GET /membership/brandList` | ✅ | |
| `membership_group_detail` | `GET /membership/group/{group_id}` | 🌐 | |
| `point_list` | `GET /user/{user_id}/point/list` | ✅ | |
| `point_history` | `GET /user/{user_id}/point/{point_id}/` | ✅ | |
| `point_expiration` | `GET /user/{user_id}/point/{point_id}/expiration` | ✅ | |
| `transfer_points` | `POST /user/{user_id}/point/{point_id}/transfer` | 🔎 | 會轉出點數 |
| `coupon_summary` | `GET /user/{user_id}/couponSummary` | ✅ | |
| `voucher_summary` | `GET /user/{user_id}/voucherSummary` | 🌐 | |
| `coupon_list` | `GET /user/{user_id}/couponShallowList` | ✅ | 測試帳號無資料，僅驗證外層結構 |
| `voucher_list` | `GET /user/{user_id}/voucherProductList` | 🌐 | 測試帳號無資料，僅驗證外層結構 |
| `claim_code` | `POST /user/{user_id}/claimCode/virtual/claim` | 🔎 | 會兌換序號 |

## 品牌與定位

| SDK 方法 | 端點 | 狀態 | 備註 |
|---|---|---|---|
| `brands` | `GET /brands` | ✅ | |
| `brand_info` | `GET /brand/info` | ✅ | |
| `search_brands` | `POST /search/brand` | ✅ | |
| `city_area_list` | `GET /platform/cityAreaList` | ✅ | |
| `banner_list` | `GET /platform/bannerList` | 🌐 | |
| `geo_address_list` | `GET /platform/geoAddressList` | ✅ | |
| `check_address_distance` | `POST /platform/checkAddressDistance` | 🔎 | |

## 門市

| SDK 方法 | 端點 | 狀態 | 備註 |
|---|---|---|---|
| `stores_by_position` | `GET /store/listByPosition` | ✅ | |
| `stores_by_position_new` | `GET /store/listByPositionNew` | ✅ | |
| `stores_by_default` | `GET /store/listByDefault` | 🌐 | |
| `pinned_stores` | `GET /store/listByPin` | 🌐 | |
| `store_info` | `GET /store/{store_id}/info` | ✅ | |

## 菜單

| SDK 方法 | 端點 | 狀態 | 備註 |
|---|---|---|---|
| `menu_version` | `GET /store/{store_id}/onShelfMenuVer` | ✅ | |
| `on_shelf_menu` | `GET /store/{store_id}/onShelfMenu` | ✅ | |
| `product_images` | `GET /store/{store_id}/productImages` | ✅ | |
| `product_settings` | `GET /store/{store_id}/productSetting` | ✅ | |

## 購物車

| SDK 方法 | 端點 | 狀態 | 備註 |
|---|---|---|---|
| `cart_amount` | `GET /carts/amount` | 🌐 | |
| `cart_list` | `POST /carts/list` | ✅ | |
| `create_cart` | `POST /carts/item` | ✅ | 單品與套餐皆已測試 |
| `add_cart_product` | `POST /carts/{order_id}/productItem` | ✅ | |
| `update_cart_product` | `PUT /carts/{order_id}/productItem/{item_set_uid}` | 🌐 | |
| `delete_cart_product` | `DELETE /carts/{order_id}/productItem/{item_set_uid}` | 🌐 | |
| `delete_cart` | `DELETE /carts/{order_id}` | ✅ | |

單品必須帶 `combine_id`、`options`、`adjusts`，`options` 固定為 `[]`。每個 `option_id` 都必須屬於所選的 `combine_id`。

| 錯誤碼 | 原因 |
|---|---|
| `40011` | 商品缺少 `combine_id`、`options` 或 `adjusts` |
| `40035` | 選項與 `combine_id` 不相容 |

## 揪團

| SDK 方法 | 端點 | 狀態 | 備註 |
|---|---|---|---|
| `create_cart` | `POST /carts/item` | ✅ | 以 `CreateCartRequest::group_buy` 建立空團，回傳 `sharing_code` |
| `convert_to_group_buy` | `POST /carts/{order_id}/toGroupBuy` | ✅ | 將購物車轉為揪團 |
| `group_buy_brief` | `GET /groupBuy/{share_code}/brief` | 🌐 | 直接呼叫端點確認回應結構 |
| `group_buy_info` | `GET /groupBuy/{share_code}/info` | 🌐 | 直接呼叫端點確認回應結構 |
| `update_group_buying_status` | `PUT /order/{order_id}/groupBuyingStatus` | ✅ | `10` 開放，`20` 關閉 |

分享連結為 `https://order.nidin.shop/gb/menu/{store_id}/{share_code}`。團員訂單在 `order_info` 的 `group_buy_follower_order_list`，尚未以真實團員資料測試。團長送單前必須先關閉揪團，`order_type` 為 `2`。

## 訂單與付款

| SDK 方法 | 端點 | 狀態 | 備註 |
|---|---|---|---|
| `order_list` | `GET /order/list` | ✅ | 必須帶 `status[]`，否則回傳 HTTP 400、錯誤碼 `1101` |
| `order_info` | `GET /order/{order_id}/info` | ✅ | |
| `update_order_info` | `PUT /order/{order_id}/infoCouponFlow` | 🌐 | 測試自取時間與付款方式 |
| `submit_order` | `POST /order/productCouponFlow` | 🌐 | 以 LINE Pay 訂單測試，會送出正式訂單 |
| `start_trade` | `POST /order/{order_id}/startTrade` | ✅ | 以 LINE Pay 測試，會建立付款交易 |
| `check_trade` | `GET /order/{order_id}/checkTrade/{trade_no}` | ✅ | `trade_status` 為 `0` 表示等待付款，非 `0` 不代表付款成功 |
| `void_trade` | `POST /order/{order_id}/voidTrade` | ✅ | 作廢後訂單退回購物車，可再用 `delete_cart` 刪除 |
| `cancel_order` | `PUT /order/{order_id}/cancelTest` | 🔎 | 會取消訂單 |

付款中的訂單 `status` 為 `2`、`payment_status` 為 `12`，付款完成的訂單 `payment_status` 為 `13`。

付款完成的判斷來自真實的 LINE Pay 歷史訂單，前端 JS 沒有定義這個代碼。

## LINE Pay 付款流程

| 步驟 | SDK 方法 | 端點 | 狀態 |
|---|---|---|---|
| 產生 QR code 內容 | `LinePayTrade::app_url` | `http://line.me/R/pay/payment/{transactionReserveId}` | ✅ |
| 查詢付款授權 | `LinePayTrade::status` | `GET https://web-pay.line.me/web/payment/check/{transactionReserveId}` | ✅ |
| 確認付款 | `LinePayTrade::confirm` | `GET {confirmUrl}` | 🔎 |

`transactionReserveId` 來自 `trade_url`。`returnCode` 為 `0000` 表示等待付款，`0110` 表示已授權並附上 `confirmUrl`。LINE Pay 網頁會在授權後開啟 `confirmUrl`，不經過網頁付款時必須自行呼叫。

## 代碼

| `delivery_type` | 說明 |
|---|---|
| `1` | 自取 |
| `2` | 內用 |
| `3` | 外送 |
| `4` | 外帶 |
| `21` | 掃碼點餐 |

| `trade_type` | 說明 | `startTrade` |
|---|---|---|
| `1` | 到店付款 | 不需要 |
| `701` | iPASS MONEY | 跳轉付款頁 |
| `706` | 信用卡 | 需要 `card_id` 或 `prime` |
| `707` | LINE Pay | 跳轉付款頁 |
| `710` | 信用卡 | 跳轉付款頁，可帶 `card_id` |
| `713` | 台灣Pay | 跳轉付款頁 |
| `716` | 全盈+PAY | 跳轉付款頁 |
| `717` | 悠遊付 | 跳轉付款頁 |
| `718` | Pi 拍錢包 | 跳轉付款頁 |
| `719` | 全支付 | 跳轉付款頁 |
| `720` | icash Pay | 跳轉付款頁 |
| `908` | 街口支付 | 跳轉付款頁 |
| `909` | 遠傳電信代收 | 需要 `pay_phone` 或 `fetdpay_id` |

門市可用的付款方式以 `store_info` 的 `trade_types` 為準。
