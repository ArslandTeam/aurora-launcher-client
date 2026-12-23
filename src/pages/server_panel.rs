use crate::{
    api::grpc::{API, api::ProfileResponse},
    downloader::{Progress, updater},
};
use iced::{
    Element, Length, Task,
    widget::{button, column, container, progress_bar, text},
};

pub struct ServerPanel {
    profile_uuid: String,
    profile: ProfileResponse,
    download_progress: Option<Progress>,
}

#[derive(Debug, Clone)]
pub enum ServerPanelMessage {
    GetProfile,
    Download,
    DownloadProgress(Progress),
    DownloadFinished(Result<(), String>),
    Success(ProfileResponse),
    Failed(String),
}

impl ServerPanel {
    pub fn default(profile_uuid: String) -> (Self, Task<ServerPanelMessage>) {
        let mut panel = Self {
            profile_uuid,
            profile: ProfileResponse::default(),
            download_progress: None,
        };

        let task = panel.update(ServerPanelMessage::GetProfile);
        (panel, task)
    }

    pub fn update(&mut self, message: ServerPanelMessage) -> Task<ServerPanelMessage> {
        let profile_uuid = self.profile_uuid.clone();
        match message {
            ServerPanelMessage::GetProfile => Task::perform(
                async move {
                    let response = API
                        .get_profile(profile_uuid)
                        .await
                        .map_err(|status| status.message().to_string())?;
                    Ok(response)
                },
                |result| match result {
                    Ok(data) => {
                        tracing::debug!("{:#?}", data);
                        ServerPanelMessage::Success(data)
                    }
                    Err(err) => ServerPanelMessage::Failed(err),
                },
            ),

            ServerPanelMessage::Download => {
                self.download_progress = Some(Progress { percent: 0.0 });

                let assets_index = self.profile.asset_index.clone();
                let libraries = self.profile.libraries.clone();
                let client_dir = self.profile.client_dir.clone();

                Task::sip(
                    updater(assets_index, libraries, client_dir),
                    ServerPanelMessage::DownloadProgress,
                    |res| {
                        ServerPanelMessage::DownloadFinished(res.map_err(|e| e.to_string())
                        )
                    },
                )
            }
            ServerPanelMessage::DownloadProgress(progress) => {
                self.download_progress = Some(progress);
                Task::none()
            }
            ServerPanelMessage::DownloadFinished(result) => {
                match &result {
                    Ok(()) => tracing::info!("Download finished"),
                    Err(err) => tracing::error!("Download failed: {err}"),
                }
                self.download_progress = None;
                Task::none()
            }
            ServerPanelMessage::Success(data) => {
                self.profile = data;
                Task::none()
            }
            ServerPanelMessage::Failed(_err) => Task::none(),
        }
    }

    pub fn view(state: &ServerPanel) -> Element<'_, ServerPanelMessage> {
        let download_control: Element<'_, ServerPanelMessage> =
            if let Some(progress) = &state.download_progress {
                column![
                    progress_bar(0.0..=1.0, progress.percent),
                    text(format!("Скачивание: {:.1}%", progress.percent * 100.0))
                ]
                .spacing(5)
                .into()
            } else {
                button("Скачать")
                    .on_press(ServerPanelMessage::Download)
                    .into()
            };

        let content = column![text!("{}", state.profile_uuid), download_control].spacing(15);

        container(content).center(Length::Fill).into()
    }
}
