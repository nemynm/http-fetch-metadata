// This file is part of http-fetch-metadata.
// SPDX-FileCopyrightText: 2026 nemynm
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Site relationships reported by `Sec-Fetch-Site`.

// Crate imports
use crate::{error::ParseError, parser};

/// The site relationship reported by `Sec-Fetch-Site`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FetchSite {
    /// `same-origin`.
    SameOrigin,
    /// `same-site`.
    SameSite,
    /// `cross-site`.
    CrossSite,
    /// The literal `none` token. A missing field is distinct.
    None,
    /// A valid but unrecognized token. All such tokens compare equal.
    /// Keep the original bytes if spelling matters.
    Unknown,
}

impl FetchSite {
    /// Parses one `Sec-Fetch-Site` field value, matching tokens case-sensitively.
    ///
    /// Check for duplicate field lines before selecting or combining values.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError::MultipleValues`] for a comma after a complete Item
    /// and [`ParseError::Malformed`] for other errors, including non-token Items.
    pub fn parse(value: &[u8]) -> Result<Self, ParseError> {
        parser::token(value, Self::Unknown, |token| match token {
            t if t == b"same-origin" => Self::SameOrigin,
            t if t == b"same-site" => Self::SameSite,
            t if t == b"cross-site" => Self::CrossSite,
            t if t == b"none" => Self::None,
            _ => Self::Unknown,
        })
    }
}
