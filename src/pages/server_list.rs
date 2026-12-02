use iced::{
    Element, Length, Task,
    widget::{column, container, text},
};

use crate::api::grpc::{API, api::ServersResponse};

#[derive(Debug, Default)]
pub struct ServersList;

#[derive(Debug, Clone)]
pub enum ServersListMessage {
    GetServersList,
    Success(ServersResponse),
    Failed(String),
}

impl ServersList {
    pub fn update(&mut self, message: ServersListMessage) -> Task<ServersListMessage> {
        match message {
            ServersListMessage::GetServersList => Task::perform(
                async move {
                    let response = API
                        .get_servers()
                        .await
                        .map_err(|status| status.message().to_string())?;

                    Ok(response)
                },
                |result| match result {
                    Ok(data) => ServersListMessage::Success(data),
                    Err(err) => ServersListMessage::Failed(err),
                },
            ),
            ServersListMessage::Success(_data) => Task::none(),
            ServersListMessage::Failed(_err) => Task::none(),
        }
    }

    pub fn view(state: &ServersList) -> Element<'_, ServersListMessage> {
        let content = column![text!("Test")];
        container(content).center(Length::Fill).into()
    }
}
