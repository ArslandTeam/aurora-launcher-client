use std::{
    error::Error,
    sync::{Arc, LazyLock},
};

use tokio::sync::RwLock;
use tonic::{
    Request, Status,
    transport::{Channel, Endpoint},
};

use crate::{
    api::grpc::api::{
        AuthRequest, AuthResponse, ProfileRequest, ProfileResponse, ServersResponse, UpdateRequest,
        UpdateResponse, VerifyResponse,
        aurora_launcher_service_client::AuroraLauncherServiceClient,
    },
    config::CONFIG,
};

pub mod api {
    tonic::include_proto!("aurora_launcher.rpc");
}

pub static API: LazyLock<ApiManager> = LazyLock::new(|| ApiManager::new().unwrap());

pub struct ApiManager {
    client: AuroraLauncherServiceClient<Channel>,
    token: Arc<RwLock<Option<String>>>,
}

impl ApiManager {
    fn new() -> Result<Self, Box<dyn Error>> {
        let channel = Endpoint::from_shared(CONFIG.api.grpc.clone())?.connect_lazy();

        Ok(Self {
            client: AuroraLauncherServiceClient::new(channel),
            token: Arc::new(RwLock::new(None)),
        })
    }

    pub async fn set_token(&self, token: Option<String>) {
        *self.token.write().await = token;
    }

    pub async fn get_token_value(&self) -> Option<String> {
        self.token.read().await.clone()
    }

    pub async fn auth(&self, login: String, password: String) -> Result<AuthResponse, Status> {
        let mut client = self.client.clone();
        let request = Request::new(AuthRequest { login, password });
        Ok(client.auth(request).await?.into_inner())
    }

    pub async fn get_servers(&self) -> Result<ServersResponse, Status> {
        let mut client = self.client.clone();
        let request = Request::new(());
        Ok(client.get_servers(request).await?.into_inner())
    }

    pub async fn get_profile(&self, uuid: String) -> Result<ProfileResponse, Status> {
        let mut client = self.client.clone();
        let request = Request::new(ProfileRequest { uuid });
        Ok(client.get_profile(request).await?.into_inner())
    }

    pub async fn get_updates(&self, dir: String) -> Result<UpdateResponse, Status> {
        let mut client = self.client.clone();
        let request = Request::new(UpdateRequest { dir });
        Ok(client.get_updates(request).await?.into_inner())
    }

    pub async fn get_token(&self) -> Result<VerifyResponse, Status> {
        let mut client = self.client.clone();
        let response = client.get_token(Request::new(())).await?.into_inner();
        Ok(response)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[tokio::test]
    async fn test_init_connection() {
        let api = ApiManager::new().unwrap();

        let servers_res = api.get_servers().await;
        assert!(servers_res.is_ok(), "{:?}", servers_res.err());

        let servers = servers_res.unwrap();
        println!("{:?}", servers);
    }
}
