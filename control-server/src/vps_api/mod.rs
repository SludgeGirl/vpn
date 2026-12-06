use std::fmt::Debug;

use reqwest::ClientBuilder;
pub mod ovh_cloud;

use crate::servers::Server;

pub struct Api<T>
where
    T: VpsApi,
{
    inner: T,
}

impl<T> Api<T>
where
    T: VpsApi,
{
    pub fn new(api: T) -> Self
    where
        T: VpsApi,
    {
        Self { inner: api }
    }

    pub fn create_server(
        &mut self,
        region: T::RegionType,
    ) -> impl Future<Output = Result<crate::servers::Server, Error>> {
        self.inner.create_server(region)
    }

    pub fn get_regions(&mut self) -> impl Future<Output = Result<Vec<T::RegionType>, Error>> {
        self.inner.get_regions()
    }
}

pub trait VpsApi {
    type RegionType: Region;

    fn create_reqwest_client() -> ClientBuilder {
        // TODO: Correct user_agent
        ClientBuilder::new().user_agent("vpn handler")
    }

    async fn create_server(&mut self, region: Self::RegionType) -> Result<Server, Error>;

    async fn get_regions(&mut self) -> Result<Vec<Self::RegionType>, Error>;
}

pub trait Region: ToString + Sized + Send + Debug {}

#[derive(Debug)]
pub enum Error {
    ReqwestError(reqwest::Error),
}

impl From<reqwest::Error> for Error {
    fn from(value: reqwest::Error) -> Self {
        Error::ReqwestError(value)
    }
}
