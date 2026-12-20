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

fn download<I>(items: I) -> impl Straw<(), Progress, Box<dyn std::error::Error + Send + Sync>>
where
    I: IntoIterator<Item = DownloadItem>,
{
    let items: Vec<DownloadItem> = items.into_iter().collect();

    sipper(async move |mut progress| {
        let _ = progress.send(Progress { percent: 0.0 }).await;
        if items.is_empty() {
            let _ = progress.send(Progress { percent: 100.0 }).await;
            return Ok(());
        }

        let client = reqwest::Client::new();

        let mut total_bytes = 0u64;
        for item in &items {
            total_bytes += match item.size {
                Some(s) => s,
                None => client
                    .head(&item.url)
                    .send()
                    .await?
                    .content_length()
                    .unwrap_or(0),
            };
        }

        let downloaded = Arc::new(AtomicU64::new(0));
        let mut tasks = stream::iter(items)
            .map(|item| {
                let client = client.clone();
                let downloaded = downloaded.clone();
                async move {
                    if let Some(parent) = item.path.parent() {
                        tokio::fs::create_dir_all(parent).await?;
                    }
                    let resp = client.get(&item.url).send().await?.error_for_status()?;
                    let mut file = File::create(&item.path).await?;
                    let mut bytes_stream = resp.bytes_stream();

                    while let Some(chunk) = bytes_stream.next().await {
                        let bytes = chunk?;
                        file.write_all(&bytes).await?;
                        downloaded.fetch_add(bytes.len() as u64, Ordering::Relaxed);
                    }
                    file.flush().await?;
                    Ok::<(), Box<dyn std::error::Error + Send + Sync>>(())
                }
            })
            .buffer_unordered(3);

        while let Some(()) = tasks.try_next().await? {
            let current = downloaded.load(Ordering::Relaxed);
            let percent = if total_bytes == 0 {
                100.0
            } else {
                ((current as f32 / total_bytes as f32) * 100.0).clamp(0.0, 100.0)
            };
            let _ = progress.send(Progress { percent }).await;
        }

        let _ = progress.send(Progress { percent: 100.0 }).await;

        Ok(())
    })
}

pub fn download_assets(
    assets_index: String,
) -> impl Straw<(), Progress, Box<dyn std::error::Error + Send + Sync>> {
    let assets_index = assets_index;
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
        download(DownloadItem {
            url: assets_index_url,
            path: assets_index_path.clone(),
            size: None,
            sha1: None,
        })
        .run(&progress)
        .await?;

        let json_bytes = tokio::fs::read(&assets_index_path).await?;
        let index = serde_json::from_slice::<AssetIndex>(&json_bytes)?;

        let items = index
            .objects
            .into_values()
            .map(|obj| {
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
            })
            .collect::<Vec<_>>();

        download(items).run(&progress).await
    })
}

pub fn download_libraries(
    libraries: Vec<ProfileLibrary>,
) -> impl Straw<(), Progress, Box<dyn std::error::Error + Send + Sync>> {
    let libraries_dir = Storage::default().libraries_path;
    sipper(async move |progress| {
        let files = libraries
            .into_iter()
            .map(|item| {
                let path = libraries_dir.join(&item.path);
                let url = format!("{}/files/libraries/{}", CONFIG.api.web, item.path);
                DownloadItem {
                    path,
                    url,
                    size: None,
                    sha1: None,
                }
            })
            .collect::<Vec<_>>();

        download(files).run(&progress).await
    })
}

pub fn download_client(
    client_dir: String,
) -> impl Straw<(), Progress, Box<dyn std::error::Error + Send + Sync>> {
    let clients_dir = Storage::default().clients;
    sipper(async move |progress| {
        let response = API.get_updates(client_dir).await?;

        let items = response
            .hashed_file
            .into_iter()
            .map(|file: HashedFile| {
                let normalized = file.path.replace('\\', "/");
                let rel = normalized
                    .trim_start_matches('/')
                    .strip_prefix("clients/")
                    .unwrap_or_else(|| normalized.trim_start_matches('/'));

                // let path = clients_dir.join(&client_dir).join(rel);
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
            })
            .collect::<Vec<_>>();

        download(items).run(&progress).await
    })
}

#[derive(Debug, Clone)]
pub struct Progress {
    pub percent: f32,
}

impl IntoIterator for DownloadItem {
    type Item = DownloadItem;
    type IntoIter = std::iter::Once<DownloadItem>;

    fn into_iter(self) -> Self::IntoIter {
        std::iter::once(self)
    }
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
