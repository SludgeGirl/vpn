use axum::{
    Extension,
    extract::{Path, State},
};
use http::StatusCode;
use log::debug;

use crate::{AppStateType, models::User, vps_api::VpsApi};

pub async fn create_server(Extension(user): Extension<User>) -> String {
    format!("{:?}", user).to_string()
}

pub async fn keep_alive_server<T: VpsApi>(
    State(state): State<AppStateType<T>>,
    Path(server_id): Path<String>,
) -> StatusCode {
    debug!("Iterating servers to find: {server_id}");
    for server in state.issued_servers.read().unwrap().iter() {
        let mut s = server.write().unwrap();
        debug!("Checking match: {} - {server_id}", s.id);
        if s.id == server_id {
            debug!("Updating server keepalive: {server_id:?}");
            s.expiry.keep_alive();
            return StatusCode::OK;
        }
    }

    StatusCode::NOT_FOUND
}
