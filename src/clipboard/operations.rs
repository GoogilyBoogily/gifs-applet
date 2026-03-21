// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::Cursor;
use wl_clipboard_rs::copy::{MimeSource, MimeType, Options, Source};

use super::error::ClipboardError;

/// Copy GIF to clipboard advertising multiple MIME types simultaneously
/// so that any target application can request whichever format it supports.
pub fn copy_to_clipboard(gif_data: &[u8], url: &str) -> Result<(), ClipboardError> {
    let mut sources = vec![MimeSource {
        source: Source::Bytes(gif_data.to_owned().into()),
        mime_type: MimeType::Specific("image/gif".to_owned()),
    }];

    if let Ok(img) = image::load_from_memory_with_format(gif_data, image::ImageFormat::Gif) {
        let mut png_bytes = Vec::new();
        if img
            .write_to(&mut Cursor::new(&mut png_bytes), image::ImageFormat::Png)
            .is_ok()
        {
            sources.push(MimeSource {
                source: Source::Bytes(png_bytes.into()),
                mime_type: MimeType::Specific("image/png".to_owned()),
            });
        }
    }

    sources.push(MimeSource {
        source: Source::Bytes(url.as_bytes().to_vec().into()),
        mime_type: MimeType::Text,
    });

    let opts = Options::new();
    opts.copy_multi(sources)?;
    Ok(())
}
