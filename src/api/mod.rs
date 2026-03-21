// SPDX-License-Identifier: GPL-3.0-or-later

mod client;
mod error;
mod types;

pub use client::{download_image, search_gifs, trending_gifs};
pub use types::GifData;
