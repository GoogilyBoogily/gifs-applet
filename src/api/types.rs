// SPDX-License-Identifier: GPL-3.0-or-later

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct GiphyResponse {
    pub data: Vec<GifData>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GifData {
    pub id: String,
    pub images: GifImages,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GifImages {
    pub original: GifRendition,
    pub fixed_height_small: GifRendition,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GifRendition {
    pub url: String,
}
