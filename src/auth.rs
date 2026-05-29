use bcrypt::{hash, verify, DEFAULT_COST};
use chrono::Utc;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};

use crate::config::Config;
use crate::errors::AppError;
use crate::models::Claims;

pub fn hash_password(password: &str) -> Result<String, AppError> {
    tracing::info!("Hashing password");
    let hashed = hash(password, DEFAULT_COST)?;
    tracing::info!("Password hashed successfully");
    Ok(hashed)
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, AppError> {
    tracing::info!("Verifying password");
    let valid = verify(password, hash)?;
    if valid {
        tracing::info!("Password verified successfully");
    } else {
        tracing::warn!("Password verification failed");
    }
    Ok(valid)
}

pub fn create_jwt(user_id: &str, role: &str, config: &Config) -> Result<String, AppError> {
    tracing::info!(user_id = user_id, "Creating JWT token");
    let now = Utc::now();
    let expiration = now + chrono::Duration::hours(config.jwt_expiration_hours);

    let claims = Claims {
        sub: user_id.to_string(),
        role: role.to_string(),
        exp: expiration.timestamp() as usize,
        iat: now.timestamp() as usize,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.jwt_secret.as_bytes()),
    )?;

    tracing::info!(user_id = user_id, "JWT token created successfully");
    Ok(token)
}

pub fn validate_jwt(token: &str, secret: &str) -> Result<Claims, AppError> {
    tracing::info!("Validating JWT token");
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )?;

    tracing::info!(user_id = %token_data.claims.sub, "JWT token validated successfully");
    Ok(token_data.claims)
}
