// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::LazyLock;

use super::error::ApiError;
use super::types::{GifData, GiphyResponse};

const GIPHY_SEARCH_URL: &str = "https://api.giphy.com/v1/gifs/search";
const GIPHY_TRENDING_URL: &str = "https://api.giphy.com/v1/gifs/trending";
const DEFAULT_LIMIT: u32 = 25;

static HTTP_CLIENT: LazyLock<reqwest::Client> = LazyLock::new(reqwest::Client::new);

pub async fn search_gifs(
    api_key: &str,
    query: &str,
    offset: u32,
) -> Result<Vec<GifData>, ApiError> {
    if api_key.is_empty() {
        return Err(ApiError::NoApiKey);
    }

    let response = HTTP_CLIENT
        .get(GIPHY_SEARCH_URL)
        .query(&[
            ("api_key", api_key),
            ("q", query),
            ("rating", "g"),
        ])
        .query(&[("limit", DEFAULT_LIMIT), ("offset", offset)])
        .send()
        .await?
        .json::<GiphyResponse>()
        .await?;

    Ok(response.data)
}

pub async fn trending_gifs(api_key: &str, offset: u32) -> Result<Vec<GifData>, ApiError> {
    if api_key.is_empty() {
        return Err(ApiError::NoApiKey);
    }

    let response = HTTP_CLIENT
        .get(GIPHY_TRENDING_URL)
        .query(&[("api_key", api_key), ("rating", "g")])
        .query(&[("limit", DEFAULT_LIMIT), ("offset", offset)])
        .send()
        .await?
        .json::<GiphyResponse>()
        .await?;

    Ok(response.data)
}

pub async fn download_image(url: &str) -> Result<Vec<u8>, reqwest::Error> {
    let bytes = HTTP_CLIENT.get(url).send().await?.bytes().await?;
    Ok(bytes.to_vec())
}
