use rand::{RngExt, distr::Alphanumeric, rngs::StdRng};
use sqlx::{Any, Decode};

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct User {
    pub id: i32,
    pub user_key: UserKey,
    pub api_key: ApiKey,
    pub user_level: UserLevel,
}

#[derive(Debug, Clone, sqlx::Type)]
#[sqlx(transparent)]
pub struct UserKey(String);

impl Default for UserKey {
    fn default() -> Self {
        let mut rng: StdRng = rand::make_rng();
        let user_key: String = (0..32).map(|_| rng.sample(Alphanumeric) as char).collect();
        Self(user_key)
    }
}

#[derive(Debug, Clone, sqlx::Type)]
#[sqlx(transparent)]
pub struct ApiKey(String);

impl Default for ApiKey {
    fn default() -> Self {
        let mut rng: StdRng = rand::make_rng();
        let api_key: String = (0..32).map(|_| rng.sample(Alphanumeric) as char).collect();
        Self(api_key)
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, sqlx::Type)]
#[sqlx(rename_all = "snake_case")]
pub enum UserLevel {
    #[default]
    User,
    Admin,
}

impl TryFrom<&str> for UserLevel {
    type Error = std::fmt::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "user" => Ok(UserLevel::User),
            "admin" => Ok(UserLevel::Admin),
            _ => Err(std::fmt::Error),
        }
    }
}

impl sqlx::Type<sqlx::Any> for UserLevel {
    fn type_info() -> <sqlx::Any as sqlx::Database>::TypeInfo {
        <str as sqlx::Type<Any>>::type_info()
    }
}

impl<'r> sqlx::Decode<'r, sqlx::Any> for UserLevel {
    fn decode(
        value: <sqlx::Any as sqlx::Database>::ValueRef<'r>,
    ) -> Result<Self, sqlx::error::BoxDynError> {
        let value = <&str as Decode<Any>>::decode(value)?;
        Ok(value.try_into()?)
    }
}
