// SPDX-License-Identifier: GPL-3.0-or-later

use crate::fl;
use cosmic::iced::Length;
use cosmic::prelude::*;
use cosmic::widget;

use super::message::Message;
use super::model::AppModel;

impl AppModel {
    /// Renders the panel button for the applet.
    pub(super) fn panel_button_view(&self) -> Element<'_, Message> {
        self.core
            .applet
            .icon_button("com.github.googilyboogily.gifs-applet")
            .on_press(Message::TogglePopup)
            .into()
    }

    /// Renders the popup window content.
    pub(super) fn popup_view(&self) -> Element<'_, Message> {
        if self.show_settings {
            self.settings_view()
        } else {
            self.main_view()
        }
    }

    /// Renders the main search/browse view.
    fn main_view(&self) -> Element<'_, Message> {
        let search = widget::search_input(fl!("search-placeholder"), &self.search_query)
            .on_input(Message::SearchInput);

        let gear = widget::icon::from_name("emblem-system-symbolic")
            .size(16)
            .symbolic(true);
        let gear_btn = widget::button::icon(gear).on_press(Message::OpenSettings);

        let header = widget::row()
            .push(search)
            .push(gear_btn)
            .spacing(4)
            .align_y(cosmic::iced::Alignment::Center);

        let content: Element<'_, Message> = if self.loading {
            widget::container(widget::text::body(fl!("loading")))
                .center(Length::Fill)
                .into()
        } else if let Some(ref err) = self.error {
            widget::text::body(err.as_str()).into()
        } else if self.search_results.is_empty() {
            if self.has_searched {
                widget::text::body(fl!("no-results")).into()
            } else {
                widget::text::body(fl!("empty-state")).into()
            }
        } else {
            let thumbnails: Vec<Element<'_, Message>> = self
                .search_results
                .iter()
                .filter_map(|gif| {
                    self.thumbnails
                        .get(&gif.id)
                        .cloned()
                        .map(|handle| (gif.id.clone(), handle))
                })
                .map(|(id, handle)| {
                    widget::mouse_area(
                        widget::image(handle)
                            .width(110)
                            .height(110)
                            .content_fit(cosmic::iced::ContentFit::Cover),
                    )
                    .on_press(Message::CopyGif(id))
                    .into()
                })
                .collect();

            widget::scrollable(
                widget::flex_row(thumbnails)
                    .row_spacing(4)
                    .column_spacing(4)
                    .width(Length::Fill),
            )
            .into()
        };

        let mut col = widget::column().push(header).spacing(8).padding(8);

        if let Some(ref feedback) = self.copy_feedback {
            col = col.push(widget::text::body(feedback.as_str()));
        }

        col = col.push(content);
        col = col.push(widget::text(fl!("powered-by-giphy")).size(11));

        self.core.applet.popup_container(col).into()
    }

    /// Renders the settings view.
    fn settings_view(&self) -> Element<'_, Message> {
        let back = widget::icon::from_name("go-previous-symbolic")
            .size(16)
            .symbolic(true);
        let back_btn = widget::button::icon(back).on_press(Message::CloseSettings);

        let header = widget::row()
            .push(back_btn)
            .push(widget::text::title4(fl!("settings-title")))
            .spacing(8)
            .align_y(cosmic::iced::Alignment::Center);

        let api_key_input =
            widget::text_input(fl!("api-key-placeholder"), &self.api_key_input)
                .on_input(Message::ApiKeyInput)
                .password();

        let save_btn = widget::button::standard(fl!("save")).on_press(Message::SaveApiKey);

        let col = widget::column()
            .push(header)
            .push(widget::text::body(fl!("api-key-label")))
            .push(api_key_input)
            .push(save_btn)
            .spacing(8)
            .padding(8);

        self.core.applet.popup_container(col).into()
    }
}
