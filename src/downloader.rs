use iced::futures::TryStreamExt;
use iced::futures::{StreamExt, stream};
use iced::task::{Sipper, Straw, sipper};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

use crate::api::grpc::API;
use crate::api::grpc::api::{HashedFile, ProfileLibrary};
use crate::config::CONFIG;
use crate::storage::Storage;

pub fn updater(
    assets_index: String,
    libraries: Vec<ProfileLibrary>,
    client_dir: String,
) -> impl Straw<(), Progress, Box<dyn std::error::Error + Send + Sync>> {
    sipper(async move |progress| {
        download_assets(assets_index).run(&progress).await?;
        download_libraries(libraries).run(&progress).await?;
        download_client(client_dir).run(&progress).await?;

        Ok(())
    })
}

fn download<I: IntoIterator<Item = DownloadItem>>(
    items: I,
) -> impl Straw<(), Progress, Box<dyn std::error::Error + Send + Sync>> {
    sipper(|mut progress| async {
        let http_client = reqwest::Client::new();
        let storage = Arc::new(Storage::default());
        let mut download_file = stream::iter(items)
            .map(|item| {
                let client = http_client.clone();
                let storage = Arc::clone(&storage);

                async move { Ok::<_, Box<dyn std::error::Error + Send + Sync>>(()) }
            })
            .buffer_unordered(4);

        while let Some(completed_file) = download_file.try_next().await? {}

        Ok(())
    })
}

pub fn download_assets(
    assets_index: String,
) -> impl Straw<(), Progress, Box<dyn std::error::Error + Send + Sync>> {
    let storage = Storage::default();

    let assets_index_url = format!(
        "{}/files/assets/indexes/{}.json",
        CONFIG.api.web, &assets_index
    );
    let assets_index_path = storage
        .assets_path
        .join("indexes")
        .join(format!("{}.json", assets_index));
    let objects_dir = storage.assets_path.join("objects");

    sipper(async move |progress| {
        download(std::iter::once(DownloadItem {
            url: assets_index_url,
            path: assets_index_path.clone(),
            size: None,
            sha1: None,
        }))
        .run(&progress)
        .await?;

        let json_bytes = tokio::fs::read(&assets_index_path).await?;
        let index = serde_json::from_slice::<AssetIndex>(&json_bytes)?;

        let items = index.objects.into_values().map(|obj| {
            let prefix = &obj.hash[..2];
            DownloadItem {
                url: format!(
                    "{}/files/assets/objects/{}/{}",
                    CONFIG.api.web, prefix, obj.hash
                ),
                path: objects_dir.join(prefix).join(&obj.hash),
                size: Some(obj.size),
                sha1: None,
            }
        });

        download(items).run(&progress).await
    })
}

pub fn download_libraries(
    libraries: Vec<ProfileLibrary>,
) -> impl Straw<(), Progress, Box<dyn std::error::Error + Send + Sync>> {
    let libraries_dir = Storage::default().libraries_path;
    sipper(async move |progress| {
        let files = libraries.into_iter().map(|item| {
            let path = libraries_dir.join(&item.path);
            let url = format!("{}/files/libraries/{}", CONFIG.api.web, item.path);
            DownloadItem {
                path,
                url,
                size: None,
                sha1: None,
            }
        });

        download(files).run(&progress).await
    })
}

pub fn download_client(
    client_dir: String,
) -> impl Straw<(), Progress, Box<dyn std::error::Error + Send + Sync>> {
    let clients_dir = Storage::default().clients;
    sipper(async move |progress| {
        let response = API.get_updates(client_dir).await?;

        let items = response.hashed_file.into_iter().map(|file: HashedFile| {
            let normalized = file.path.replace('\\', "/");
            let rel = normalized
                .trim_start_matches('/')
                .strip_prefix("clients/")
                .unwrap_or_else(|| normalized.trim_start_matches('/'));

            let path = clients_dir.join(rel);

            let url = format!(
                "{}/files/clients/{}",
                CONFIG.api.web.trim_end_matches('/'),
                rel.trim_start_matches('/')
            );

            let size = u64::try_from(file.size).ok();
            let sha1 = (!file.sha1.is_empty()).then_some(file.sha1);

            DownloadItem {
                url,
                path,
                size,
                sha1,
            }
        });

        download(items).run(&progress).await
    })
}

#[derive(Debug, Clone)]
pub struct Progress {
    pub percent: f32,
}

pub struct DownloadItem {
    pub url: String,
    pub path: PathBuf,
    pub size: Option<u64>,
    pub sha1: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AssetIndex {
    objects: HashMap<String, AssetObject>,
}

#[derive(Debug, Deserialize)]
struct AssetObject {
    hash: String,
    size: u64,
}
