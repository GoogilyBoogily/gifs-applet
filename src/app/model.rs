// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;

use crate::api::GifData;
use crate::config::Config;
use cosmic::cosmic_config;
use cosmic::iced::window::Id;

/// The application model stores app-specific state used to describe its interface and
/// drive its logic.
#[derive(Default)]
pub struct AppModel {
    /// Application state which is managed by the COSMIC runtime.
    pub(super) core: cosmic::Core,
    /// The popup id.
    pub(super) popup: Option<Id>,
    /// Configuration data that persists between application runs.
    pub(super) config: Config,
    /// Stores the latest search query for debounce comparison.
    pub(super) pending_query: Option<String>,
    /// Current GIF results (search or trending).
    pub(super) search_results: Vec<GifData>,
    /// Downloaded thumbnail images keyed by GIF id.
    pub(super) thumbnails: HashMap<String, cosmic::widget::image::Handle>,
    /// Current search query bound to the text input.
    pub(super) search_query: String,
    /// Current error message (API failure, missing key, etc.).
    pub(super) error: Option<String>,
    /// Whether an API request is in flight.
    pub(super) loading: bool,
    /// Whether a search has been performed since the popup was opened.
    pub(super) has_searched: bool,
    /// Transient feedback text shown after a copy operation.
    pub(super) copy_feedback: Option<String>,
    /// Config handler for writing config back to disk.
    pub(super) config_handler: Option<cosmic_config::Config>,
    /// Whether the settings view is shown in the popup.
    pub(super) show_settings: bool,
    /// Draft API key text input in settings.
    pub(super) api_key_input: String,
}

impl AppModel {
    pub(super) fn resolve_api_key(&self) -> Option<String> {
        std::env::var("GIPHY_API_KEY")
            .ok()
            .filter(|k| !k.is_empty())
            .or_else(|| {
                let key = &self.config.api_key;
                if key.is_empty() {
                    None
                } else {
                    Some(key.clone())
                }
            })
    }
}
