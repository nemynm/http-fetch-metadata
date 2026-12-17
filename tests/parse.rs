// SPDX-License-Identifier: MIT OR Apache-2.0

mod known;

use http_fetch_metadata::{
    FetchDest, FetchMode, FetchSite, FetchUser,
    ParseError::{self, Malformed, MultipleValues},
};
use known::{DESTS, MODES, SITES};

#[test]
fn public_traits_and_errors() {
    fn traits<T: Clone + Copy + core::fmt::Debug + PartialEq + Eq>() {}
    traits::<FetchSite>();
    traits::<FetchMode>();
    traits::<FetchDest>();
    traits::<FetchUser>();
    traits::<ParseError>();

    let error: &dyn core::error::Error = &Malformed;
    assert_eq!(error.to_string(), "malformed Fetch Metadata field value");
    assert_eq!(
        MultipleValues.to_string(),
        "unexpected comma after Fetch Metadata item"
    );
}

// RFC 9651 §4.2.6, independent of the parser's byte table.
fn token_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'*'
}

fn token_continuation(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~:/".contains(&byte)
}

#[test]
fn known_spellings_are_bare_tokens() {
    // The fast path accepts the entire spelling without validating its syntax.
    let spellings = SITES
        .iter()
        .map(|&(s, _)| s)
        .chain(MODES.iter().map(|&(s, _)| s))
        .chain(DESTS.iter().map(|&(s, _)| s));
    for spelling in spellings {
        let mut bytes = spelling.bytes();
        assert!(
            bytes.next().is_some_and(token_start) && bytes.all(token_continuation),
            "invalid fast-path token {spelling:?}"
        );
    }
}

// A valid token can contain a known spelling without having its meaning.
fn check_near_misses<T: core::fmt::Debug + Eq + Copy>(
    token: &str,
    parse: fn(&[u8]) -> Result<T, ParseError>,
    unknown: T,
) {
    for other in [
        format!("x{token}"),
        format!("{token}X"),
        format!("{token}-other"),
        format!("{token}/x"),
        format!("{token}:x"),
    ] {
        assert_eq!(parse(other.as_bytes()), Ok(unknown), "{other}");
        let field = format!(" \t{other};v=1\t");
        assert_eq!(parse(field.as_bytes()), Ok(unknown), "{field:?}");
    }
    for (index, byte) in token.bytes().enumerate() {
        if byte.is_ascii_lowercase() {
            let mut mixed = token.as_bytes().to_vec();
            mixed[index] = byte.to_ascii_uppercase();
            assert_eq!(parse(&mixed), Ok(unknown), "{token} at byte {index}");
        }
    }
}

fn check_known_tokens<T: core::fmt::Debug + Eq + Copy>(
    table: &[(&str, T)],
    parse: fn(&[u8]) -> Result<T, ParseError>,
    unknown: T,
) {
    for &(token, expected) in table {
        assert_eq!(parse(token.as_bytes()), Ok(expected), "{token}");
        let field = format!(" \t{token};v=1\t ");
        assert_eq!(parse(field.as_bytes()), Ok(expected), "{field:?}");
        assert_eq!(
            parse(token.to_ascii_uppercase().as_bytes()),
            Ok(unknown),
            "{token}"
        );
        check_near_misses(token, parse, unknown);
    }
}

#[test]
fn known_site_tokens() {
    check_known_tokens(SITES, FetchSite::parse, FetchSite::Unknown);
}

#[test]
fn known_mode_tokens() {
    check_known_tokens(MODES, FetchMode::parse, FetchMode::Unknown);
}

#[test]
fn known_dest_tokens() {
    check_known_tokens(DESTS, FetchDest::parse, FetchDest::Unknown);
}

#[test]
fn activation() {
    const { assert!(FetchUser::True.is_activated()) };
    assert_eq!(FetchUser::parse(b"?1"), Ok(FetchUser::True));
    assert_eq!(
        FetchUser::parse(b"\t?1;v=1 ").map(FetchUser::is_activated),
        Ok(true)
    );
    assert_eq!(FetchUser::parse(b"?0;flag"), Ok(FetchUser::False));
    assert_eq!(
        FetchUser::parse(b"?0").map(FetchUser::is_activated),
        Ok(false)
    );
    assert_eq!(FetchUser::parse(b"true"), Err(Malformed));
}

