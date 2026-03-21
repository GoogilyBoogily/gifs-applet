// SPDX-License-Identifier: GPL-3.0-or-later

#[derive(Debug, thiserror::Error)]
pub enum ClipboardError {
    #[error("Wayland clipboard error: {0}")]
    WlClipboard(#[from] wl_clipboard_rs::copy::Error),
    #[error("Image conversion error: {0}")]
    ImageConversion(#[from] image::ImageError),
}
