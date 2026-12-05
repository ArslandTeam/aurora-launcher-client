use iced::futures::StreamExt;
use iced::task::{Sipper, Straw, sipper};
use std::path::Path;
use std::sync::Arc;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

use crate::config::CONFIG;
use crate::storage::Storage;

fn download(url: impl AsRef<str>, save_path: impl AsRef<Path>) -> impl Straw<(), Progress, Error> {
    sipper(async move |mut progress| {
        let response = reqwest::get(url.as_ref()).await?;
        let total = response.content_length().ok_or(Error::NoContentLength)?;

        let _ = progress.send(Progress { percent: 0.0 }).await;

        let mut file = File::create(&save_path).await?;
        let mut byte_stream = response.bytes_stream();
        let mut downloaded = 0;

        while let Some(next_bytes) = byte_stream.next().await {
            let bytes = next_bytes?;
            file.write_all(&bytes).await?;
            downloaded += bytes.len();

            let _ = progress
                .send(Progress {
                    percent: 100.0 * downloaded as f32 / total as f32,
                })
                .await;
        }

        file.flush().await?;
        Ok(())
    })
}
// Реализовать stream
pub fn download_assets(assets_index: impl Into<String>) -> impl Straw<(), Progress, Error> {
    let assets_index = assets_index.into();
    let url = format!(
        "{}/files/assets/indexes/{}.json",
        CONFIG.api.web, assets_index
    );
    let dir = Storage::default().assets_path.join("indexes");
    let path = dir.join(format!("{}.json", assets_index));

    sipper(async move |progress| {
        tokio::fs::create_dir_all(&dir).await?;

        download(url, path).run(&progress).await
    })
}

#[derive(Debug, Clone)]
pub struct Progress {
    pub percent: f32,
}

#[derive(Debug, Clone)]
pub enum Error {
    RequestFailed(Arc<reqwest::Error>),
    IoFailed(Arc<std::io::Error>),
    NoContentLength,
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Error::RequestFailed(Arc::new(error))
    }
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Error::IoFailed(Arc::new(error))
    }
}
