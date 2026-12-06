use axum::{
    extract::{Request, State},
    http::HeaderMap,
    middleware::Next,
    response::Response,
};
use http::StatusCode;

use crate::{AppStateType, models::User, vps_api::VpsApi};

pub async fn user_middleware<T: VpsApi>(
    State(state): State<AppStateType<T>>,
    headers: HeaderMap,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    match headers.get(http::header::AUTHORIZATION) {
        Some(api_key) => {
            if let Ok(user) = sqlx::query_as(r#"select * from users where api_key = ?1"#)
                .bind(api_key.to_str().unwrap().trim_prefix("Bearer "))
                .fetch_one(&state.db_pool)
                .await
            {
                request.extensions_mut().insert::<User>(user);
                return Ok(next.run(request).await);
            }

            Err(StatusCode::UNAUTHORIZED)
        }
        None => Err(StatusCode::UNAUTHORIZED),
    }
}
