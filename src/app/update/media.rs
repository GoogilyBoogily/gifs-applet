// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Duration;

use cosmic::Task;

use crate::api;
use crate::app::message::{CopyOutcome, Message};
use crate::app::model::AppModel;
use crate::clipboard;
use crate::fl;

impl AppModel {
    pub(in crate::app) fn handle_thumbnail_loaded(
        &mut self,
        id: String,
        handle: cosmic::widget::image::Handle,
    ) {
        self.thumbnails.insert(id, handle);
    }

    pub(in crate::app) fn handle_thumbnail_failed(id: &str, msg: &str) {
        tracing::warn!("Failed to load thumbnail for {id}: {msg}");
    }

    pub(in crate::app) fn handle_copy_gif(
        &self,
        id: String,
    ) -> Task<cosmic::Action<Message>> {
        let gif = self.search_results.iter().find(|g| g.id == id).cloned();
        if let Some(gif) = gif {
            let url = gif.images.original.url;
            return cosmic::task::future(async move {
                match api::download_image(&url).await {
                    Ok(bytes) => Message::GifDownloaded(id, bytes, url),
                    Err(e) => Message::CopyResult(CopyOutcome::Failed(e.to_string())),
                }
            })
            .map(cosmic::Action::App);
        }
        Task::none()
    }

    pub(in crate::app) fn handle_gif_downloaded(
        bytes: Vec<u8>,
        url: String,
    ) -> Task<cosmic::Action<Message>> {
        cosmic::task::future(async move {
            let result = tokio::task::spawn_blocking(move || {
                match clipboard::copy_to_clipboard(&bytes, &url) {
                    Ok(()) => CopyOutcome::Success,
                    Err(e) => CopyOutcome::Failed(e.to_string()),
                }
            })
            .await
            .unwrap_or_else(|_| CopyOutcome::Failed("Clipboard task panicked".to_owned()));
            Message::CopyResult(result)
        })
        .map(cosmic::Action::App)
    }

    #[allow(clippy::needless_pass_by_value)]
    pub(in crate::app) fn handle_copy_result(
        &mut self,
        outcome: CopyOutcome,
    ) -> Task<cosmic::Action<Message>> {
        self.copy_feedback = Some(match outcome {
            CopyOutcome::Success => fl!("copy-success"),
            CopyOutcome::Failed(reason) => {
                tracing::warn!("Copy failed: {reason}");
                fl!("copy-failed")
            }
        });
        cosmic::task::future(async {
            tokio::time::sleep(Duration::from_secs(2)).await;
            Message::ClearFeedback
        })
        .map(cosmic::Action::App)
    }

    pub(in crate::app) fn handle_clear_feedback(&mut self) {
        self.copy_feedback = None;
    }
}
