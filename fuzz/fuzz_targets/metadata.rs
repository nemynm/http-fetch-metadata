// SPDX-License-Identifier: MIT OR Apache-2.0

#![cfg_attr(not(test), no_main)]

#[path = "../../tests/known/mod.rs"]
mod known;

use http_fetch_metadata::{
    FetchDest, FetchMode, FetchSite, FetchUser,
    ParseError::{self, Malformed, MultipleValues},
};
use known::{DESTS, MODES, SITES};
use sfv::{
    BareItem, Date, Decimal, Integer, Item, ItemSerializer, Parser, RefBareItem, key_ref,
    string_ref, token_ref,
};

fn reference(input: &[u8]) -> Result<BareItem, ParseError> {
    let ows = |b: &u8| matches!(b, b' ' | b'\t');
    let start = input.iter().position(|b| !ows(b)).ok_or(Malformed)?;
    let end = input.iter().rposition(|b| !ows(b)).ok_or(Malformed)?;
    let field = &input[start..=end];
    match Parser::new(field).parse::<Item>() {
        Ok(item) => Ok(item.bare_item),
        Err(error) => {
            // sfv stops at trailing data (possibly a tab before the comma).
            // An error at a comma can also mean a missing parameter value.
            // Verify the prefix as a complete Item before assigning precedence.
            let index = error.index().ok_or(Malformed)?;
            if field[index..].iter().find(|b| !ows(b)) == Some(&b',')
                && Parser::new(&field[..index]).parse::<Item>().is_ok()
            {
                Err(MultipleValues)
            } else {
                Err(Malformed)
            }
        }
    }
}

fn lookup<T: Copy>(table: &[(&str, T)], token: &str, unknown: T) -> T {
    table
        .iter()
        .find(|(name, _)| *name == token)
        .map_or(unknown, |&(_, value)| value)
}

fn compare(input: &[u8], expected: Result<BareItem, ParseError>, raw: &[u8]) {
    let (token, user) = match &expected {
        Ok(BareItem::Token(t)) => (Ok(t.as_str()), Err(Malformed)),
        Ok(BareItem::Boolean(true)) => (Err(Malformed), Ok(FetchUser::True)),
        Ok(BareItem::Boolean(false)) => (Err(Malformed), Ok(FetchUser::False)),
        Ok(_) => (Err(Malformed), Err(Malformed)),
        Err(error) => (Err(*error), Err(*error)),
    };
    let site = token.map(|t| lookup(SITES, t, FetchSite::Unknown));
    let mode = token.map(|t| lookup(MODES, t, FetchMode::Unknown));
    let dest = token.map(|t| lookup(DESTS, t, FetchDest::Unknown));
    // A generated field alone cannot reproduce the original fuzzer input.
    let context = || format!("field `{}`, raw bytes {raw:02x?}", input.escape_ascii());
    assert_eq!(FetchSite::parse(input), site, "{}", context());
    assert_eq!(FetchMode::parse(input), mode, "{}", context());
    assert_eq!(FetchDest::parse(input), dest, "{}", context());
    assert_eq!(FetchUser::parse(input), user, "{}", context());

    if let Ok(t) = token {
        assert_eq!(FetchSite::parse(t.as_bytes()), site, "{}", context());
        assert_eq!(FetchMode::parse(t.as_bytes()), mode, "{}", context());
        assert_eq!(FetchDest::parse(t.as_bytes()), dest, "{}", context());
    }
}

