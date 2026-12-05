mod middleware;
mod models;

use std::{
    env,
    sync::{Arc, RwLock},
    time::Duration,
};

use axum::{Router, routing::get};
use chrono::{DateTime, Utc};
use sqlx::{
    Any, AnyPool, Pool,
    any::{AnyPoolOptions, install_default_drivers},
};
use tokio::{task, time::interval};
use tower_http::trace::TraceLayer;
use tracing::debug;
use tracing_subscriber::EnvFilter;

use crate::{middleware::user_middleware, models::User};

type AppStateType = Arc<RwLock<AppState>>;

struct AppState {
    pub issued_servers: Vec<Arc<Server>>,
    pub db_pool: Pool<Any>,
}

impl AppState {
    fn new(pool: Pool<Any>) -> Self {
        AppState {
            issued_servers: Default::default(),
            db_pool: pool,
        }
    }
}

struct Server {
    pub expiry: Expiry,
}

impl Drop for Server {
    fn drop(&mut self) {
        debug!("Deleting server from infra!");
    }
}

struct Expiry(DateTime<Utc>);

impl Expiry {
    pub fn is_expired(&self) -> bool {
        if self.0 <= Utc::now() {
            return true;
        }
        false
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

    let mut state = AppState::new(pool);
    let server = Server {
        expiry: Expiry(Utc::now() + Duration::from_mins(30)),
    };
    state.issued_servers.push(Arc::new(server));

    let state = Arc::new(RwLock::new(state));
    let internal_state = state.clone();
    let check_expiry = task::spawn(async move {
        let mut interval = interval(Duration::from_mins(5));

        loop {
            interval.tick().await;
            let mut writable_state = internal_state.write().unwrap();
            debug!("Checking servers expiry");
            writable_state.issued_servers.pop_if(|s| {
                debug!(
                    "Checking if server is expired: {} - {}",
                    s.expiry.0,
                    s.expiry.is_expired()
                );
                s.expiry.is_expired()
            });
        }
    });
    let app = Router::new()
        .route("/", get(|| async { "hello, world!" }))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            user_middleware,
        ))
        .layer(TraceLayer::new_for_http())
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    let _ = tokio::join!(axum::serve(listener, app), check_expiry);
}

async fn add_user(pool: &AnyPool) {
    let id = sqlx::query(
        r#"insert into users (user_key, api_key)
        values ( ?1, ?2 )"#,
    )
    .bind("nya")
    .bind("awoo")
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id();

    let meow: User = sqlx::query_as(r#"select * from users where id = ?1"#)
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap();

    println!("user: {:?}", meow);
}
