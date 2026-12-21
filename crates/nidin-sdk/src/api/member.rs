use serde_json::Value;

use crate::client::NidinClient;
use crate::error::Result;
use crate::models::member::{
    ClaimCodeRequest, CouponListQuery, CouponListResponse, CouponSummaryResponse,
    MembershipBrandListResponse, MembershipDetailResponse, MembershipGroupDetailResponse,
    MembershipListQuery, MembershipListResponse, MembershipScoreListResponse, MembershipScoreQuery,
    PointExpirationResponse, PointHistoryQuery, PointHistoryResponse, PointListQuery,
    PointListResponse, TransferPointsRequest, VoucherListResponse, VoucherSummaryResponse,
};

impl NidinClient {
    pub async fn membership_list(
        &self,
        query: &MembershipListQuery,
    ) -> Result<MembershipListResponse> {
        let session = self.require_session()?;
        self.get_with_query(
            &format!("/user/{}/membership/list", session.user_id),
            query,
        )
        .await
    }

    pub async fn membership_detail(
        &self,
        membership_group_id: u64,
    ) -> Result<MembershipDetailResponse> {
        let session = self.require_session()?;
        self.get(&format!(
            "/user/{}/membership/{membership_group_id}",
            session.user_id
        ))
        .await
    }

    pub async fn membership_score_list(
        &self,
        membership_group_id: u64,
        query: &MembershipScoreQuery,
    ) -> Result<MembershipScoreListResponse> {
        let session = self.require_session()?;
        self.get_with_query(
            &format!(
                "/user/{}/membership/{membership_group_id}/score/list",
                session.user_id
            ),
            query,
        )
        .await
    }

    pub async fn store_membership_list(&self, brand_id: u64) -> Result<Value> {
        let session = self.require_session()?;
        self.get(&format!(
            "/user/{}/storeMembership/{brand_id}/list",
            session.user_id
        ))
        .await
    }

    pub async fn membership_brand_list(
        &self,
        brand_id: Option<u64>,
    ) -> Result<MembershipBrandListResponse> {
        match brand_id {
            Some(id) => {
                self.get_with_query("/membership/brandList", &[("brand_id", id)])
                    .await
            }
            None => self.get("/membership/brandList").await,
        }
    }

    pub async fn membership_group_detail(
        &self,
        group_id: u64,
    ) -> Result<MembershipGroupDetailResponse> {
        self.get(&format!("/membership/group/{group_id}")).await
    }

    pub async fn point_list(&self, query: &PointListQuery) -> Result<PointListResponse> {
        let session = self.require_session()?;
        self.get_with_query(&format!("/user/{}/point/list", session.user_id), query)
            .await
    }

    pub async fn point_history(
        &self,
        point_id: u64,
        query: &PointHistoryQuery,
    ) -> Result<PointHistoryResponse> {
        let session = self.require_session()?;
        self.get_with_query(
            &format!("/user/{}/point/{point_id}/", session.user_id),
            query,
        )
        .await
    }

    pub async fn point_expiration(&self, point_id: u64) -> Result<PointExpirationResponse> {
        let session = self.require_session()?;
        self.get(&format!(
            "/user/{}/point/{point_id}/expiration",
            session.user_id
        ))
        .await
    }

    pub async fn transfer_points(
        &self,
        point_id: u64,
        req: &TransferPointsRequest,
    ) -> Result<Value> {
        let session = self.require_session()?;
        self.post_json(
            &format!("/user/{}/point/{point_id}/transfer", session.user_id),
            req,
        )
        .await
    }

    pub async fn coupon_summary(&self, state: Option<&str>) -> Result<CouponSummaryResponse> {
        let session = self.require_session()?;
        let path = format!("/user/{}/couponSummary", session.user_id);
        match state {
            Some(s) => self.get_with_query(&path, &[("state", s)]).await,
            None => self.get(&path).await,
        }
    }

    pub async fn voucher_summary(&self, state: Option<&str>) -> Result<VoucherSummaryResponse> {
        let session = self.require_session()?;
        let path = format!("/user/{}/voucherSummary", session.user_id);
        match state {
            Some(s) => self.get_with_query(&path, &[("state", s)]).await,
            None => self.get(&path).await,
        }
    }

    pub async fn coupon_list(&self, query: &CouponListQuery) -> Result<CouponListResponse> {
        let session = self.require_session()?;
        self.get_with_query(
            &format!("/user/{}/couponShallowList", session.user_id),
            query,
        )
        .await
    }

    pub async fn voucher_list(&self, query: &CouponListQuery) -> Result<VoucherListResponse> {
        let session = self.require_session()?;
        self.get_with_query(
            &format!("/user/{}/voucherProductList", session.user_id),
            query,
        )
        .await
    }

    pub async fn claim_code(&self, claim_code: impl Into<String>) -> Result<Value> {
        let session = self.require_session()?;
        let req = ClaimCodeRequest {
            claim_code: claim_code.into(),
        };
        self.post_json(
            &format!("/user/{}/claimCode/virtual/claim", session.user_id),
            &req,
        )
        .await
    }
}
