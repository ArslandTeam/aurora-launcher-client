use iced::{
    Alignment, Element, Length, Task,
    widget::{Column, column, container, row, text},
};
use iced_mc_skin::{AnimationMode, ArmVariant, SkinProgram};

use crate::api::grpc::{API, api::ServersResponse};

// #[derive()]
pub struct ServersList {
    data: ServersResponse,
    skin: SkinProgram,
}

#[derive(Debug, Clone)]
pub enum ServersListMessage {
    GetServersList,
    Success(ServersResponse),
    Failed(String),
}

impl ServersList {
    pub fn default() -> Self {
        let mut skin = SkinProgram::new(ArmVariant::Classic, AnimationMode::Idle);
        let img = image::load_from_memory(include_bytes!("../assets/steve.png"))
            .unwrap()
            .to_rgba8();
        skin.set_skin(img.into_raw());

        Self {
            data: ServersResponse::default(),
            skin,
        }
    }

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
        let children: Vec<Element<'_, ServersListMessage>> = state
            .data
            .servers
            .iter()
            .map(|element| {
                text(
                    element
                        .server_info
                        .as_ref()
                        .map(|item| item.title.as_str())
                        .unwrap_or(""),
                )
                .into()
            })
            .collect();

        let servers_column = Column::with_children(children)
            .spacing(10)
            .width(Length::FillPortion(2));

        let skin_widget = state
            .skin
            .view()
            .width(Length::Fixed(240.0))
            .height(Length::Fixed(360.0));

        let layout = row![skin_widget, servers_column]
            .spacing(30)
            .padding(20)
            .align_y(Alignment::Center);

        container(layout).center(Length::Fill).into()
    }
}