#[test]
fn every_token_start_and_parameter_key_byte() {
    // The suffix can continue a token or key, but cannot start either
    // one or begin a value after a stray '='.
    for b in 0..=255u8 {
        let key_start = b.is_ascii_lowercase() || b == b'*';
        let key_rest = key_start || b.is_ascii_digit() || b"_-.".contains(&b);
        let unknown = Ok(FetchSite::Unknown);
        assert_eq!(
            FetchSite::parse(&[b, b'_']),
            if token_start(b) {
                unknown
            } else {
                Err(Malformed)
            },
            "token start {b:#04x}"
        );
        assert_eq!(
            FetchSite::parse(&[b'a', b';', b, b'_']),
            if key_start { unknown } else { Err(Malformed) },
            "key start {b:#04x}"
        );
        assert_eq!(
            FetchSite::parse(&[b'a', b';', b'x', b, b'_']),
            if key_rest {
                unknown
            } else if b == b',' {
                Err(MultipleValues)
            } else {
                Err(Malformed)
            },
            "key continuation {b:#04x}"
        );
    }
}

#[test]
fn every_token_continuation_byte() {
    for byte in 0..=255u8 {
        // A final digit keeps whitespace internal and prevents a semicolon
        // from introducing a valid parameter key.
        let value = [b'a', byte, b'0'];
        let expected = if token_continuation(byte) {
            Ok(FetchSite::Unknown)
        } else if byte == b',' {
            Err(MultipleValues)
        } else {
            Err(Malformed)
        };
        assert_eq!(FetchSite::parse(&value), expected, "byte {byte:#04x}");
    }
}

#[test]
fn future_tokens() {
    for input in [
        "future",
        "cross-site-other",
        "CROSS-SITE",
        "*",
        "*aB09!#$%&'*+-.^_`|~:/",
        "X;v=1",
    ] {
        let value = input.as_bytes();
        assert_eq!(FetchSite::parse(value), Ok(FetchSite::Unknown));
        assert_eq!(FetchMode::parse(value), Ok(FetchMode::Unknown));
        assert_eq!(FetchDest::parse(value), Ok(FetchDest::Unknown));
        assert_eq!(FetchUser::parse(value), Err(Malformed));
    }
}

fn fails_all(input: &[u8], expected: ParseError) {
    assert_eq!(FetchSite::parse(input), Err(expected), "{input:?}");
    assert_eq!(FetchMode::parse(input), Err(expected), "{input:?}");
    assert_eq!(FetchDest::parse(input), Err(expected), "{input:?}");
    assert_eq!(FetchUser::parse(input), Err(expected), "{input:?}");
}

#[test]
fn wrong_item_types() {
    for input in ["42", "-1.0", "\"cross-site\"", "::", "@0", "%\"abc\""] {
        fails_all(input.as_bytes(), Malformed);
    }
    assert_eq!(FetchSite::parse(b"?1"), Err(Malformed));
    assert_eq!(FetchMode::parse(b"?0"), Err(Malformed));
    assert_eq!(FetchDest::parse(b"?0"), Err(Malformed));
}

#[test]
fn separator_after_complete_item_precedes_type_check() {
    for input in [
        "same-origin, cross-site",
        "same-origin,",
        "none \t,?",
        "?0;flag ,",
        "?1,,",
        "\"a,b\",",
        "123,",
        "1.23,",
        "@-3,",
        "none;v=123456789012345,",
        "none;v=-123456789012.345,",
        "none;v=@-123456789012345,",
        ":YQ==:,",
        "%\"x,y\",",
        "same-site;note=\"a,b\"\t,more",
        "future;v;v=?0,",
    ] {
        fails_all(input.as_bytes(), MultipleValues);
    }
    fails_all(b"none,\xff\x00", MultipleValues);
    for input in [
        ",",
        " ,none",
        "none x,",
        "none ;x,",
        "none;note=\"a,b",
        "none;bad=,cross-site",
        "none;v=?2,",
        "?01,",
        "none;x=:a,:",
        "none;x=%\"%ff\",",
        "none;a=1.,",
        "none;v=1234567890123456,",
        "none;v=-1234567890123.4,",
        "none;v=@-1.2,",
    ] {
        fails_all(input.as_bytes(), Malformed);
    }
}

#[test]
fn separator_ends_validation_for_every_possible_next_byte() {
    for prefix in [
        "none,",
        "?1;v=1\t,",
        "42,",
        r#"none;x="a,b","#,
        r#"%"a,b","#,
    ] {
        let mut field = prefix.as_bytes().to_vec();
        for byte in 0..=255 {
            field.push(byte);
            fails_all(&field, MultipleValues);
            field.pop();
        }
    }
}

