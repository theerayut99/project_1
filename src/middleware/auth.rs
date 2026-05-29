use actix_web::dev::ServiceRequest;
use actix_web::web::Data;

use crate::config::Config;
use crate::errors::AppError;
use crate::models::Claims;

pub fn extract_claims(req: &ServiceRequest) -> Result<Claims, AppError> {
    tracing::info!("Extracting JWT claims from request");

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

    let config = req.app_data::<Data<Config>>().ok_or_else(|| {
        tracing::error!("Config not found in app data");
        AppError::Internal("Server configuration error".to_string())
    })?;

    let claims = crate::auth::validate_jwt(token, &config.jwt_secret)?;
    tracing::info!(user_id = %claims.sub, "Claims extracted successfully");
    Ok(claims)
}

pub fn require_role(claims: &Claims, required_role: &str) -> Result<(), AppError> {
    tracing::info!(
        user_id = %claims.sub,
        user_role = %claims.role,
        required_role = required_role,
        "Checking role authorization"
    );

    if required_role == "admin" && claims.role != "admin" {
        tracing::warn!(
            user_id = %claims.sub,
            user_role = %claims.role,
            "Access denied: insufficient role"
        );
        return Err(AppError::Forbidden("Admin access required".to_string()));
    }

    tracing::info!(user_id = %claims.sub, "Role check passed");
    Ok(())
}
