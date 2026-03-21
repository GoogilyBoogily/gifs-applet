// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::Config;
use cosmic::Task;
use cosmic::cosmic_config::{self, CosmicConfigEntry};
use cosmic::iced::{Subscription, window::Id};
use cosmic::prelude::*;

use super::message::Message;
use super::model::AppModel;

pub(super) const APP_ID: &str = "com.github.googilyboogily.gif-search";

/// Create a COSMIC application from the app model.
impl cosmic::Application for AppModel {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = APP_ID;

    fn core(&self) -> &cosmic::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::Core {
        &mut self.core
    }

    fn init(
        core: cosmic::Core,
        _flags: Self::Flags,
    ) -> (Self, Task<cosmic::Action<Self::Message>>) {
        let (config_handler, config) =
            match cosmic_config::Config::new(Self::APP_ID, Config::VERSION) {
                Ok(context) => {
                    let config = match Config::get_entry(&context) {
                        Ok(config) => config,
                        Err((errors, config)) => {
                            for why in errors {
                                tracing::error!(%why, "error loading app config");
                            }
                            config
                        }
                    };
                    (Some(context), config)
                }
                Err(why) => {
                    tracing::error!(%why, "failed to create config handler");
                    (None, Config::default())
                }
            };

        let app = Self {
            core,
            config,
            config_handler,
            ..Default::default()
        };

        (app, Task::none())
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn view(&self) -> Element<'_, Self::Message> {
        self.panel_button_view()
    }

    fn view_window(&self, _id: Id) -> Element<'_, Self::Message> {
        self.popup_view()
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        self.config_subscription()
    }

    fn update(&mut self, message: Self::Message) -> Task<cosmic::Action<Self::Message>> {
        self.handle_message(message)
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}
