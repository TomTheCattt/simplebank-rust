use argon2::{Argon2, PasswordHash, PasswordVerifier};
use argon2::password_hash::SaltString;
use rand::rngs::OsRng;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use anyhow::Result;
use crate::modules::user::{model::User, repository::UserRepository};
use crate::shared::config::Config;

pub struct UserService;

impl UserService {
    pub async fn register(
        pool: &sqlx::PgPool,
        username: String,
        email: String,
        password: String,
        full_name: Option<String>,
    ) -> Result<User> {
        // Check if user exists
        if UserRepository::find_by_email(pool, &email).await?.is_some() {
            anyhow::bail!("Email already registered");
        }
        if UserRepository::find_by_username(pool, &username).await?.is_some() {
            anyhow::bail!("Username already taken");
        }

        // Hash password
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let password_hash = argon2.hash_password(password.as_bytes(), &salt)?.to_string();

        let now = Utc::now();
        let user = User {
            id: Uuid::new_v4(),
            username,
            email,
            password_hash,
            full_name,
            is_active: true,
            created_at: now,
            updated_at: now,
        };

        UserRepository::create(pool, &user).await
    }

    pub async fn login(
        pool: &sqlx::PgPool,
        email: &str,
        password: &str,
    ) -> Result<User> {
        let user = UserRepository::find_by_email(pool, email).await?
            .ok_or_else(|| anyhow::anyhow!("Invalid credentials"))?;

        let parsed_hash = PasswordHash::new(&user.password_hash)?;
        Argon2::default().verify_password(password.as_bytes(), &parsed_hash)?;

        Ok(user)
    }

    pub async fn get_profile(pool: &sqlx::PgPool, user_id: Uuid) -> Result<User> {
        UserRepository::find_by_id(pool, user_id).await?
            .ok_or_else(|| anyhow::anyhow!("User not found"))
    }

    pub async fn update_profile(
        pool: &sqlx::PgPool,
        user_id: Uuid,
        full_name: Option<String>,
    ) -> Result<User> {
        let mut user = UserRepository::find_by_id(pool, user_id).await?
            .ok_or_else(|| anyhow::anyhow!("User not found"))?;

        user.full_name = full_name;
        user.updated_at = Utc::now();

        UserRepository::update(pool, &user).await
    }

    pub fn generate_token(user: &User, config: &Config) -> Result<String> {
        use jsonwebtoken::{encode, EncodingKey, Header};
        use chrono::Duration;

        let exp = Utc::now() + Duration::hours(config.jwt_expiration_hours);
        let claims = crate::modules::user::dto::Claims {
            sub: user.id.to_string(),
            username: user.username.clone(),
            email: user.email.clone(),
            exp: exp.timestamp() as usize,
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(config.jwt_secret.as_bytes()),
        )?;

        Ok(token)
    }
}
