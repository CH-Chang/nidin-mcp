use nidin_sdk::NidinClient;
use nidin_sdk::models::platform::SearchBrandRequest;
use nidin_sdk::models::store::{StorePositionNewQuery, StorePositionQuery};

#[test]
fn session_management_works() {
    let client = NidinClient::new().unwrap();
    assert!(client.session().is_none());

    client.set_session(12345, "test-token");
    let session = client.session().unwrap();
    assert_eq!(session.user_id, 12345);
    assert_eq!(session.token, "test-token");

    client.clear_session();
    assert!(client.session().is_none());
}

#[tokio::test]
#[ignore = "hits live order.nidin.shop API"]
async fn live_public_store_and_menu_apis() {
    let client = NidinClient::new().unwrap();

    let brands = client.brands().await.unwrap();
    assert!(!brands.is_empty(), "expected non-empty brands");

    let searched = client
        .search_brands(&SearchBrandRequest::new("COMEBUY"))
        .await
        .unwrap();
    assert!(!searched.is_empty(), "expected COMEBUY search results");

    let brand_info = client.brand_info("comebuytea").await.unwrap();
    assert_eq!(brand_info.brand_code, "comebuytea");

    let cities = client.city_area_list().await.unwrap();
    assert!(!cities.is_empty(), "expected non-empty cities");

    let geo = client
        .geo_address_list("桃園市中壢區中大路300號")
        .await
        .unwrap();
    assert!(!geo.is_empty(), "expected geocoded addresses");
    let lat = geo[0].latitude.expect("expected latitude");
    let lng = geo[0].longitude.expect("expected longitude");

    let nearby_new = StorePositionNewQuery::nearby(lat, lng)
        .with_brand_code("comebuytea")
        .with_distance_km(5)
        .with_pagination(1, 5);
    let stores_new = client.stores_by_position_new(&nearby_new).await.unwrap();
    assert!(!stores_new.list.is_empty(), "expected nearby stores within 5km");

    let query = StorePositionQuery::nearby(lat, lng)
        .with_brand_code("comebuytea")
        .with_pagination(1, 5);
    let stores = client.stores_by_position(&query).await.unwrap();
    assert!(!stores.list.is_empty(), "expected nearby stores");

    let store_id = stores.list[0].id;
    let info = client.store_info(store_id).await.unwrap();
    assert_eq!(info.id, store_id);

    let ver = client.menu_version(store_id).await.unwrap();
    assert!(ver.menu_id > 0);

    let menu = client.on_shelf_menu(store_id).await.unwrap();
    assert!(!menu.categories.is_empty(), "expected categories");
    assert!(!menu.products.is_empty(), "expected products");

    let first_cat = &menu.categories[0];
    let cat_products = menu.category_products(first_cat);
    assert!(!cat_products.is_empty(), "expected products in first category");

    let first_product = cat_products[0];
    let adjusts = menu.product_adjusts(first_product);
    println!(
        "Store {} ({}): category={} product={} price={:?} adjusts={}",
        info.name,
        info.id,
        first_cat.name,
        first_product.name,
        first_product.price,
        adjusts.len()
    );

    let _images = client.product_images(store_id).await.unwrap();
    let _settings = client.product_settings(store_id).await.unwrap();
}

#[tokio::test]
#[ignore = "requires NIDIN_PHONE and NIDIN_PASSWORD env vars"]
async fn live_login_and_user_info() {
    let phone = std::env::var("NIDIN_PHONE").expect("NIDIN_PHONE not set");
    let password = std::env::var("NIDIN_PASSWORD").expect("NIDIN_PASSWORD not set");

    let client = NidinClient::new().unwrap();
    let login = client.login_with_phone(phone, password).await.unwrap();
    assert!(!login.token.is_empty());

    let user = client.user_info().await.unwrap();
    assert_eq!(user.user_id, login.user_id);

    let _fav_stores = client.favorite_stores().await.unwrap();
    let _fav_addrs = client.favorite_addresses().await.unwrap();
    let _ordered_addrs = client.ordered_addresses().await.unwrap();
}
