// SPDX-License-Identifier: GPL-3.0-or-later

use cosmic::iced::Subscription;

use crate::config::Config;

use super::message::Message;
use super::model::AppModel;

impl AppModel {
    pub(super) fn config_subscription(&self) -> Subscription<Message> {
        self.core
            .watch_config::<Config>(super::applet::APP_ID)
            .map(|update| {
                for why in update.errors {
                    tracing::error!(?why, "app config error");
                }

                Message::UpdateConfig(update.config)
            })
    }
}
