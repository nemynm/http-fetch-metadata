// This file is part of http-fetch-metadata.
// SPDX-FileCopyrightText: 2026 nemynm
// SPDX-License-Identifier: MIT OR Apache-2.0

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![doc = include_str!("../README.md")]

// Modules
mod dest;
mod error;
mod mode;
mod parser;
mod site;
mod user;

// Exports
pub use dest::FetchDest;
pub use error::ParseError;
pub use mode::FetchMode;
pub use site::FetchSite;
pub use user::FetchUser;
