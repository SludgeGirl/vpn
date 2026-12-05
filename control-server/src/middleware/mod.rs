use axum::{
    extract::{Request, State},
    http::HeaderMap,
    middleware::Next,
    response::Response,
};
use http::StatusCode;

use crate::{AppStateType, models::User};

pub async fn user_middleware(
    State(state): State<AppStateType>,
    headers: HeaderMap,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    match headers.get(http::header::AUTHORIZATION) {
        Some(api_key) => {
            let user: User = sqlx::query_as(r#"select * from users where api_key = ?1"#)
                .bind(api_key.to_str().unwrap())
                .fetch_one(&state.read().unwrap().db_pool)
                .await
                .unwrap();

            request.extensions_mut().insert(user);
            Ok(next.run(request).await)
        }
        None => Err(StatusCode::UNAUTHORIZED),
    }
}
