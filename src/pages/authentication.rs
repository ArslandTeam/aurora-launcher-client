use iced::{
    Border, Element, Length, Task, Theme,
    alignment::Horizontal,
    widget::{button, column, container, text, text_input},
};

use crate::api::grpc::{API, api::AuthResponse};

#[derive(Debug, Default)]
pub struct AuthenticationState {
    pub username: String,
    pub password: String,
    pub sumbit: bool,
}

#[derive(Debug, Clone)]
pub enum AuthenticationMessage {
    UsernameChanged(String),
    PasswordChanged(String),
    Login,
    LoginSuccess(AuthResponse),
    LoginFailed(String),
}

impl AuthenticationState {
    pub fn update(&mut self, message: AuthenticationMessage) -> Task<AuthenticationMessage> {
        match message {
            AuthenticationMessage::UsernameChanged(value) => {
                self.username = value;
                Task::none()
            }

            AuthenticationMessage::PasswordChanged(value) => {
                self.password = value;
                Task::none()
            }

            AuthenticationMessage::Login => {
                if self.sumbit {
                    return Task::none();
                }

                self.sumbit = true;
                let login = self.username.clone();
                let password = self.password.clone();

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
                        Ok(data) => AuthenticationMessage::LoginSuccess(data),
                        Err(err) => AuthenticationMessage::LoginFailed(err),
                    },
                )
            }

            AuthenticationMessage::LoginSuccess(_data) => {
                self.sumbit = false;
                Task::none()
            }

            AuthenticationMessage::LoginFailed(_err) => {
                self.sumbit = false;
                Task::none()
            }
        }
    }

    pub fn view(state: &AuthenticationState) -> Element<'_, AuthenticationMessage> {
        let username = text_input("Логин", &state.username)
            .on_input(AuthenticationMessage::UsernameChanged)
            .padding(10)
            .style(|theme: &Theme, status| {
                let mut style = text_input::default(theme, status);
                style.border.radius = 17.0.into();
                style
            });

        let password = text_input("Пароль", &state.password)
            .secure(true)
            .on_input(AuthenticationMessage::PasswordChanged)
            .padding(10)
            .style(|theme: &Theme, status| {
                let mut style = text_input::default(theme, status);
                style.border.radius = 17.0.into();
                style
            });

        let login_button = button(text("Вход").center())
            .on_press_maybe((!state.sumbit).then_some(AuthenticationMessage::Login))
            .style(|theme: &Theme, status| {
                let mut style = button::primary(theme, status);
                style.border.radius = 17.0.into();
                style
            })
            .width(194)
            .height(35);

        let content = column![
            text!("Авторизация").size(32),
            username,
            password,
            login_button,
        ]
        .spacing(15)
        .width(Length::Fixed(300.0))
        .align_x(Horizontal::Center);

        container(content).center(Length::Fill).into()
    }
}
