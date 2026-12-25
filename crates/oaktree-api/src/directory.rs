use crate::ApiError;
use oaktree_core::has_hidden_chars;

pub const LONGEST_SHOWN_NAME: usize = 200;
pub const RESERVED: [&str; 12] = [
    "admin", "api", "auth", "health", "mcp", "oak", "oaktree", "platform", "root", "system", "v1",
    "v2",
];

pub fn check_shown_name(name: &str) -> Result<(), ApiError> {
    let is_plain = !has_hidden_chars(name) && !name.trim().is_empty();
    if is_plain && name.len() <= LONGEST_SHOWN_NAME {
        return Ok(());
    }
    Err(ApiError::Validation(format!(
        "a name needs 1 to {LONGEST_SHOWN_NAME} letters, on one line and without hidden characters"
    )))
}

pub fn validate_slug(slug: &str) -> Result<(), ApiError> {
    let shaped = !slug.is_empty()
        && slug.len() <= 100
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-_.".contains(&b))
        && slug.as_bytes()[0].is_ascii_alphanumeric()
        && !slug.ends_with('.');
    if !shaped {
        return Err(ApiError::Validation(format!(
            "'{slug}' is not a valid name: use lowercase letters, digits, '-', '_' or '.', \
             starting with a letter or digit"
        )));
    }
    if RESERVED.contains(&slug) {
        return Err(ApiError::Validation(format!("the name '{slug}' is reserved")));
    }
    Ok(())
}
