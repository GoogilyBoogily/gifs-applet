// SPDX-License-Identifier: GPL-3.0-or-later

use wl_clipboard_rs::copy::{MimeSource, MimeType, Options, Source};

use super::error::ClipboardError;

/// Copy GIF to clipboard advertising `image/gif` and `text/plain` (URL fallback).
/// We intentionally do NOT advertise `image/png` because most apps prefer PNG
/// over GIF, which causes them to request the static first frame instead of the animation.
pub fn copy_to_clipboard(gif_data: &[u8], url: &str) -> Result<(), ClipboardError> {
    let sources = vec![
        MimeSource {
            source: Source::Bytes(gif_data.to_owned().into()),
            mime_type: MimeType::Specific("image/gif".to_owned()),
        },
        MimeSource {
            source: Source::Bytes(url.as_bytes().to_vec().into()),
            mime_type: MimeType::Text,
        },
    ];

    let opts = Options::new();
    opts.copy_multi(sources)?;
    Ok(())
}
