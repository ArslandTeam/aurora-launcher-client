use iced::{
    Element, Length, Task,
    widget::{button, column, container, row, scrollable, space, text},
};
use iced_mc_skin::{AnimationMode, ArmVariant, SkinProgram};

use crate::api::grpc::{API, api::ServersResponse};

// #[derive()]
pub struct ServersList {
    servers_list: ServersResponse,
    skin: SkinProgram,
}

#[derive(Debug, Clone)]
pub enum ServersListMessage {
    GetServersList,
    Success(ServersResponse),
    Failed(String),
    SelectServer(String),
}

impl ServersList {
    pub fn default() -> Self {
        let mut skin = SkinProgram::new(ArmVariant::Classic, AnimationMode::Idle);
        let img = image::load_from_memory(include_bytes!("../assets/steve.png"))
            .unwrap()
            .to_rgba8();
        skin.set_skin(img.into_raw());

        Self {
            servers_list: ServersResponse::default(),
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
            ServersListMessage::Success(data) => {
                self.servers_list = data;
                Task::none()
            }
            ServersListMessage::Failed(_err) => Task::none(),
            ServersListMessage::SelectServer(_) => Task::none(),
        }
    }

    pub fn view(state: &ServersList) -> Element<'_, ServersListMessage> {
        let servers_buttons: Vec<Element<'_, ServersListMessage>> = state
            .servers_list
            .servers
            .iter()
            .filter_map(|server| {
                let info = server.server_info.as_ref()?;
                Some(
                    button(text(&info.title))
                        .on_press(ServersListMessage::SelectServer(
                            server.profile_uuid.clone(),
                        ))
                        .into(),
                )
            })
            .collect();

        let servers_list = column(servers_buttons).spacing(10);

        let scroll_bar_server = scrollable(servers_list).direction(
            scrollable::Direction::Vertical(scrollable::Scrollbar::new().scroller_width(100)),
        );

        let skin_widget = state
            .skin
            .view()
            .width(Length::Fixed(240.0))
            .height(Length::Fixed(360.0));

        let layout = row![skin_widget, space::horizontal(), scroll_bar_server];

        container(layout).center(Length::Fill).into()
    }
}
