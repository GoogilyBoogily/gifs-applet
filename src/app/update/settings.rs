// SPDX-License-Identifier: GPL-3.0-or-later

use cosmic::cosmic_config::CosmicConfigEntry;
use cosmic::Task;

use crate::app::message::Message;
use crate::app::model::AppModel;

impl AppModel {
    pub(in crate::app) fn handle_open_settings(&mut self) {
        self.show_settings = true;
        self.api_key_input.clone_from(&self.config.api_key);
    }

    pub(in crate::app) fn handle_close_settings(&mut self) {
        self.show_settings = false;
        self.api_key_input.clear();
    }

    pub(in crate::app) fn handle_api_key_input(&mut self, value: String) {
        self.api_key_input = value;
    }

    pub(in crate::app) fn handle_save_api_key(&mut self) -> Task<cosmic::Action<Message>> {
        self.config.api_key.clone_from(&self.api_key_input);

        if let Some(ref handler) = self.config_handler
            && let Err(why) = self.config.write_entry(handler)
        {
            tracing::error!(%why, "failed to save config");
        }

        self.show_settings = false;
        self.api_key_input.clear();
        self.handle_load_trending()
    }
}
