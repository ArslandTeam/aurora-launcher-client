use iced::{
    Element, Length, Task,
    widget::{button, column, container, text},
};

use crate::api::grpc::{API, api::ProfileResponse};

pub struct ServerPanel {
    profile_uuid: String,
    profile: ProfileResponse,
}

#[derive(Debug, Clone)]
pub enum ServerPanelMessage {
    GetProfile,
    Success(ProfileResponse),
    Failed(String),
}

impl ServerPanel {
    pub fn default(profile_uuid: String) -> (Self, Task<ServerPanelMessage>) {
        let mut panel = Self {
            profile_uuid,
            profile: ProfileResponse::default(),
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
                    Ok(data) => ServerPanelMessage::Success(data),
                    Err(err) => ServerPanelMessage::Failed(err),
                },
            ),
            ServerPanelMessage::Success(data) => {
                self.profile = data;
                Task::none()
            }
            ServerPanelMessage::Failed(_err) => Task::none(),
        }
    }
    pub fn view(state: &ServerPanel) -> Element<'_, ServerPanelMessage> {
        let content = column![text!("{}", state.profile_uuid),].spacing(15);

        container(content).center(Length::Fill).into()
    }
}
