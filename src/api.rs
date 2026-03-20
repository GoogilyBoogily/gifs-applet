// SPDX-License-Identifier: GPL-3.0-or-later

/// Represents a single GIF result from the API.
#[derive(Debug, Clone)]
pub struct GifData {
    pub id: String,
    pub title: String,
}
