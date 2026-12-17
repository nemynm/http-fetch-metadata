// This file is part of http-fetch-metadata.
// SPDX-FileCopyrightText: 2026 nemynm
// SPDX-License-Identifier: MIT OR Apache-2.0

//! RFC 9651 Item parsing and validation for Fetch Metadata headers.

// Crate imports
use crate::error::ParseError;

/// `classify` must return a known variant only when the entire slice matches
/// a known RFC 9651 token byte for byte. That equality proves the input is
/// a complete, valid Item, so the fast path can skip parsing.
/// Matching only the prefix before `;` would bypass parameter validation.
///
/// Classifiers deliberately use equality guards instead of byte-string
/// patterns. In ARM64 tests with rustc 1.97.1, guards produced wider
/// comparisons and faster, smaller code. They also expose individual
/// branches to coverage tools.
///
/// Add each spelling to `tests/known/mod.rs` for the grammar and fuzz checks.
pub(super) fn token<T: PartialEq>(
    value: &[u8],
    unknown: T,
    classify: impl Fn(&[u8]) -> T,
) -> Result<T, ParseError> {
    let known = classify(value);
    if known != unknown {
        return Ok(known);
    }
    match parse_item(value)? {
        BareItem::Token(token) if token.len() == value.len() => Ok(unknown),
        BareItem::Token(token) => Ok(classify(token)),
        _ => Err(ParseError::Malformed),
    }
}

pub(super) fn boolean(value: &[u8]) -> Result<bool, ParseError> {
    match value {
        b"?1" => return Ok(true),
        b"?0" => return Ok(false),
        _ => {}
    }
    match parse_item(value)? {
        BareItem::Boolean(flag) => Ok(flag),
        _ => Err(ParseError::Malformed),
    }
}

enum BareItem<'a> {
    Token(&'a [u8]),
    Boolean(bool),
    Other,
}

// Parse one RFC 9651 §4.2.3 Item. The header API also accepts surrounding SP and HTAB.
fn parse_item(value: &[u8]) -> Result<BareItem<'_>, ParseError> {
    let mut input = Input(value);
    input.take_while(is_ows);
    let item = input.bare_item().ok_or(ParseError::Malformed)?;

    // RFC 9651 §§4.2.3.2–4.2.3.3. Only spaces may precede the key after ';'.
    while input.consume(b';') {
        input.take_while(|b| b == b' ');
        if !matches!(input.next(), Some(b'a'..=b'z' | b'*')) {
            return Err(ParseError::Malformed);
        }
        input.take_while(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-' | b'.' | b'*'));
        if input.consume(b'=') {
            input.bare_item().ok_or(ParseError::Malformed)?;
        }
    }

    // A separator takes precedence over a type mismatch. Never parse a second Item.
    input.take_while(is_ows);
    match input.next() {
        None => Ok(item),
        Some(b',') => Err(ParseError::MultipleValues),
        _ => Err(ParseError::Malformed),
    }
}

fn is_ows(b: u8) -> bool {
    matches!(b, b' ' | b'\t')
}

// RFC 9651 §4.2.6. After the first byte, a Token allows tchar plus ':' and '/'.
fn is_token_byte(b: u8) -> bool {
    const TOKEN_BYTES: [bool; 256] = {
        let mut table = [false; 256];
        let allowed =
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!#$%&'*+-.^_`|~:/";
        let mut i = 0;
        while i < allowed.len() {
            table[allowed[i] as usize] = true;
            i += 1;
        }
        table
    };
    TOKEN_BYTES[usize::from(b)]
}

struct Input<'a>(&'a [u8]);

impl<'a> Input<'a> {
    fn next(&mut self) -> Option<u8> {
        let (byte, rest) = self.0.split_first()?;
        self.0 = rest;
        Some(*byte)
    }

    fn consume(&mut self, byte: u8) -> bool {
        if let Some(rest) = self.0.strip_prefix(&[byte]) {
            self.0 = rest;
            true
        } else {
            false
        }
    }

