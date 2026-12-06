use chrono::Utc;
use reqwest::{Body, Client, Request, RequestBuilder};
use serde::{Deserialize, Deserializer};
use sha1::{Digest, Sha1};

use crate::vps_api::{Region, VpsApi};

pub struct OvhCloud {
    pub project_id: String,
    pub time_delta: Option<i64>,
    pub application_key: String,
    pub application_secret: String,
    pub consumer_key: String,
}

impl OvhCloud {
    pub fn new(
        project_id: String,
        application_key: String,
        application_secret: String,
        consumer_key: String,
    ) -> Self {
        OvhCloud {
            project_id: project_id,
            time_delta: None,
            application_key,
            application_secret,
            consumer_key,
        }
    }

    async fn fetch_time_delta(&mut self) {
        if let Ok(client) = Self::create_reqwest_client().build()
            && let Ok(time) = client
                .get("https://api.eu.ovhcloud.com/v1/auth/time")
                .send()
                .await
            && let Ok(time) = time.text().await
            && let Ok(parsed_time) = time.parse::<i64>()
        {
            self.time_delta = Some(parsed_time - Utc::now().timestamp());
        }
    }

    pub async fn sign_request(&mut self, builder: RequestBuilder) -> reqwest::Result<Request> {
        if self.time_delta.is_none() {
            self.fetch_time_delta().await;
        }

        let mut request = builder.build()?;
        let imm_request = request.try_clone().unwrap();
        let headers_map = request.headers_mut();
        headers_map.insert("X-Ovh-Application", self.application_key.parse().unwrap());
        let timestamp = (Utc::now().timestamp()
            + self
                .time_delta
                .expect("Generated timestamp with no time_delta"))
        .to_string();
        headers_map.insert("X-Ovh-Timestamp", timestamp.parse().unwrap());
        headers_map.insert("X-Ovh-Consumer", self.consumer_key.parse().unwrap());
        let to_sign = format!(
            "{}+{}+{}+{}+{}+{}",
            self.application_secret,
            self.consumer_key,
            imm_request.method(),
            imm_request.url(),
            str::from_utf8(
                imm_request
                    .body()
                    .unwrap_or(&Body::wrap(String::new()))
                    .as_bytes()
                    .unwrap_or(Default::default())
            )
            .unwrap_or(Default::default()),
            timestamp
        );
        let digest = hex::encode(Sha1::digest(to_sign));
        headers_map.insert("X-Ovh-Signature", format!("$1${}", digest).parse().unwrap());

        Ok(request)
    }
}

impl VpsApi for OvhCloud {
    type RegionType = OvhRegion;

    async fn create_server(
        &mut self,
        _region: Self::RegionType,
    ) -> Result<crate::servers::Server, super::Error> {
        todo!();
    }

    async fn get_regions(&mut self) -> Result<Vec<Self::RegionType>, super::Error> {
        let request = Client::new().get(format!(
            "https://api.eu.ovhcloud.com/v2/publicCloud/project/{}/reference/region",
            self.project_id
        ));
        let regions: Vec<OvhRegion> = Self::create_reqwest_client()
            .build()?
            .execute(self.sign_request(request).await?)
            .await?
            .json()
            .await?;

        let regions = regions
            .into_iter()
            .filter(|r| r.services.iter().any(|i: &String| i == "compute"))
            .collect();

        Ok(regions)
    }
}

#[derive(Debug)]
pub struct OvhRegion {
    name: String,
    services: Vec<String>,
}

impl<'de> Deserialize<'de> for OvhRegion {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct RegionJson {
            name: String,
            services: Vec<String>,
        }

        let helper = RegionJson::deserialize(deserializer)?;
        Ok(Self {
            name: helper.name,
            services: helper.services,
        })
    }
}

impl Region for OvhRegion {}

impl ToString for OvhRegion {
    fn to_string(&self) -> String {
        self.name.clone()
    }
}
