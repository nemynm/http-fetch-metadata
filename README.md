# http-fetch-metadata

[![Crates.io](https://img.shields.io/crates/v/http-fetch-metadata)](https://crates.io/crates/http-fetch-metadata)
[![Documentation](https://docs.rs/http-fetch-metadata/badge.svg)](https://docs.rs/http-fetch-metadata)
[![MSRV](https://img.shields.io/crates/msrv/http-fetch-metadata)](https://github.com/nemynm/http-fetch-metadata/actions/workflows/msrv.yml)
[![Tests](https://github.com/nemynm/http-fetch-metadata/actions/workflows/tests.yml/badge.svg?branch=main)](https://github.com/nemynm/http-fetch-metadata/actions/workflows/tests.yml)
[![Fuzz](https://github.com/nemynm/http-fetch-metadata/actions/workflows/fuzz.yml/badge.svg?branch=main)](https://github.com/nemynm/http-fetch-metadata/actions/workflows/fuzz.yml)
[![Coverage](https://raw.githubusercontent.com/nemynm/http-fetch-metadata/coverage/coverage.svg)](https://github.com/nemynm/http-fetch-metadata/actions/workflows/tests.yml)

Parse [Fetch Metadata](https://www.w3.org/TR/fetch-metadata/) request headers
using only Rust's `core` library. No dependencies, allocations or unsafe code.

Add `http-fetch-metadata = "0.1"` under `[dependencies]` in `Cargo.toml`.
Requires Rust 1.85 or later.

## Parsing headers

Each type exposes `parse(value: &[u8]) -> Result<Self, ParseError>`.
Pass the value of a single header without the header name.

**Check for duplicates before selecting or combining header values.**
Joining two lines can hide a duplicate if the comma ends up inside a
quoted string.

```rust
use http_fetch_metadata::{FetchDest, FetchMode, FetchSite, FetchUser};

assert_eq!(FetchSite::parse(b"cross-site"), Ok(FetchSite::CrossSite));
assert_eq!(FetchMode::parse(b"cors"), Ok(FetchMode::Cors));
assert_eq!(FetchDest::parse(b"empty"), Ok(FetchDest::Empty));
assert_eq!(FetchUser::parse(b"?1").map(FetchUser::is_activated), Ok(true));
```

| Header | Rust type | Accepted values |
| --- | --- | --- |
| `Sec-Fetch-Site` | `FetchSite` | Token, including `none` |
| `Sec-Fetch-Mode` | `FetchMode` | Token |
| `Sec-Fetch-Dest` | `FetchDest` | Token, including `empty` |
| `Sec-Fetch-User` | `FetchUser` | Boolean (`?1` or `?0`) |

Each parser accepts one [RFC 9651 Item](https://www.rfc-editor.org/rfc/rfc9651.html#section-4.2.3)
with optional surrounding spaces or tabs. It validates and discards parameters.

## Unknown values and errors

Token matching is case-sensitive. Valid but unrecognized tokens map to
`Unknown`. All unknown tokens for the same header compare equal. Keep the
original bytes if the exact spelling or parameters matter.

```rust
use http_fetch_metadata::{FetchDest, FetchMode, FetchSite, ParseError};

assert_eq!(FetchMode::parse(b"CORS"), Ok(FetchMode::Unknown));
assert_eq!(FetchDest::parse(b""), Err(ParseError::Malformed));
assert_eq!(FetchSite::parse(b"same-site, none"), Err(ParseError::MultipleValues));
```

The parser returns `MultipleValues` for a comma after a complete item and
`Malformed` for other errors, including a value of the wrong type.
Commas inside quoted strings are valid.

## Handling missing headers

Use `Option` to distinguish a missing header from an explicit value such as
`Sec-Fetch-Site: none` or `Sec-Fetch-User: ?0`. The parser accepts both
Boolean values. Under the [Fetch Metadata specification](https://www.w3.org/TR/fetch-metadata/#sec-fetch-user-header),
browsers send `Sec-Fetch-User: ?1` for user-activated navigations to
potentially trustworthy URLs and omit the header otherwise.

```rust
use http_fetch_metadata::FetchSite;

fn reported_cross_site(site: Option<FetchSite>) -> Option<bool> {
    match site {
        Some(FetchSite::CrossSite) => Some(true),
        Some(FetchSite::SameOrigin | FetchSite::SameSite) => Some(false),
        _ => None, // Missing, "none", unknown, or a future variant.
    }
}

assert_eq!(reported_cross_site(Some(FetchSite::CrossSite)), Some(true));
assert_eq!(reported_cross_site(None), None);
```

## Server integration

- Avoid using Fetch Metadata for authentication. Clients can supply
  arbitrary values and proxies can remove headers.
- For forward compatibility, the [specification](https://www.w3.org/TR/fetch-metadata/)
  recommends ignoring invalid `Sec-Fetch-Site`, `Sec-Fetch-Mode` and
  `Sec-Fetch-Dest` values.
- If a cacheable response depends on a header, add it to
  [`Vary`](https://www.w3.org/TR/fetch-metadata/#vary) alongside existing
  entries, for example `Vary: Accept-Encoding, Sec-Fetch-Site`.

### Using `http::HeaderMap`

Use `get_all()` to check for duplicate header values before parsing.

```rust,ignore
use http::HeaderMap;
use http_fetch_metadata::FetchSite;

fn fetch_site(headers: &HeaderMap) -> Option<FetchSite> {
    let mut values = headers.get_all("sec-fetch-site").iter();
    let value = values.next()?;

    if values.next().is_some() {
        return None;
    }

    FetchSite::parse(value.as_bytes()).ok()
}
```

This example returns `None` for missing, malformed or duplicate headers.
Valid but unrecognized tokens return `Some(FetchSite::Unknown)`.

## Security and correctness

The crate has not undergone an independent security audit.

The parser is fuzzed against an independent RFC 9651 implementation.
CI requires 100% measured line and branch coverage. It relies on the
coverage tools to include all relevant source files.

## Performance

Known header values use a fast path that avoids general Structured
Fields parsing. Parsing is allocation-free and linear in input size.

See [benchmarks](https://github.com/nemynm/http-fetch-metadata/tree/main/bench)
for methodology and instructions.

## License

Licensed under MIT or Apache 2.0, at your option.
