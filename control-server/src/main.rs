mod config;
mod handlers;
mod middleware;
mod models;
mod servers;
mod vps_api;

use std::{
    env,
    sync::{Arc, RwLock},
    time::Duration,
};

use axum::{
    Router,
    routing::{get, post},
};
use clap::Parser;
use sqlx::{
    Any, AnyPool, Pool,
    any::{AnyPoolOptions, install_default_drivers},
};
use tokio::{task, time::interval};
use tower_http::trace::TraceLayer;
use tracing::debug;
use tracing_subscriber::EnvFilter;

use crate::{
    config::{Config, cli::Args},
    handlers::{create_server, keep_alive_server},
    middleware::user_middleware,
    models::User,
    servers::Server,
    vps_api::{Api, VpsApi, ovh_cloud::OvhCloud},
};

type AppStateType<T> = Arc<AppState<T>>;

struct AppState<T: VpsApi> {
    pub issued_servers: RwLock<Vec<Arc<RwLock<Server>>>>,
    pub db_pool: Pool<Any>,
    pub config: Config,
    pub api: RwLock<Api<T>>,
}

impl<T: VpsApi> AppState<T> {
    fn new(pool: Pool<Any>, api: T) -> Self {
        let config: Config = ::config::Config::builder()
            .add_source(::config::File::with_name("example/meow").required(false))
            .add_source(Args::parse())
            .build()
            .unwrap()
            .try_deserialize()
            .expect("Invalid config");

        AppState {
            issued_servers: Default::default(),
            db_pool: pool,
            config,
            api: RwLock::new(Api::new(api)),
        }
    }
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .or_else(|_| EnvFilter::try_new("control_server=debug,tower_http=trace"))
                .unwrap(),
        )
        .init();

    install_default_drivers();
    let pool = AnyPoolOptions::new()
        .max_connections(5)
        .connect(&env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();

    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    add_user(&pool).await;

    let state = AppState::new(
        pool,
        OvhCloud::new(String::new(), String::new(), String::new(), String::new()),
    );
    let server = Server::default();
    println!("Created server: {:?}", server);
    state
        .issued_servers
        .write()
        .unwrap()
        .push(Arc::new(RwLock::new(server)));

    let state = Arc::new(state);
    let internal_state = state.clone();
    let check_expiry = task::spawn(async move {
        // let mut interval = interval(Duration::from_mins(5));
        let mut interval = interval(Duration::from_secs(5));

        loop {
            interval.tick().await;
            debug!("Checking servers expiry");
            internal_state.issued_servers.write().unwrap().pop_if(|s| {
                let s = s.read().unwrap();
                debug!(
                    "Checking if server is expired: {} - {}",
                    s.expiry.0,
                    s.expiry.is_expired()
                );
                s.expiry.is_expired()
            });
        }
    });

    let authenticated_routes = Router::new()
        .route("/create-server", get(create_server))
        .route("/keep-alive/{server_id}", post(keep_alive_server))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            user_middleware,
        ))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    let _ = tokio::join!(
        axum::serve(listener, Router::new().merge(authenticated_routes)),
        check_expiry
    );
}

async fn add_user(pool: &AnyPool) {
    let user = User::default();
    let _ = sqlx::query(
        r#"insert into users (user_key, api_key, user_level)
        values ( ?1, ?2, ?3 )"#,
    )
    .bind(user.user_key)
    .bind(user.api_key)
    .bind(user.user_level)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id();
}