// Freeze the original table widths so adding a token never changes an
// existing selection. Each new row shares a selector with an earlier row.
fn token_heads<T>(
    table: &[(&'static str, T)],
    width: usize,
    index: usize,
) -> impl Iterator<Item = RefBareItem<'static>> {
    table
        .iter()
        .skip(index % width)
        .step_by(width)
        .map(|(name, _)| RefBareItem::Token(token_ref(name)))
}

fn generated(head: RefBareItem<'_>, payload: &[u8]) -> String {
    let mut output = String::from(" \t");
    let mut params = ItemSerializer::with_buffer(&mut output, head);
    // Bound the expansion of long inputs. Reuse keys to exercise every occurrence.
    for chunk in payload.chunks(16).take(16) {
        let key = key_ref("x");
        let (&kind, value) = chunk.split_first().unwrap();
        // Reserve the low three bits for the type. Sample both numeric limits
        // for integers, dates and the scaled integer underlying decimals.
        let number = match (kind >> 3) % 8 {
            6 => Integer::MIN,
            7 => Integer::MAX,
            _ => {
                let mut bytes = [0; 8];
                let n = value.len().min(bytes.len());
                bytes[..n].copy_from_slice(&value[..n]);
                // Signed remainder preserves every in-range value, including
                // negatives, and safely folds even i64::MIN into the RFC range.
                let modulus = i64::from(Integer::MAX) + 1;
                Integer::try_from(i64::from_le_bytes(bytes) % modulus).unwrap()
            }
        };
        match kind % 8 {
            0 => params.parameter(key, number),
            1 => params.parameter(key, Decimal::from_integer_scaled_1000(number)),
            2 => params.parameter(key, Date::from_unix_seconds(number)),
            3 => params.parameter(key, RefBareItem::ByteSequence(value)),
            4 => params.parameter(
                key,
                RefBareItem::DisplayString(&String::from_utf8_lossy(value)),
            ),
            5 => params.parameter(key, string_ref("quote \", slash \\")),
            6 => params.parameter(key, token_ref("a:b/c")),
            _ => params.parameter(key, kind & 8 != 0),
        };
    }
    params.finish().push_str("\t ");
    output
}

fn check(data: &[u8]) {
    compare(data, reference(data), data);

    let (&selector, payload) = data.split_first().unwrap_or((&0, &[]));
    let check_head = |head| {
        let field = generated(head, payload);
        let item = reference(field.as_bytes()).unwrap_or_else(|error| {
            panic!("serializer produced {field:?} ({error}), raw bytes {data:02x?}")
        });
        compare(field.as_bytes(), Ok(item), data);
    };
    let index = usize::from(selector / 6);
    match selector % 6 {
        0 => token_heads(SITES, 4, index).for_each(check_head),
        1 => token_heads(MODES, 6, index).for_each(check_head),
        2 => token_heads(DESTS, 24, index).for_each(check_head),
        3 => check_head(RefBareItem::Token(token_ref("*future"))),
        4 => check_head(RefBareItem::Boolean(true)),
        _ => check_head(RefBareItem::Boolean(false)),
    }
}

#[cfg(not(test))]
libfuzzer_sys::fuzz_target!(|data: &[u8]| check(data));

#[test]
fn appending_tokens_preserves_replay() {
    let mut modes = MODES.to_vec();
    modes.push(("new-mode", FetchMode::Unknown));
    let mut saw_new = false;
    for index in 0..=usize::from(u8::MAX) / 6 {
        let mut heads = token_heads(&modes, 6, index);
        assert_eq!(
            heads.next(),
            Some(RefBareItem::Token(token_ref(MODES[index % 6].0)))
        );
        saw_new |= heads.any(|head| head == RefBareItem::Token(token_ref("new-mode")));
    }
    assert!(saw_new);
}

#[test]
fn generated_numbers_preserve_every_digit_width() {
    for digits in 1..=15 {
        let magnitude = 10_i64.pow(digits) - 1;
        for value in [-magnitude, magnitude] {
            let number = Integer::try_from(value).unwrap();
            for (kind, expected) in [
                (0, BareItem::Integer(number)),
                (
                    1,
                    BareItem::Decimal(Decimal::from_integer_scaled_1000(number)),
                ),
                (2, BareItem::Date(Date::from_unix_seconds(number))),
            ] {
                let data = [&[0, kind][..], &value.to_le_bytes()].concat();
                let field = generated(RefBareItem::Token(token_ref(SITES[0].0)), &data[1..]);
                let item = Parser::new(field.trim().as_bytes())
                    .parse::<Item>()
                    .unwrap();
                assert_eq!(item.params.get(key_ref("x")), Some(&expected), "{field:?}");
                compare(field.as_bytes(), Ok(item.bare_item), &data);
            }
        }
    }
}

#[test]
fn systematic_seed_edits() {
    let mut seeds: Vec<_> = std::fs::read_dir("seeds")
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    seeds.sort();
    assert!(!seeds.is_empty());

    for path in seeds {
        let seed = std::fs::read(path).unwrap();
        check(&seed);
        for i in 0..=seed.len() {
            let (left, right) = seed.split_at(i);
            for byte in 0..=255 {
                check(&[left, &[byte], right].concat());
            }
            if let Some((&original, tail)) = right.split_first() {
                check(&[left, tail].concat());
                for byte in 0..=255 {
                    if byte != original {
                        check(&[left, &[byte], tail].concat());
                    }
                }
                // Cross the longest numeric limit (15 digits) in a single edit.
                for copies in 2..=16 {
                    check(&[left, &[original; 16][..copies], tail].concat());
                }
            }
        }
    }
}
