use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::auth;
use crate::config::Config;
use crate::db;
use crate::errors::AppError;
use crate::middleware::auth as auth_mw;
use crate::models::{
    AuthResponse, Claims, LoginRequest, RegisterRequest, UpdateProfileRequest, UserPublic,
};

pub async fn register(
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    body: web::Json<RegisterRequest>,
) -> Result<HttpResponse, AppError> {
    tracing::info!(
        username = %body.username,
        email = %body.email,
        "Register request received"
    );

    if body.username.trim().is_empty()
        || body.email.trim().is_empty()
        || body.password.trim().is_empty()
    {
        tracing::warn!("Registration failed: empty fields");
        return Err(AppError::BadRequest("All fields are required".to_string()));
    }

    if body.password.len() < 8 {
        tracing::warn!("Registration failed: password too short");
        return Err(AppError::BadRequest(
            "Password must be at least 8 characters".to_string(),
        ));
    }

    if db::find_user_by_email(&pool, &body.email).await?.is_some() {
        tracing::warn!(email = %body.email, "Registration failed: email already exists");
        return Err(AppError::BadRequest("Email already registered".to_string()));
    }

    let password_hash = auth::hash_password(&body.password)?;
    let user = db::create_user(&pool, &body.username, &body.email, &password_hash, "user").await?;
    let token = auth::create_jwt(&user.id.to_string(), &user.role, &config)?;

    tracing::info!(user_id = %user.id, "User registered successfully");
    Ok(HttpResponse::Created().json(AuthResponse {
        token,
        user: UserPublic::from(user),
    }))
}

pub async fn login(
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    body: web::Json<LoginRequest>,
) -> Result<HttpResponse, AppError> {
    tracing::info!(email = %body.email, "Login request received");

    let user = db::find_user_by_email(&pool, &body.email)
        .await?
        .ok_or_else(|| {
            tracing::warn!(email = %body.email, "Login failed: user not found");
            AppError::Unauthorized("Invalid email or password".to_string())
        })?;

    let valid = auth::verify_password(&body.password, &user.password_hash)?;
    if !valid {
        tracing::warn!(email = %body.email, "Login failed: invalid password");
        return Err(AppError::Unauthorized(
            "Invalid email or password".to_string(),
        ));
    }

    let token = auth::create_jwt(&user.id.to_string(), &user.role, &config)?;

    tracing::info!(user_id = %user.id, "User logged in successfully");
    Ok(HttpResponse::Ok().json(AuthResponse {
        token,
        user: UserPublic::from(user),
    }))
}

pub async fn get_profile(
    pool: web::Data<PgPool>,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    let claims = extract_claims_from_request(&req)?;
    tracing::info!(user_id = %claims.sub, "Get profile request received");

    let user_id: Uuid = claims.sub.parse().map_err(|_| {
        tracing::error!(user_id = %claims.sub, "Invalid user ID in token");
        AppError::Internal("Invalid user ID".to_string())
    })?;

    let user = db::find_user_by_id(&pool, user_id).await?.ok_or_else(|| {
        tracing::warn!(user_id = %claims.sub, "User not found");
        AppError::NotFound("User not found".to_string())
    })?;

    tracing::info!(user_id = %user.id, "Profile retrieved successfully");
    Ok(HttpResponse::Ok().json(UserPublic::from(user)))
}

pub async fn update_profile(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    body: web::Json<UpdateProfileRequest>,
) -> Result<HttpResponse, AppError> {
    let claims = extract_claims_from_request(&req)?;
    tracing::info!(user_id = %claims.sub, "Update profile request received");

    let user_id: Uuid = claims.sub.parse().map_err(|_| {
        tracing::error!(user_id = %claims.sub, "Invalid user ID in token");
        AppError::Internal("Invalid user ID".to_string())
    })?;

    let user = db::update_user(
        &pool,
        user_id,
        body.username.as_deref(),
        body.email.as_deref(),
    )
    .await?;

    tracing::info!(user_id = %user.id, "Profile updated successfully");
    Ok(HttpResponse::Ok().json(UserPublic::from(user)))
}

pub async fn list_users(
    pool: web::Data<PgPool>,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    let claims = extract_claims_from_request(&req)?;
    auth_mw::require_role(&claims, "admin")?;

    tracing::info!(admin_id = %claims.sub, "List users request received");

    let users = db::list_users(&pool).await?;
    let public_users: Vec<UserPublic> = users.into_iter().map(UserPublic::from).collect();

    tracing::info!(count = public_users.len(), "Users listed successfully");
    Ok(HttpResponse::Ok().json(public_users))
}

pub async fn delete_user_by_id(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let claims = extract_claims_from_request(&req)?;
    auth_mw::require_role(&claims, "admin")?;

    let user_id = path.into_inner();
    tracing::info!(admin_id = %claims.sub, target_user_id = %user_id, "Delete user request received");

    db::delete_user(&pool, user_id).await?;

    tracing::info!(user_id = %user_id, "User deleted successfully");
    Ok(HttpResponse::Ok().json(serde_json::json!({"message": "User deleted"})))
}

pub async fn health() -> HttpResponse {
    tracing::info!("Health check request received");
    HttpResponse::Ok().json(serde_json::json!({"status": "ok"}))
}

fn extract_claims_from_request(req: &HttpRequest) -> Result<Claims, AppError> {
    let auth_header = req
        .headers()
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| {
            tracing::warn!("Missing Authorization header");
            AppError::Unauthorized("Missing authorization header".to_string())
        })?;

    let token = auth_header.strip_prefix("Bearer ").ok_or_else(|| {
        tracing::warn!("Invalid Authorization header format");
        AppError::Unauthorized("Invalid authorization header format".to_string())
    })?;

    let config = req
        .app_data::<actix_web::web::Data<Config>>()
        .ok_or_else(|| {
            tracing::error!("Config not found in app data");
            AppError::Internal("Server configuration error".to_string())
        })?;

    auth::validate_jwt(token, &config.jwt_secret)
}
