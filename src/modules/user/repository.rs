use sqlx::PgPool;
use uuid::Uuid;
use anyhow::Result;
use crate::modules::user::model::User;

pub struct UserRepository;

impl UserRepository {
    pub async fn create(pool: &PgPool, user: &User) -> Result<User> {
        let user = sqlx::query_as!(
            User,
            r#"
            INSERT INTO users (id, username, email, password_hash, full_name, is_active, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING id, username, email, password_hash, full_name, is_active, created_at, updated_at
            "#,
            user.id,
            user.username,
            user.email,
            user.password_hash,
            user.full_name,
            user.is_active,
            user.created_at,
            user.updated_at
        )
        .fetch_one(pool)
        .await?;
        Ok(user)
    }

    pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<User>> {
        let user = sqlx::query_as!(
            User,
            "SELECT id, username, email, password_hash, full_name, is_active, created_at, updated_at FROM users WHERE id = $1",
            id
        )
        .fetch_optional(pool)
        .await?;
        Ok(user)
    }

    pub async fn find_by_email(pool: &PgPool, email: &str) -> Result<Option<User>> {
        let user = sqlx::query_as!(
            User,
            "SELECT id, username, email, password_hash, full_name, is_active, created_at, updated_at FROM users WHERE email = $1",
            email
        )
        .fetch_optional(pool)
        .await?;
        Ok(user)
    }

    pub async fn find_by_username(pool: &PgPool, username: &str) -> Result<Option<User>> {
        let user = sqlx::query_as!(
            User,
            "SELECT id, username, email, password_hash, full_name, is_active, created_at, updated_at FROM users WHERE username = $1",
            username
        )
        .fetch_optional(pool)
        .await?;
        Ok(user)
    }

    pub async fn update(pool: &PgPool, user: &User) -> Result<User> {
        let user = sqlx::query_as!(
            User,
            r#"
            UPDATE users 
            SET username = $2, email = $3, full_name = $4, is_active = $5, updated_at = $6
            WHERE id = $1
            RETURNING id, username, email, password_hash, full_name, is_active, created_at, updated_at
            "#,
            user.id,
            user.username,
            user.email,
            user.full_name,
            user.is_active,
            user.updated_at
        )
        .fetch_one(pool)
        .await?;
        Ok(user)
    }
}
