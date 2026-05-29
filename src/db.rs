use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::AppError;
use crate::models::User;

pub async fn create_user(
    pool: &PgPool,
    username: &str,
    email: &str,
    password_hash: &str,
    role: &str,
) -> Result<User, AppError> {
    tracing::info!(username = username, email = email, "Creating new user");

    let user = sqlx::query_as::<_, User>(
        "INSERT INTO users (username, email, password_hash, role) VALUES ($1, $2, $3, $4) RETURNING *"
    )
    .bind(username)
    .bind(email)
    .bind(password_hash)
    .bind(role)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to create user");
        if let sqlx::Error::Database(ref db_err) = e {
            if db_err.code().as_deref() == Some("23505") {
                return AppError::BadRequest("Username or email already exists".to_string());
            }
        }
        AppError::Internal("Failed to create user".to_string())
    })?;

    tracing::info!(user_id = %user.id, "User created successfully");
    Ok(user)
}

pub async fn find_user_by_email(pool: &PgPool, email: &str) -> Result<Option<User>, AppError> {
    tracing::info!(email = email, "Finding user by email");

    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = $1")
        .bind(email)
        .fetch_optional(pool)
        .await?;

    if user.is_some() {
        tracing::info!(email = email, "User found");
    } else {
        tracing::warn!(email = email, "User not found");
    }

    Ok(user)
}

pub async fn find_user_by_id(pool: &PgPool, id: Uuid) -> Result<Option<User>, AppError> {
    tracing::info!(user_id = %id, "Finding user by ID");

    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await?;

    if user.is_some() {
        tracing::info!(user_id = %id, "User found");
    } else {
        tracing::warn!(user_id = %id, "User not found");
    }

    Ok(user)
}

pub async fn update_user(
    pool: &PgPool,
    id: Uuid,
    username: Option<&str>,
    email: Option<&str>,
) -> Result<User, AppError> {
    tracing::info!(user_id = %id, "Updating user");

    let user = sqlx::query_as::<_, User>(
        "UPDATE users SET username = COALESCE($1, username), email = COALESCE($2, email) WHERE id = $3 RETURNING *"
    )
    .bind(username)
    .bind(email)
    .bind(id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to update user");
        AppError::NotFound("User not found".to_string())
    })?;

    tracing::info!(user_id = %id, "User updated successfully");
    Ok(user)
}

pub async fn delete_user(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    tracing::info!(user_id = %id, "Deleting user");

    let result = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;

    if result.rows_affected() == 0 {
        tracing::warn!(user_id = %id, "User not found for deletion");
        return Err(AppError::NotFound("User not found".to_string()));
    }

    tracing::info!(user_id = %id, "User deleted successfully");
    Ok(())
}

pub async fn list_users(pool: &PgPool) -> Result<Vec<User>, AppError> {
    tracing::info!("Listing all users");

    let users = sqlx::query_as::<_, User>("SELECT * FROM users ORDER BY created_at DESC")
        .fetch_all(pool)
        .await?;

    tracing::info!(count = users.len(), "Users retrieved successfully");
    Ok(users)
}
