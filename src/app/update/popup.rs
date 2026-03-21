// SPDX-License-Identifier: GPL-3.0-or-later

use cosmic::iced::{window::Id, Limits};
use cosmic::iced_winit::commands::popup::{destroy_popup, get_popup};
use cosmic::Task;

use crate::app::message::Message;
use crate::app::model::AppModel;

impl AppModel {
    pub(in crate::app) fn handle_toggle_popup(&mut self) -> Task<cosmic::Action<Message>> {
        if let Some(p) = self.popup.take() {
            return destroy_popup(p);
        }

        let new_id = Id::unique();
        self.popup.replace(new_id);
        let mut popup_settings = self.core.applet.get_popup_settings(
            self.core.main_window_id().expect("main window must exist for popup"),
            new_id,
            None,
            None,
            None,
        );
        popup_settings.positioner.size_limits = Limits::NONE
            .max_width(372.0)
            .min_width(300.0)
            .min_height(200.0)
            .max_height(1080.0);
        Task::batch([
            get_popup(popup_settings),
            self.handle_load_trending(),
        ])

    }

    pub(in crate::app) fn handle_popup_closed(&mut self, id: Id) {
        if self.popup.as_ref() == Some(&id) {
            self.popup = None;
            self.search_query.clear();
            self.search_results.clear();
            self.thumbnails.clear();
            self.error = None;
            self.loading = false;
            self.copy_feedback = None;
            self.has_searched = false;
            self.show_settings = false;
            self.api_key_input.clear();
        }
    }
}
