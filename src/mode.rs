// This file is part of http-fetch-metadata.
// SPDX-FileCopyrightText: 2026 nemynm
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Request modes reported by `Sec-Fetch-Mode`.

// Crate imports
use crate::{error::ParseError, parser};

/// The request mode reported by `Sec-Fetch-Mode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FetchMode {
    /// `cors`.
    Cors,
    /// `navigate`.
    Navigate,
    /// `no-cors`.
    NoCors,
    /// `same-origin`.
    SameOrigin,
    /// `websocket`.
    WebSocket,
    /// `webtransport`.
    WebTransport,
    /// A valid but unrecognized token. All such tokens compare equal.
    /// Keep the original bytes if spelling matters.
    Unknown,
}

impl FetchMode {
    /// Parses one `Sec-Fetch-Mode` field value, matching tokens case-sensitively.
    ///
    /// Check for duplicate field lines before selecting or combining values.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError::MultipleValues`] for a comma after a complete Item
    /// and [`ParseError::Malformed`] for other errors, including non-token Items.
    pub fn parse(value: &[u8]) -> Result<Self, ParseError> {
        parser::token(value, Self::Unknown, |token| match token {
            t if t == b"cors" => Self::Cors,
            t if t == b"navigate" => Self::Navigate,
            t if t == b"no-cors" => Self::NoCors,
            t if t == b"same-origin" => Self::SameOrigin,
            t if t == b"websocket" => Self::WebSocket,
            t if t == b"webtransport" => Self::WebTransport,
            _ => Self::Unknown,
        })
    }
}
