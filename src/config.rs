use std::env;

pub fn get_admin_id() -> i64 {
    env::var("ADMIN_ID")
        .unwrap_or_else(|_| "0".to_string())
        .parse()
        .unwrap_or(0)
}