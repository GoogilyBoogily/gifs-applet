// SPDX-License-Identifier: GPL-3.0-or-later

//! Animated GIF widget — a fixed version of libcosmic's `animated-image` feature.
//!
//! Upstream `frames.rs` is broken against the current iced API, so we carry a
//! minimal, corrected copy that only supports GIF decoding from in-memory bytes.

use std::fmt;
use std::io;
use std::time::{Duration, Instant};

use cosmic::iced::ContentFit;
use cosmic::iced_core::image::{self, Renderer as ImageRenderer};
use cosmic::iced_core::mouse::Cursor;
use cosmic::iced_core::widget::{tree, Tree};
use cosmic::iced_core::{
    layout, mouse, renderer, window, Clipboard, Element, Event, Layout, Length, Rectangle, Shell,
    Size, Vector, Widget,
};
use image::Handle;
use ::image as image_rs;
use image_rs::codecs::gif::GifDecoder;
use image_rs::AnimationDecoder;

/// Creates a new [`AnimatedImage`] widget that borrows the given [`Frames`].
#[must_use]
pub fn animated_image(frames: &Frames) -> AnimatedImage<'_> {
    AnimatedImage::new(frames)
}

// ── Frames ──────────────────────────────────────────────────────────────────

/// Decoded GIF frames with per-frame delay information.
#[derive(Clone)]
#[allow(clippy::struct_field_names)]
pub struct Frames {
    first: Frame,
    frames: Vec<Frame>,
    total_bytes: u64,
}

impl fmt::Debug for Frames {
    #[cold]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Frames").finish()
    }
}

impl Frames {
    /// Decode [`Frames`] from raw GIF bytes.
    ///
    /// This should be called on a blocking thread (`spawn_blocking`) because
    /// decoding is CPU-intensive.
    ///
    /// # Errors
    ///
    /// Returns an error if the bytes are not a valid GIF or decoding fails.
    pub fn from_gif_bytes(bytes: &[u8]) -> Result<Self, image_rs::ImageError> {
        let decoder = GifDecoder::new(io::Cursor::new(bytes))?;
        let frames: Vec<Frame> = decoder
            .into_frames()
            .map(|r: Result<image_rs::Frame, image_rs::ImageError>| r.map(Frame::from))
            .collect::<Result<Vec<_>, _>>()?;

        let first = frames
            .first()
            .expect("GIF must contain at least one frame")
            .clone();

        let total_bytes = frames
            .iter()
            .map(|f| match &f.handle {
                Handle::Rgba {
                    pixels, ..
                } => pixels.len(),
                Handle::Bytes(_, b) => b.len(),
                Handle::Path(_, _) => 0,
            })
            .sum::<usize>() as u64;

        Ok(Self {
            first,
            frames,
            total_bytes,
        })
    }
}

// ── Frame ───────────────────────────────────────────────────────────────────

#[derive(Clone)]
struct Frame {
    delay: Duration,
    handle: Handle,
}

impl From<image_rs::Frame> for Frame {
    fn from(frame: image_rs::Frame) -> Self {
        let (width, height) = frame.buffer().dimensions();
        let delay = frame.delay().into();
        let handle = Handle::from_rgba(width, height, frame.into_buffer().into_vec());
        Self { delay, handle }
    }
}

// ── Widget state ────────────────────────────────────────────────────────────

struct State {
    index: usize,
    current: Current,
    total_bytes: u64,
}

struct Current {
    frame: Frame,
    started: Instant,
}

impl From<Frame> for Current {
    fn from(frame: Frame) -> Self {
        Self {
            started: Instant::now(),
            frame,
        }
    }
}

// ── AnimatedImage widget ────────────────────────────────────────────────────

/// A widget that displays an animated GIF while keeping aspect ratio.
#[derive(Debug)]
pub struct AnimatedImage<'a> {
    frames: &'a Frames,
    width: Length,
    height: Length,
    content_fit: ContentFit,
}

