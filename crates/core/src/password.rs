//! Emergency unlock password. Only an Argon2 hash is stored; the password
//! itself is never written to disk or logs.

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use rand_core::OsRng;

pub const MIN_LEN: usize = 4;
pub const MAX_LEN: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasswordError {
    TooShort,
    TooLong,
    Hash,
}

impl std::fmt::Display for PasswordError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::TooShort => "password is too short",
            Self::TooLong => "password is too long",
            Self::Hash => "password could not be stored",
        })
    }
}

impl std::error::Error for PasswordError {}

pub fn validate(password: &str) -> Result<(), PasswordError> {
    let len = password.chars().count();
    if len < MIN_LEN {
        Err(PasswordError::TooShort)
    } else if len > MAX_LEN {
        Err(PasswordError::TooLong)
    } else {
        Ok(())
    }
}

/// Returns a PHC string. The plaintext is not included.
pub fn hash(password: &str) -> Result<String, PasswordError> {
    validate(password)?;
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|_| PasswordError::Hash)
}

pub fn verify(password: &str, stored: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(stored) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_a_hash_that_never_contains_the_password() {
        let password = "correct horse";
        let stored = hash(password).unwrap();
        assert!(!stored.contains(password));
        assert!(stored.starts_with("$argon2"));
        assert!(verify(password, &stored));
        assert!(!verify("wrong horse", &stored));
        assert!(!verify(password, "not-a-hash"));
    }

    #[test]
    fn rejects_passwords_that_are_too_short_or_too_long() {
        assert_eq!(hash("abc"), Err(PasswordError::TooShort));
        assert_eq!(hash(&"x".repeat(MAX_LEN + 1)), Err(PasswordError::TooLong));
        assert!(hash("abcd").is_ok());
    }
}
