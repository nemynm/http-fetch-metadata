// This file is part of http-fetch-metadata.
// SPDX-FileCopyrightText: 2026 nemynm
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Request destinations reported by `Sec-Fetch-Dest`.

// Crate imports
use crate::{error::ParseError, parser};

/// The request destination reported by `Sec-Fetch-Dest`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FetchDest {
    /// `audio`.
    Audio,
    /// `audioworklet`.
    AudioWorklet,
    /// `document`.
    Document,
    /// `embed`.
    Embed,
    /// The `empty` token for Fetch’s empty destination.
    Empty,
    /// `font`.
    Font,
    /// `frame`.
    Frame,
    /// `iframe`.
    IFrame,
    /// `image`.
    Image,
    /// `json`.
    Json,
    /// `manifest`.
    Manifest,
    /// `object`.
    Object,
    /// `paintworklet`.
    PaintWorklet,
    /// `report`.
    Report,
    /// `script`.
    Script,
    /// `serviceworker`.
    ServiceWorker,
    /// `sharedworker`.
    SharedWorker,
    /// `style`.
    Style,
    /// `text`.
    Text,
    /// `track`.
    Track,
    /// `video`.
    Video,
    /// `webidentity`.
    WebIdentity,
    /// `worker`.
    Worker,
    /// `xslt`.
    Xslt,
    /// A valid but unrecognized token. All such tokens compare equal.
    /// Keep the original bytes if spelling matters.
    Unknown,
}

impl FetchDest {
    /// Parses one `Sec-Fetch-Dest` field value, matching tokens case-sensitively.
    ///
    /// Check for duplicate field lines before selecting or combining values.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError::MultipleValues`] for a comma after a complete Item
    /// and [`ParseError::Malformed`] for other errors, including non-token Items.
    pub fn parse(value: &[u8]) -> Result<Self, ParseError> {
        parser::token(value, Self::Unknown, |token| match token {
            t if t == b"audio" => Self::Audio,
            t if t == b"audioworklet" => Self::AudioWorklet,
            t if t == b"document" => Self::Document,
            t if t == b"embed" => Self::Embed,
            t if t == b"empty" => Self::Empty,
            t if t == b"font" => Self::Font,
            t if t == b"frame" => Self::Frame,
            t if t == b"iframe" => Self::IFrame,
            t if t == b"image" => Self::Image,
            t if t == b"json" => Self::Json,
            t if t == b"manifest" => Self::Manifest,
            t if t == b"object" => Self::Object,
            t if t == b"paintworklet" => Self::PaintWorklet,
            t if t == b"report" => Self::Report,
            t if t == b"script" => Self::Script,
            t if t == b"serviceworker" => Self::ServiceWorker,
            t if t == b"sharedworker" => Self::SharedWorker,
            t if t == b"style" => Self::Style,
            t if t == b"text" => Self::Text,
            t if t == b"track" => Self::Track,
            t if t == b"video" => Self::Video,
            t if t == b"webidentity" => Self::WebIdentity,
            t if t == b"worker" => Self::Worker,
            t if t == b"xslt" => Self::Xslt,
            _ => Self::Unknown,
        })
    }
}
