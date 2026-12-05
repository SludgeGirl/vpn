use chrono::{DateTime, Utc};
use log::debug;
use rand::{RngExt, distr::Alphanumeric, rngs::StdRng};
use std::time::Duration;

#[derive(Debug)]
pub struct Server {
    pub id: String,
    pub expiry: Expiry,
    pub cloud_server_id: String,
}

impl Default for Server {
    fn default() -> Self {
        let mut rng: StdRng = rand::make_rng();
        let server_id: String = (0..32).map(|_| rng.sample(Alphanumeric) as char).collect();
        Self {
            id: server_id,
            expiry: Default::default(),
            cloud_server_id: "".to_string(),
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        debug!("Deleting server from infra!");
    }
}

#[derive(Debug)]
pub struct Expiry(pub DateTime<Utc>);

impl Expiry {
    pub fn is_expired(&self) -> bool {
        if self.0 <= Utc::now() {
            return true;
        }
        false
    }

    pub fn keep_alive(&mut self) {
        self.0 = Utc::now() + Duration::from_mins(30);
    }
}

impl Default for Expiry {
    fn default() -> Self {
        Self(Utc::now() + Duration::from_mins(30))
    }
}
