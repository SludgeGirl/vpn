#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct User {
    pub id: i32,
    pub user_key: String,
    pub api_key: String,
}
