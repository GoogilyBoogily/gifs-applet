// SPDX-License-Identifier: GPL-3.0-or-later

mod media;
mod popup;
mod search;
mod settings;

use cosmic::Task;

use super::message::Message;
use super::model::AppModel;

impl AppModel {
    pub(super) fn handle_message(
        &mut self,
        message: Message,
    ) -> Task<cosmic::Action<Message>> {
        match message {
            Message::UpdateConfig(config) => {
                self.config = config;
            }
            Message::TogglePopup => return self.handle_toggle_popup(),
            Message::PopupClosed(id) => self.handle_popup_closed(id),
            Message::SearchInput(query) => return self.handle_search_input(query),
            Message::DebouncedSearch(query) => return self.handle_debounced_search(query),
            Message::SearchResults(results) => return self.handle_search_results(results),
            Message::SearchError(msg) => self.handle_search_error(msg),
            Message::ThumbnailLoaded(id, handle) => self.handle_thumbnail_loaded(id, handle),
            Message::ThumbnailFailed(id, msg) => Self::handle_thumbnail_failed(&id, &msg),
            Message::CopyGif(id) => return self.handle_copy_gif(id),
            Message::GifDownloaded(_id, bytes, url) => {
                return Self::handle_gif_downloaded(bytes, url);
            }
            Message::CopyResult(outcome) => return self.handle_copy_result(outcome),
            Message::ClearFeedback => self.handle_clear_feedback(),
            Message::OpenSettings => self.handle_open_settings(),
            Message::CloseSettings => self.handle_close_settings(),
            Message::ApiKeyInput(value) => self.handle_api_key_input(value),
            Message::SaveApiKey => return self.handle_save_api_key(),
        }
        Task::none()
    }
}
