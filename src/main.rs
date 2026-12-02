use iced::{Element, Length, Size, Task, widget::container, window::Settings};

use crate::{
    config::CONFIG,
    pages::{
        authentication::{AuthenticationMessage, AuthenticationState},
        server_list::{ServersList, ServersListMessage},
    },
};
mod api;
mod config;
mod pages;

#[derive(Debug, Clone)]
pub enum Message {
    Authentication(AuthenticationMessage),
    ServersList(ServersListMessage),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Page {
    Authentication,
    ServersList,
}

pub struct App {
    pub current_page: Page,
    pub auth: AuthenticationState,
    pub servers_list: ServersList,
}

impl Default for App {
    fn default() -> Self {
        Self {
            current_page: Page::Authentication,
            auth: AuthenticationState::default(),
            servers_list: ServersList::default(),
        }
    }
}

impl App {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Authentication(auth_msg) => {
                if let AuthenticationMessage::LoginSuccess(user_data) = &auth_msg {
                    self.current_page = Page::ServersList;

                    let auth_task = self.auth.update(auth_msg).map(Message::Authentication);
                    let servers_task = self
                        .servers_list
                        .update(ServersListMessage::GetServersList)
                        .map(Message::ServersList);

                    return Task::batch([auth_task, servers_task]);
                }

                self.auth.update(auth_msg).map(Message::Authentication)
            }

            Message::ServersList(servers_msg) => self
                .servers_list
                .update(servers_msg)
                .map(Message::ServersList),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let content = match self.current_page {
            Page::Authentication => {
                crate::pages::authentication::AuthenticationState::view(&self.auth)
                    .map(Message::Authentication)
            }
            Page::ServersList => crate::pages::server_list::ServersList::view(&self.servers_list)
                .map(Message::ServersList),
        };

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .settings(iced::Settings {
            id: Some(CONFIG.app_settings.id.clone()),
            ..Default::default()
        })
        .window(Settings {
            size: Size {
                width: CONFIG.app_settings.window_settings.width,
                height: CONFIG.app_settings.window_settings.height,
            },
            fullscreen: CONFIG.app_settings.window_settings.fullscreen,
            resizable: CONFIG.app_settings.window_settings.resizable,
            ..Default::default()
        })
        .run()
}
