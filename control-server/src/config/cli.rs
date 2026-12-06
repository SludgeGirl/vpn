use std::collections::HashMap;

use clap::Parser;
use config::{ConfigError, Value, ValueKind};

/// Simple program to greet a person
#[derive(Parser, Debug, Clone)]
#[command(version, about, long_about = None)]
pub struct Args {
    /// Name of the person to greet
    #[arg(short, long)]
    name: String,

    /// Number of times to greet
    #[arg(short, long, default_value_t = 1)]
    count: u8,
}

type Result<T, E = ConfigError> = std::result::Result<T, E>;
impl ::config::Source for Args {
    fn clone_into_box(&self) -> Box<dyn ::config::Source + Send + Sync> {
        Box::new((*self).clone())
    }

    fn collect(&self) -> Result<::config::Map<String, ::config::Value>> {
        Ok(self.into())
    }
}

impl From<&Args> for HashMap<String, Value> {
    fn from(value: &Args) -> Self {
        let mut hash_map = HashMap::new();
        hash_map.insert(
            "name".to_string(),
            Value::new(
                Some(&value.name.clone()),
                ValueKind::String(value.name.clone()),
            ),
        );

        hash_map
    }
}
