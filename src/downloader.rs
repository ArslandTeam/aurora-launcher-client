use iced::futures::TryStreamExt;
use iced::futures::{StreamExt, stream};
use iced::task::{Sipper, Straw, sipper};
use serde::Deserialize;
use std::collections::HashMap;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

use crate::config::CONFIG;
use crate::storage::Storage;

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
                    .ok_or("")?,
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
            let _ = progress
                .send(Progress {
                    percent: 100.0 * current as f32 / total_bytes as f32,
                })
                .await;
        }

        Ok(())
    })
}

pub fn download_assets(
    assets_index: impl Into<String>,
) -> impl Straw<(), Progress, Box<dyn std::error::Error + Send + Sync>> {
    let assets_index = assets_index.into();
    let storage = Storage::default();

    let index_url = format!(
        "{}/files/assets/indexes/{}.json",
        CONFIG.api.web, assets_index
    );
    let index_path = storage
        .assets_path
        .join("indexes")
        .join(format!("{}.json", assets_index));
    let objects_dir = storage.assets_path.join("objects");

    sipper(async move |progress| {
        download(DownloadItem {
            url: index_url,
            path: index_path.clone(),
            size: None,
        })
        .run(&progress)
        .await?;

        let json_bytes = tokio::fs::read(&index_path).await?;
        let index: AssetIndex = serde_json::from_slice(&json_bytes)?;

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
