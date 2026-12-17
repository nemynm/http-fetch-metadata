// This file is part of http-fetch-metadata.
// SPDX-FileCopyrightText: 2026 nemynm
// SPDX-License-Identifier: MIT OR Apache-2.0

//! User activation reported by `Sec-Fetch-User`.

// Crate imports
use crate::{error::ParseError, parser};

/// The user activation flag reported by `Sec-Fetch-User`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FetchUser {
    /// Explicit activation (`?1`).
    True,
    /// Explicit lack of activation (`?0`). A missing field is distinct.
    False,
}

impl FetchUser {
    /// Parses one `Sec-Fetch-User` field value.
    ///
    /// Check for duplicate field lines before selecting or combining values.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError::MultipleValues`] for a comma after a complete Item
    /// and [`ParseError::Malformed`] for other errors, including non-Boolean Items.
    pub fn parse(value: &[u8]) -> Result<Self, ParseError> {
        Ok(if parser::boolean(value)? {
            Self::True
        } else {
            Self::False
        })
    }

    /// Returns whether the client reported user activation.
    #[must_use]
    pub const fn is_activated(self) -> bool {
        matches!(self, Self::True)
    }
}