impl<'a> AnimatedImage<'a> {
    #[must_use]
    fn new(frames: &'a Frames) -> Self {
        Self {
            frames,
            width: Length::Shrink,
            height: Length::Shrink,
            content_fit: ContentFit::Contain,
        }
    }

    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    #[must_use]
    pub fn content_fit(mut self, content_fit: ContentFit) -> Self {
        self.content_fit = content_fit;
        self
    }
}

impl<Message, Renderer> Widget<Message, cosmic::Theme, Renderer> for AnimatedImage<'_>
where
    Renderer: ImageRenderer<Handle = Handle>,
{
    fn size(&self) -> Size<Length> {
        Size::new(self.width, self.height)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            index: 0,
            current: self.frames.first.clone().into(),
            total_bytes: self.frames.total_bytes,
        })
    }

    fn diff(&mut self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();

        // Reset state if a different Frames is used with the same widget tree.
        if state.total_bytes != self.frames.total_bytes {
            *state = State {
                index: 0,
                current: self.frames.first.clone().into(),
                total_bytes: self.frames.total_bytes,
            };
        }
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let image_size = renderer
            .measure_image(&self.frames.first.handle)
            .unwrap_or_default();
        let image_size = Size::new(image_size.width as f32, image_size.height as f32);
        let bounds = limits.resolve(self.width, self.height, image_size);
        let full_size = self.content_fit.fit(image_size, bounds);

        let final_size = Size {
            width: match self.width {
                Length::Shrink => f32::min(bounds.width, full_size.width),
                _ => bounds.width,
            },
            height: match self.height {
                Length::Shrink => f32::min(bounds.height, full_size.height),
                _ => bounds.height,
            },
        };

        layout::Node::new(final_size)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor_position: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();

        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let elapsed = now.duration_since(state.current.started);

            if elapsed > state.current.frame.delay {
                state.index = (state.index + 1) % self.frames.frames.len();
                state.current = self.frames.frames[state.index].clone().into();
                shell.request_redraw_at(window::RedrawRequest::At(
                    *now + state.current.frame.delay,
                ));
            } else {
                let remaining = state.current.frame.delay.saturating_sub(elapsed);
                shell.request_redraw_at(window::RedrawRequest::At(*now + remaining));
            }
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &cosmic::Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor_position: Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();

        let image_size = renderer
            .measure_image(&state.current.frame.handle)
            .unwrap_or_default();
        let image_size = Size::new(image_size.width as f32, image_size.height as f32);

        let bounds = layout.bounds();
        let adjusted_fit = self.content_fit.fit(image_size, bounds.size());

        let offset = Vector::new(
            (bounds.width - adjusted_fit.width).max(0.0) / 2.0,
            (bounds.height - adjusted_fit.height).max(0.0) / 2.0,
        );

        let drawing_bounds = Rectangle {
            width: adjusted_fit.width,
            height: adjusted_fit.height,
            ..bounds
        };

        let render = |renderer: &mut Renderer| {
            let img = cosmic::iced_core::Image {
                handle: state.current.frame.handle.clone(),
                filter_method: image::FilterMethod::Linear,
                rotation: cosmic::iced_core::Radians(0.0),
                border_radius: cosmic::iced_core::border::Radius::default(),
                opacity: 1.0,
                snap: false,
            };
            renderer.draw_image(img, drawing_bounds + offset, *viewport);
        };

        if adjusted_fit.width > bounds.width || adjusted_fit.height > bounds.height {
            renderer.with_layer(bounds, render);
        } else {
            render(renderer);
        }
    }
}

impl<'a, Message, Renderer> From<AnimatedImage<'a>> for Element<'a, Message, cosmic::Theme, Renderer>
where
    Renderer: ImageRenderer<Handle = Handle> + 'a,
{
    fn from(gif: AnimatedImage<'a>) -> Self {
        Element::new(gif)
    }
}
