use iced::{
    Element, Length, Task, Theme,
    alignment::Horizontal,
    widget::{button, column, container, text, text_input},
};

use crate::{
    api::grpc::{API, api::AuthResponse},
    config::CONFIG,
};

#[derive(Debug, Default)]
pub struct AuthenticationState {
    pub login: String,
    pub password: String,
    pub sumbit: bool,
}

#[derive(Debug, Clone)]
pub enum AuthenticationMessage {
    LoginChanged(String),
    PasswordChanged(String),
    Sumbit,
    Success(AuthResponse),
    Failed(String),
}

impl AuthenticationState {
    pub fn update(&mut self, message: AuthenticationMessage) -> Task<AuthenticationMessage> {
        match message {
            AuthenticationMessage::LoginChanged(value) => {
                self.login = value;
                Task::none()
            }

            AuthenticationMessage::PasswordChanged(value) => {
                self.password = value;
                Task::none()
            }

            AuthenticationMessage::Sumbit => {
                if self.sumbit {
                    return Task::none();
                }

                let login = self.login.clone();
                let password = self.password.clone();

                if login.is_empty() {
                    return Task::none();
                }

                self.sumbit = true;

                Task::perform(
                    async move {
                        let response = API
                            .auth(login, password)
                            .await
                            .map_err(|status| status.message().to_string())?;

                        API.set_token(Some(response.token.clone())).await;

                        Ok(response)
                    },
                    |result| match result {
                        Ok(data) => AuthenticationMessage::Success(data),
                        Err(err) => AuthenticationMessage::Failed(err),
                    },
                )
            }

            AuthenticationMessage::Success(_data) => {
                self.sumbit = false;
                Task::none()
            }

            AuthenticationMessage::Failed(_err) => {
                self.sumbit = false;
                Task::none()
            }
        }
    }

    pub fn view(state: &AuthenticationState) -> Element<'_, AuthenticationMessage> {
        let login = text_input("Логин", &state.login)
            .on_input(AuthenticationMessage::LoginChanged)
            .width(194)
            .align_x(Horizontal::Center)
            .style(|theme: &Theme, status| {
                let mut style = text_input::default(theme, status);
                style.border.radius = 17.0.into();
                style
            });

        let password = text_input("Пароль", &state.password)
            .secure(true)
            .on_input(AuthenticationMessage::PasswordChanged)
            .width(194)
            .align_x(Horizontal::Center)
            .style(|theme: &Theme, status| {
                let mut style = text_input::default(theme, status);
                style.border.radius = 17.0.into();
                style
            });

        let sumbit_button = button(text("Вход").center())
            .on_press_maybe((!state.sumbit).then_some(AuthenticationMessage::Sumbit))
            .style(|theme: &Theme, status| {
                let mut style = button::primary(theme, status);
                style.border.radius = 17.0.into();
                style
            })
            .width(194)
            .height(35);

        let content = column![
            text!("{}", CONFIG.app_settings.pretty_name).size(32),
            login,
            password,
            sumbit_button,
        ]
        .spacing(15)
        .width(Length::Fixed(300.0))
        .align_x(Horizontal::Center);

        container(content).center(Length::Fill).into()
    }
}
