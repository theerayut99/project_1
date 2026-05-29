use actix_web::web;

use crate::handlers;

pub fn configure(cfg: &mut web::ServiceConfig) {
    tracing::info!("Configuring routes");

    cfg.service(
        web::scope("/api")
            .service(
                web::scope("/auth")
                    .route("/register", web::post().to(handlers::register))
                    .route("/login", web::post().to(handlers::login)),
            )
            .service(
                web::scope("/users")
                    .route("/profile", web::get().to(handlers::get_profile))
                    .route("/profile", web::put().to(handlers::update_profile)),
            )
            .service(
                web::scope("/admin")
                    .route("/users", web::get().to(handlers::list_users))
                    .route("/users/{id}", web::delete().to(handlers::delete_user_by_id)),
            ),
    )
    .route("/health", web::get().to(handlers::health));

    tracing::info!("Routes configured successfully");
}
