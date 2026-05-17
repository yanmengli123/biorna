//! JWT 认证服务

use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub role: String,
    pub exp: usize,
    pub iat: usize,
    pub jti: String,
}

pub struct JwtService {
    secret: String,
    access_token_expiry: Duration,
    refresh_token_expiry: Duration,
}

impl JwtService {
    pub fn new(secret: &str, access_token_expiry: u64, refresh_token_expiry: u64) -> Self {
        Self {
            secret: secret.to_string(),
            access_token_expiry: Duration::seconds(access_token_expiry as i64),
            refresh_token_expiry: Duration::seconds(refresh_token_expiry as i64),
        }
    }

    pub fn generate_access_token(&self, user_id: Uuid, role: &str) -> Result<String, jsonwebtoken::errors::Error> {
        let now = Utc::now();
        let claims = Claims {
            sub: user_id.to_string(),
            role: role.to_string(),
            exp: (now + self.access_token_expiry).timestamp() as usize,
            iat: now.timestamp() as usize,
            jti: Uuid::new_v4().to_string(),
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.secret.as_bytes()),
        )
    }

    pub fn generate_refresh_token(&self) -> String {
        Uuid::new_v4().to_string()
    }

    pub fn verify_token(&self, token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.secret.as_bytes()),
            &Validation::default(),
        )?;

        Ok(token_data.claims)
    }

    pub fn extract_user_id(&self, token: &str) -> Result<Uuid, String> {
        let claims = self.verify_token(token)
            .map_err(|e| format!("Invalid token: {}", e))?;

        Uuid::parse_str(&claims.sub)
            .map_err(|e| format!("Invalid user ID in token: {}", e))
    }

    pub fn extract_role(&self, token: &str) -> Result<String, String> {
        let claims = self.verify_token(token)
            .map_err(|e| format!("Invalid token: {}", e))?;

        Ok(claims.role)
    }

    pub fn is_token_expired(&self, token: &str) -> bool {
        match self.verify_token(token) {
            Ok(claims) => {
                let now = Utc::now().timestamp() as usize;
                claims.exp < now
            }
            Err(_) => true,
        }
    }

    pub fn access_token_expiry_secs(&self) -> i64 {
        self.access_token_expiry.num_seconds()
    }

    pub fn refresh_token_expiry_secs(&self) -> i64 {
        self.refresh_token_expiry.num_seconds()
    }

    pub fn refresh_token_expires_at(&self) -> chrono::DateTime<Utc> {
        Utc::now() + self.refresh_token_expiry
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_jwt_roundtrip() {
        let service = JwtService::new("test-secret", 3600, 2592000);
        let user_id = Uuid::new_v4();
        let role = "user";

        let token = service.generate_access_token(user_id, role).unwrap();
        let claims = service.verify_token(&token).unwrap();

        assert_eq!(claims.sub, user_id.to_string());
        assert_eq!(claims.role, role);
    }

    #[test]
    fn test_extract_user_id() {
        let service = JwtService::new("test-secret", 3600, 2592000);
        let user_id = Uuid::new_v4();

        let token = service.generate_access_token(user_id, "user").unwrap();
        let extracted = service.extract_user_id(&token).unwrap();

        assert_eq!(extracted, user_id);
    }

    #[test]
    fn test_token_not_expired() {
        let service = JwtService::new("test-secret", 3600, 2592000);
        let user_id = Uuid::new_v4();

        let token = service.generate_access_token(user_id, "user").unwrap();
        assert!(!service.is_token_expired(&token));
    }
}
