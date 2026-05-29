use actix_web::{test, web, App};
use sqlx::PgPool;

#[actix_web::test]
async fn test_health_endpoint() {
    let app = test::init_service(App::new().route(
        "/health",
        web::get().to(|| async {
            actix_web::HttpResponse::Ok().json(serde_json::json!({"status": "ok"}))
        }),
    ))
    .await;

    let req = test::TestRequest::get().uri("/health").to_request();
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), 200);
}