#[test]
fn joining_two_lines_can_hide_the_duplicate() {
    let first = br#"same-origin;note="a"#;
    let second = br#"b""#;
    assert_eq!(FetchSite::parse(first), Err(Malformed));
    assert_eq!(FetchSite::parse(second), Err(Malformed));
    let joined = [first.as_slice(), b", ", second.as_slice()].concat();
    assert_eq!(FetchSite::parse(&joined), Ok(FetchSite::SameOrigin));
}

#[test]
fn malformed_fields_and_whitespace() {
    for input in [
        "",
        " \t",
        "\rnone",
        "none\n",
        "none\r\n",
        "same site",
        "none\t;x",
        "same-origin ;v=1",
        "none=",
        "a(b)",
        "(cors)",
        "a@b",
        "?",
        "?2",
        "?10",
        "? 1",
        "#token",
        "0x",
        "a\u{a0}",
    ] {
        fails_all(input.as_bytes(), Malformed);
    }
    for byte in (0..=31).filter(|&b| b != b'\t').chain(127..=255) {
        fails_all(&[byte, b'a'], Malformed);
        fails_all(&[b'a', byte], Malformed);
        fails_all(&[b'a', b';', b'k', b'=', b'"', byte, b'"'], Malformed);
        fails_all(&[b'a', b';', b'k', b'=', b'%', b'"', byte, b'"'], Malformed);
    }
}

#[test]
fn parameter_keys_and_duplicates() {
    for input in [
        "same-origin; v=1;v=2",
        "same-origin;  *;a0._-*;z=ABC;z=*",
        "same-origin;flag;flag=?0;flag=?1",
        "same-origin;k\t ",
    ] {
        assert_eq!(
            FetchSite::parse(input.as_bytes()),
            Ok(FetchSite::SameOrigin)
        );
    }
    for input in [
        "none;",
        "none; ",
        "none;;a",
        "none;A",
        "none;aB",
        "none;0",
        "none;_",
        "none;-",
        "none;.",
        "none;a!",
        "none;\tk",
        "none; \tk",
        "none;k =",
        "none;k =1",
        "none;k= 1",
        "none;k=\t1",
        "none;k\t=1",
        "none;k ;z",
        "none;k=",
        "none;k==1",
        "none;k=1;k=?2",
        "none;k=?2;k=1",
        "none;k=();k",
        "none;k=1;K=2",
    ] {
        fails_all(input.as_bytes(), Malformed);
    }
}

fn parameters(valid: &[&str], invalid: &[&str]) {
    for value in valid {
        let input = format!("none;k={value};end");
        assert_eq!(
            FetchSite::parse(input.as_bytes()),
            Ok(FetchSite::None),
            "{input}"
        );
    }
    for value in invalid {
        fails_all(format!("none;k={value}").as_bytes(), Malformed);
    }
}

#[test]
fn numeric_limits() {
    parameters(
        &[
            "0",
            "-0",
            "000",
            "999999999999999",
            "-999999999999999",
            "0.0",
            "-0.01",
            "999999999999.999",
            "-999999999999.999",
            "@-0",
            "@123456789012345",
            "@-999999999999999",
        ],
        &[
            "-",
            "+1",
            "0000000000000000",
            "-1000000000000000",
            "1234567890123.0",
            "-.1",
            ".2",
            "-0.",
            "1.2345",
            "1.1.1",
            "1e2",
            "@",
            "@-",
            "@@1",
            "@1.1",
            "@+1",
            "@1000000000000000",
        ],
    );
}