    fn take_while(&mut self, predicate: impl Fn(u8) -> bool) -> &'a [u8] {
        let len = self
            .0
            .iter()
            .position(|&b| !predicate(b))
            .unwrap_or(self.0.len());
        let (prefix, rest) = self.0.split_at(len);
        self.0 = rest;
        prefix
    }

    // RFC 9651 §4.2.3.1. The first byte determines which grammar to parse.
    fn bare_item(&mut self) -> Option<BareItem<'a>> {
        let start = self.0;
        match self.next()? {
            b'A'..=b'Z' | b'a'..=b'z' | b'*' => {
                // Include the start byte, which already passed the stricter first-byte check.
                let rest = self.take_while(is_token_byte);
                return start.get(..=rest.len()).map(BareItem::Token);
            }
            b'?' => {
                return match self.next()? {
                    b'0' => Some(BareItem::Boolean(false)),
                    b'1' => Some(BareItem::Boolean(true)),
                    _ => None,
                };
            }
            b'0'..=b'9' => self.number(1)?,
            b'-' => self.number(0)?,
            b'@' => {
                self.consume(b'-');
                self.integer(0)?;
            }
            b':' => self.byte_sequence()?,
            b'"' => self.string()?,
            b'%' => self.display_string()?,
            _ => return None,
        }
        Some(BareItem::Other)
    }

    // Stop on the first excess byte, even if the rest of the field is huge.
    fn take_bounded(&mut self, max: usize, predicate: impl Fn(u8) -> bool) -> Option<usize> {
        let mut len = 0;
        while self.0.first().is_some_and(|&b| predicate(b)) {
            if len == max {
                return None;
            }
            self.next();
            len += 1;
        }
        Some(len)
    }

    // RFC 9651 §§4.2.4 and 4.2.9. Integers and dates share a 15-digit limit.
    // Dispatch consumed one digit for an unsigned number, or just the sign or date marker.
    fn integer(&mut self, digits_read: usize) -> Option<usize> {
        let digits = digits_read + self.take_bounded(15 - digits_read, |b| b.is_ascii_digit())?;
        (digits != 0).then_some(digits)
    }

    fn number(&mut self, digits_read: usize) -> Option<()> {
        let whole = self.integer(digits_read)?;
        if self.consume(b'.') {
            if whole > 12 {
                return None;
            }
            if self.take_bounded(3, |b| b.is_ascii_digit())? == 0 {
                return None;
            }
        }
        Some(())
    }

    fn byte_sequence(&mut self) -> Option<()> {
        let digits = self.take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/'));
        // RFC 9651 §4.2.7. A partial quartet needs at least two symbols.
        // Allow missing padding and ignore unused bits in the last symbol.
        let max_padding = match digits.len() % 4 {
            0 => 0,
            2 => 2,
            3 => 1,
            _ => return None,
        };
        self.take_bounded(max_padding, |b| b == b'=')?;
        self.consume(b':').then_some(())
    }

    // RFC 9651 §4.2.5. Only double quotes and backslashes can be escaped.
    fn string(&mut self) -> Option<()> {
        loop {
            match self.next()? {
                b'"' => return Some(()),
                b'\\' => match self.next()? {
                    b'"' | b'\\' => {}
                    _ => return None,
                },
                b' '..=b'~' => {}
                _ => return None,
            }
        }
    }

    // RFC 9651 §4.2.10. Display Strings use lowercase percent escapes for
    // UTF-8 bytes. A backslash is literal.
    fn display_string(&mut self) -> Option<()> {
        self.consume(b'"').then_some(())?;
        loop {
            match self.next()? {
                b'"' => return Some(()),
                b'%' => self.escaped_char()?,
                b' '..=b'~' => {}
                _ => return None,
            }
        }
    }

    // Non-ASCII bytes must all be escaped. Verify one UTF-8 scalar at a time.
    fn escaped_char(&mut self) -> Option<()> {
        let first = self.hex_byte()?;
        let width = match first {
            0..=0x7f => return Some(()),
            0xc2..=0xdf => 2,
            0xe0..=0xef => 3,
            0xf0..=0xf4 => 4,
            _ => return None,
        };
        let mut bytes = [first, 0, 0, 0];
        for byte in &mut bytes[1..width] {
            self.consume(b'%').then_some(())?;
            *byte = self.hex_byte()?;
        }
        core::str::from_utf8(&bytes[..width]).ok()?;
        Some(())
    }

    fn hex_byte(&mut self) -> Option<u8> {
        fn digit(b: u8) -> Option<u8> {
            match b {
                b'0'..=b'9' => Some(b - b'0'),
                b'a'..=b'f' => Some(b - b'a' + 10),
                _ => None,
            }
        }

        Some(digit(self.next()?)? << 4 | digit(self.next()?)?)
    }
}
