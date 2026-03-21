// SPDX-License-Identifier: GPL-3.0-or-later

use crate::api::GifData;
use crate::config::Config;
use cosmic::iced::window::Id;

#[derive(Debug, Clone)]
pub enum CopyOutcome {
    Success,
    Failed(String),
}

/// Messages emitted by the application and its widgets.
#[derive(Debug, Clone)]
pub enum Message {
    TogglePopup,
    PopupClosed(Id),
    UpdateConfig(Config),
    SearchInput(String),
    DebouncedSearch(String),
    SearchResults(Vec<GifData>),
    SearchError(String),
    ThumbnailLoaded(String, cosmic::widget::image::Handle),
    ThumbnailFailed(String, String),
    CopyGif(String),
    GifDownloaded(String, Vec<u8>, String),
    CopyResult(CopyOutcome),
    ClearFeedback,
    OpenSettings,
    CloseSettings,
    ApiKeyInput(String),
    SaveApiKey,
}
