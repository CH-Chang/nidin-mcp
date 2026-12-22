use serde_json::Value;

use crate::client::NidinClient;
use crate::error::Result;
use crate::models::order::{
    AddCartProductRequest, CartAmountResponse, CartListRequest, CartListResponse,
    CheckTradeResponse, CreateCartRequest, CreateCartResponse, OrderInfoResponse, OrderListQuery,
    OrderListResponse, StartTradeRequest, StartTradeResponse, SubmitOrderRequest,
    UpdateCartProductRequest,
};

impl NidinClient {
    pub async fn cart_amount(&self) -> Result<u64> {
        let _ = self.require_session()?;
        let resp: CartAmountResponse = self.get("/carts/amount").await?;
        Ok(resp.amount)
    }

    pub async fn cart_list(&self, req: &CartListRequest) -> Result<CartListResponse> {
        let _ = self.require_session()?;
        self.post_json("/carts/list", req).await
    }

    pub async fn create_cart(&self, req: &CreateCartRequest) -> Result<CreateCartResponse> {
        let _ = self.require_session()?;
        self.post_json("/carts/item", req).await
    }

    pub async fn add_cart_product(
        &self,
        order_id: u64,
        req: &AddCartProductRequest,
    ) -> Result<Value> {
        let _ = self.require_session()?;
        self.post_json(&format!("/carts/{order_id}/productItem"), req)
            .await
    }

    pub async fn update_cart_product(
        &self,
        order_id: u64,
        item_set_uid: &str,
        req: &UpdateCartProductRequest,
    ) -> Result<Value> {
        let _ = self.require_session()?;
        self.put_json(
            &format!("/carts/{order_id}/productItem/{item_set_uid}"),
            req,
        )
        .await
    }

    pub async fn delete_cart_product(&self, order_id: u64, item_set_uid: &str) -> Result<Value> {
        let _ = self.require_session()?;
        self.delete(&format!("/carts/{order_id}/productItem/{item_set_uid}"))
            .await
    }

    pub async fn delete_cart(&self, order_id: u64) -> Result<Value> {
        let _ = self.require_session()?;
        self.delete(&format!("/carts/{order_id}")).await
    }

    pub async fn order_list(&self, query: &OrderListQuery) -> Result<OrderListResponse> {
        let _ = self.require_session()?;
        let mut params: Vec<(String, String)> = vec![
            ("page".to_string(), query.page.max(1).to_string()),
            ("count".to_string(), query.count.max(1).to_string()),
            ("sort[]".to_string(), "order_time DESC".to_string()),
        ];
        for status in &query.statuses {
            params.push(("status[]".to_string(), status.to_string()));
        }
        if let Some(special) = query.special_status {
            params.push(("special_status".to_string(), special.to_string()));
        }
        if let Some(way) = query.order_way {
            params.push(("order_way".to_string(), way.to_string()));
        }
        if let Some(need_pay) = query.is_need_pay {
            params.push(("is_need_pay".to_string(), need_pay.to_string()));
        }
        if let Some(ref view) = query.integrate_order_view {
            params.push(("integrate_order_view".to_string(), view.clone()));
        }
        self.get_with_query("/order/list", &params).await
    }

    pub async fn order_info(&self, order_id: u64) -> Result<OrderInfoResponse> {
        let _ = self.require_session()?;
        self.get(&format!("/order/{order_id}/info")).await
    }

    pub async fn update_order_info(&self, order_id: u64, payload: &Value) -> Result<Value> {
        let _ = self.require_session()?;
        self.put_json(&format!("/order/{order_id}/infoCouponFlow"), payload)
            .await
    }

    pub async fn submit_order(&self, req: &SubmitOrderRequest) -> Result<Value> {
        let _ = self.require_session()?;
        self.post_json("/order/productCouponFlow", req).await
    }

    pub async fn start_trade(
        &self,
        order_id: u64,
        req: &StartTradeRequest,
    ) -> Result<StartTradeResponse> {
        let _ = self.require_session()?;
        self.post_json(&format!("/order/{order_id}/startTrade"), req)
            .await
    }

    pub async fn check_trade(&self, order_id: u64, trade_no: &str) -> Result<CheckTradeResponse> {
        let _ = self.require_session()?;
        self.get(&format!("/order/{order_id}/checkTrade/{trade_no}"))
            .await
    }

    pub async fn void_trade(&self, order_id: u64) -> Result<Value> {
        let _ = self.require_session()?;
        self.post_empty(&format!("/order/{order_id}/voidTrade"))
            .await
    }

    pub async fn cancel_order(&self, order_id: u64) -> Result<Value> {
        let _ = self.require_session()?;
        self.put_empty(&format!("/order/{order_id}/cancelTest"))
            .await
    }
}
