use axum::Extension;

use crate::models::User;

pub async fn create_server(Extension(user): Extension<User>) -> String {
    format!("{:?}", user).to_string()
}
