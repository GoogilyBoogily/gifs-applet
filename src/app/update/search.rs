// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Duration;

use cosmic::Task;

use crate::api::{self, GifData};
use crate::app::message::Message;
use crate::app::model::AppModel;
use crate::fl;

impl AppModel {
    pub(in crate::app) fn handle_search_input(
        &mut self,
        query: String,
    ) -> Task<cosmic::Action<Message>> {
        self.search_query.clone_from(&query);
        self.pending_query = Some(query.clone());
        cosmic::task::future(async move {
            tokio::time::sleep(Duration::from_millis(400)).await;
            Message::DebouncedSearch(query)
        })
        .map(cosmic::Action::App)
    }

    pub(in crate::app) fn handle_debounced_search(
        &mut self,
        query: String,
    ) -> Task<cosmic::Action<Message>> {
        if self.pending_query.as_deref() != Some(&query) {
            return Task::none();
        }

        self.pending_query = None;
        if query.is_empty() {
            self.has_searched = false;
            return self.handle_load_trending();
        }

        let Some(api_key) = self.resolve_api_key() else {
            self.error = Some(fl!("needs-api-key"));
            return Task::none();
        };

        self.loading = true;
        self.search_results.clear();
        self.thumbnails.clear();
        self.error = None;
        cosmic::task::future(async move {
            match api::search_gifs(&api_key, &query, 0).await {
                Ok(results) => Message::SearchResults(results),
                Err(e) => Message::SearchError(e.to_string()),
            }
        })
        .map(cosmic::Action::App)
    }

    pub(in crate::app) fn handle_load_trending(&mut self) -> Task<cosmic::Action<Message>> {
        let Some(api_key) = self.resolve_api_key() else {
            self.error = Some(fl!("needs-api-key"));
            return Task::none();
        };

        self.loading = true;
        self.search_results.clear();
        self.thumbnails.clear();
        self.error = None;
        cosmic::task::future(async move {
            match api::trending_gifs(&api_key, 0).await {
                Ok(results) => Message::SearchResults(results),
                Err(e) => Message::SearchError(e.to_string()),
            }
        })
        .map(cosmic::Action::App)
    }

    pub(in crate::app) fn handle_search_results(
        &mut self,
        results: Vec<GifData>,
    ) -> Task<cosmic::Action<Message>> {
        self.search_results = results;
        self.loading = false;
        self.has_searched = true;
        let tasks: Vec<_> = self
            .search_results
            .iter()
            .map(|gif| {
                let id = gif.id.clone();
                let url = gif.images.fixed_height_small.url.clone();
                cosmic::task::future(async move {
                    match api::download_image(&url).await {
                        Ok(bytes) => {
                            let result = tokio::task::spawn_blocking(move || {
                                crate::animated::Frames::from_gif_bytes(&bytes)
                            })
                            .await;
                            match result {
                                Ok(Ok(frames)) => Message::ThumbnailLoaded(id, frames),
                                Ok(Err(e)) => {
                                    Message::ThumbnailFailed(id, e.to_string())
                                }
                                Err(e) => {
                                    Message::ThumbnailFailed(id, e.to_string())
                                }
                            }
                        }
                        Err(e) => Message::ThumbnailFailed(id, e.to_string()),
                    }
                })
                .map(cosmic::Action::App)
            })
            .collect();
        Task::batch(tasks)
    }

    pub(in crate::app) fn handle_search_error(&mut self, msg: String) {
        self.error = Some(msg);
        self.loading = false;
    }
}
