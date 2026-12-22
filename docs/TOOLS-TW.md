# MCP 工具列表

`nidin-mcp` 共提供 35 個工具。各 API 端點的驗證狀態請見 [API 端點與驗證狀態](./API-TW.md)。

最後驗證日期：2026-12-22

| 狀態 | 說明 |
|---|---|
| ✅ | 已透過 MCP 實際執行成功 |
| 🟡 | 部分情境已實測 |
| ⚠️ | 尚未透過 MCP 實際執行成功 |

## 帳號

| 工具 | 功能 | 狀態 |
|---|---|---|
| `nidin_login` | 用手機號碼和密碼登入，並保存登入狀態 | ⚠️ |
| `nidin_logout` | 登出並刪除本機的登入紀錄 | ⚠️ |
| `nidin_session_status` | 查看目前是否已登入 | ✅ |
| `nidin_user_info` | 查看個人資料 | ✅ |
| `nidin_update_user_info` | 修改個人資料 | ⚠️ |
| `nidin_user_favorites` | 查看常用店家、常用地址和訂過的地址 | ✅ |

## 找店

| 工具 | 功能 | 狀態 |
|---|---|---|
| `nidin_search_brands` | 用關鍵字搜尋品牌 | ✅ |
| `nidin_brand_info` | 查看品牌資訊 | ✅ |
| `nidin_find_stores` | 依位置找附近門市 | ✅ |
| `nidin_store_info` | 查看門市營業狀態、時間和付款方式 | ✅ |
| `nidin_geo_address` | 把地址轉成經緯度 | ✅ |
| `nidin_city_areas` | 列出縣市和行政區 | ✅ |

## 菜單

| 工具 | 功能 | 狀態 |
|---|---|---|
| `nidin_store_menu` | 查看菜單，或搜尋餐點的價格、甜度、冰塊等選項 | ✅ |
| `nidin_product_details` | 查看餐點圖片和補充說明 | ✅ |

## 會員優惠

| 工具 | 功能 | 狀態 |
|---|---|---|
| `nidin_memberships` | 列出會員卡 | ✅ |
| `nidin_membership_detail` | 查看單張會員卡詳情 | ✅ |
| `nidin_points` | 查看各品牌點數 | ✅ |
| `nidin_point_history` | 查看點數紀錄和到期日 | ✅ |
| `nidin_coupons` | 列出優惠券 | ✅ |
| `nidin_claim_code` | 用序號兌換優惠 | ⚠️ |

## 購物車

| 工具 | 功能 | 狀態 |
|---|---|---|
| `nidin_cart_list` | 列出購物車 | ✅ |
| `nidin_create_cart` | 建立購物車並加入餐點 | ✅ |
| `nidin_add_cart_product` | 在購物車加點 | ✅ |
| `nidin_delete_cart` | 刪除購物車 | ✅ |

## 揪團

| 工具 | 功能 | 狀態 |
|---|---|---|
| `nidin_start_group_buy` | 開團並取得分享連結 | ✅ |
| `nidin_group_buy_orders` | 查看每個人點了什麼和小計 | 🟡 |
| `nidin_set_group_buy_status` | 關團或重新開放 | ✅ |

`nidin_group_buy_orders` 尚未以真實團員資料測試，小計不含團員使用的優惠。

## 訂單

| 工具 | 功能 | 狀態 |
|---|---|---|
| `nidin_order_list` | 列出歷史訂單 | ✅ |
| `nidin_order_info` | 查看訂單明細 | ✅ |
| `nidin_update_order_info` | 設定取餐時間、取餐方式和付款方式 | ⚠️ |
| `nidin_submit_order` | 送出訂單 | ⚠️ |
| `nidin_cancel_order` | 取消已送出的訂單 | ⚠️ |

## 付款

| 工具 | 功能 | 狀態 |
|---|---|---|
| `nidin_start_payment` | 取得付款網址和 QR code | ✅ |
| `nidin_check_payment` | 查詢是否付款完成，並替 LINE Pay 完成確認 | 🟡 |
| `nidin_void_payment` | 作廢還沒付款的交易 | ✅ |

`nidin_check_payment` 已測試未付款與已付款的訂單，付款後的 LINE Pay 確認尚未測試。

## 尚未支援

- 修改或刪除購物車裡的單一餐點，SDK 已支援
- 加入別人的揪團
- 點數轉贈，SDK 已支援
- 信用卡付款