#[test]
fn strings_and_escapes() {
    assert_eq!(
        FetchSite::parse(br#"same-origin;note="a,b""#),
        Ok(FetchSite::SameOrigin)
    );
    parameters(
        &[r#""""#, r#""a,;= ~%""#, r#""\"\\end""#],
        &[
            r#""\n""#,
            r#""\%""#,
            r#""\/""#,
            "\"a\tb\"",
            "\"é\"",
            "\"abc\"xyz",
        ],
    );
}

#[test]
fn every_string_escape_byte() {
    for byte in 0..=255u8 {
        let field = [b'a', b';', b'k', b'=', b'"', b'\\', byte, b'"'];
        let expected = match byte {
            b'"' | b'\\' => Ok(FetchSite::Unknown),
            _ => Err(Malformed),
        };
        assert_eq!(FetchSite::parse(&field), expected, "escape {byte:#04x}");
    }
}

#[test]
fn base64_lengths_padding_and_unused_bits() {
    parameters(
        &[
            "::",
            ":AA:",
            ":AA=:",
            ":AA==:",
            ":AAA:",
            ":AAA=:",
            ":aA0/:",
            ":++//Zh==:",
            ":Zh:",
            ":Zm9=:",
            ":Zm9:",
        ],
        &[
            ":a:", ":aaaaa:", ":a===:", ":=:", ":====:", ":a=b=:", ":aa==a:", ":aa===:", ":aaaa=:",
            ":aaa==:", ":a a:", ":aa\n:", ":_A:", ":A-:", ":AA= =:", ":AA==::",
        ],
    );
}

#[test]
fn every_display_string_hex_pair() {
    // With no continuation bytes, a single escape must encode ASCII.
    let mut field = *br#"none;x=%"%00""#;
    for hi in 0..=255u8 {
        for lo in 0..=255u8 {
            field[10..12].copy_from_slice(&[hi, lo]);
            let expected = if b"01234567".contains(&hi) && b"0123456789abcdef".contains(&lo) {
                Ok(FetchSite::None)
            } else {
                Err(Malformed)
            };
            assert_eq!(FetchSite::parse(&field), expected, "pair {hi:02x} {lo:02x}");
        }
    }
}

#[test]
fn display_string_utf8_boundaries() {
    parameters(
        &[
            r#"%"%7f""#,          // U+007F
            r#"%"%c2%80""#,       // U+0080
            r#"%"%df%bf""#,       // U+07FF
            r#"%"%e0%a0%80""#,    // U+0800
            r#"%"%ed%9f%bf""#,    // U+D7FF
            r#"%"%ee%80%80""#,    // U+E000
            r#"%"%ef%bf%bf""#,    // U+FFFF
            r#"%"%f0%90%80%80""#, // U+10000
            r#"%"%f4%8f%bf%bf""#, // U+10FFFF
        ],
        &[
            r#"%"%c1%bf""#,       // Overlong U+007F
            r#"%"%e0%9f%bf""#,    // Overlong U+07FF
            r#"%"%ed%a0%80""#,    // First surrogate
            r#"%"%ed%bf%bf""#,    // Last surrogate
            r#"%"%f0%8f%bf%bf""#, // Overlong U+FFFF
            r#"%"%f4%90%80%80""#, // Above U+10FFFF
        ],
    );
}

#[test]
fn display_string_unicode() {
    parameters(
        &[
            r#"%"""#,
            r#"%" ,;\~""#,
            r#"%"%00%22%25%7f""#,
            r#"%"%4a""#,
            r#"%"%c3%a9""#,
            r#"%"%c2%80%c3%a9%e2%82%ac%f0%9f%9a%80%f4%8f%bf%bf""#,
        ],
        &[
            "%x",
            "%\"a\tb\"",
            r#"%"é""#,
            r#"%"%4A""#,
            r#"%"%C3%A9""#,
            r#"%"%AA""#,
            r#"%"%aF""#,
            r#"%"%x0""#,
            r#"%"%0z""#,
            r#"%"%ff""#,
            r#"%"%80""#,
            r#"%"%c0%80""#,
            r#"%"%c2a""#,
            r#"%"%c2%20""#,
            r#"%"%e0%80%80""#,
            r#"%"%f5%80%80%80""#,
        ],
    );
}

#[test]
fn unfinished_parameters() {
    for value in [r#""a\"b\\c""#, r#"%"a%e2%82%ac%22""#, ":YQ==:", "?1", "@-1"] {
        for end in 0..value.len() {
            fails_all(format!("none;k={}", &value[..end]).as_bytes(), Malformed);
        }
    }
}

#[test]
fn oversized_runs_fail_before_a_following_separator() {
    let digits = "9".repeat(65_536);
    for prefix in ["none;k=", "none;k=@-", "none;k=1."] {
        fails_all(format!("{prefix}{digits},").as_bytes(), Malformed);
    }
    let padding = "=".repeat(65_536);
    for symbols in ["AA", "AAA", "AAAA"] {
        fails_all(
            format!("none;k=:{symbols}{padding}:,").as_bytes(),
            Malformed,
        );
    }
}

#[test]
fn long_inputs() {
    let mut input = String::from("cors");
    input.push_str(&";x=1".repeat(50_000));
    assert_eq!(FetchMode::parse(input.as_bytes()), Ok(FetchMode::Cors));
    input.push_str(";x=?");
    fails_all(input.as_bytes(), Malformed);
    assert_eq!(FetchSite::parse(&[b'x'; 65536]), Ok(FetchSite::Unknown));
}
