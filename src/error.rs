// This file is part of http-fetch-metadata.
// SPDX-FileCopyrightText: 2026 nemynm
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Shared parsing errors for Fetch Metadata headers.

// Core imports
use core::fmt;

/// An error parsing a Fetch Metadata field value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseError {
    /// The Item is malformed, has trailing data or has the wrong type for this field.
    Malformed,
    /// A comma follows a complete Item, possibly after spaces or tabs.
    ///
    /// This does not indicate how many field lines were received.
    MultipleValues,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Malformed => "malformed Fetch Metadata field value",
            Self::MultipleValues => "unexpected comma after Fetch Metadata item",
        })
    }
}

impl core::error::Error for ParseError {}
