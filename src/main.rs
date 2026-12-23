use iced::{Element, Length, Size, Task, widget::container, window::Settings};
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

use crate::{
    config::CONFIG,
    pages::{
        authentication::{AuthenticationMessage, AuthenticationState},
        server_list::{ServersList, ServersListMessage},
        server_panel::{ServerPanel, ServerPanelMessage},
    },
    storage::Storage,
};
mod api;
mod autlibinjector;
mod config;
mod downloader;
mod pages;
mod storage;

#[derive(Debug, Clone)]
pub enum Message {
    Authentication(AuthenticationMessage),
    ServersList(ServersListMessage),
    ServerPanel(ServerPanelMessage),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Page {
    Authentication,
    ServersList,
    ServerPanel,
}

pub struct App {
    pub current_page: Page,
    pub auth: AuthenticationState,
    pub servers_list: ServersList,
    pub server_panel: Option<ServerPanel>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            current_page: Page::Authentication,
            auth: AuthenticationState::default(),
            servers_list: ServersList::default(),
            server_panel: None,
        }
    }
}

impl App {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Authentication(auth_msg) => {
                if let AuthenticationMessage::Success(_) = &auth_msg {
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

            Message::ServersList(ServersListMessage::SelectServer(profile_uuid)) => {
                let (panel, task) = ServerPanel::default(profile_uuid);
                self.server_panel = Some(panel);
                self.current_page = Page::ServerPanel;

                task.map(Message::ServerPanel)
            }

            Message::ServerPanel(panel_msg) => {
                if let Some(panel) = &mut self.server_panel {
                    panel.update(panel_msg).map(Message::ServerPanel)
                } else {
                    Task::none()
                }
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
            Page::ServerPanel => {
                if let Some(panel) = &self.server_panel {
                    ServerPanel::view(panel).map(Message::ServerPanel)
                } else {
                    ServersList::view(&self.servers_list).map(Message::ServersList)
                }
            }
        };

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

fn main() -> iced::Result {
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,iced=warn".into()))
        .with(fmt::layer().compact())
        .init();

    Storage::init_dir();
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
