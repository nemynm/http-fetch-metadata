// SPDX-License-Identifier: MIT OR Apache-2.0

#[path = "../tests/known/mod.rs"]
mod known;

use std::fmt::Debug;
use std::hint::black_box;
use std::time::{Duration, Instant};

use http_fetch_metadata::{FetchDest, FetchMode, FetchSite, FetchUser, ParseError};
use known::{DESTS, MODES, SITES};

fn measure<T: Debug + Eq>(
    label: &str,
    parse: impl Fn(&[u8]) -> Result<T, ParseError>,
    cases: &[(&str, Result<T, ParseError>)],
) {
    assert!(!cases.is_empty());
    for (input, expected) in cases {
        assert_eq!(&parse(input.as_bytes()), expected, "{label}");
    }

    let run = |rounds: usize| {
        let start = Instant::now();
        for _ in 0..rounds {
            for (input, _) in cases {
                let _ = black_box(parse(black_box(input.as_bytes())));
            }
        }
        start.elapsed()
    };

    // Warm up and calibrate separately for short tokens and long fields.
    let mut rounds = 1;
    while run(rounds) < Duration::from_millis(5) {
        rounds *= 2;
    }
    let mut samples = [Duration::ZERO; 9];
    for sample in &mut samples {
        *sample = run(rounds);
    }
    samples.sort_unstable();
    let median = samples[samples.len() / 2];
    let nanos = median.as_secs_f64() * 1e9 / (rounds * cases.len()) as f64;
    println!("{label:<32} {nanos:>10.2} ns/parse");
}

fn known_tokens<T: Copy + Debug + Eq>(
    label: &str,
    parse: impl Fn(&[u8]) -> Result<T, ParseError>,
    tokens: &[(&str, T)],
) {
    let cases: Vec<_> = tokens.iter().map(|&(s, value)| (s, Ok(value))).collect();
    measure(label, parse, &cases);
}

fn main() {
    use FetchSite::{SameOrigin, Unknown};
    use ParseError::{Malformed, MultipleValues};

    println!("Median of 9 samples");
    measure("site", FetchSite::parse, &[("same-origin", Ok(SameOrigin))]);
    measure("mode", FetchMode::parse, &[("cors", Ok(FetchMode::Cors))]);
    measure(
        "destination",
        FetchDest::parse,
        &[("document", Ok(FetchDest::Document))],
    );
    measure(
        "activation",
        FetchUser::parse,
        &[("?1", Ok(FetchUser::True))],
    );

    known_tokens("all sites", FetchSite::parse, SITES);
    known_tokens("all modes", FetchMode::parse, MODES);
    known_tokens("all destinations", FetchDest::parse, DESTS);

    let fields = [
        ("unknown", "future", Ok(Unknown)),
        ("near miss", "same-origin-extra", Ok(Unknown)),
        ("whitespace", "\t same-origin \t", Ok(SameOrigin)),
        ("parameters", "same-origin;v=1;flag", Ok(SameOrigin)),
        (
            "complex parameters",
            r#"same-origin;a="a,b";b=:YQ==:;c=%"%e2%82%ac""#,
            Ok(SameOrigin),
        ),
        ("malformed parameter", "same-origin;v=?2", Err(Malformed)),
        (
            "multiple values",
            "same-origin, cross-site",
            Err(MultipleValues),
        ),
    ];
    for (label, input, expected) in fields {
        measure(label, FetchSite::parse, &[(input, expected)]);
    }
    let mut mixed: Vec<_> = SITES.iter().map(|&(s, site)| (s, Ok(site))).collect();
    mixed.extend(fields.map(|(_, input, expected)| (input, expected)));
    measure("mixed site fields", FetchSite::parse, &mixed);

    for size in [64, 1024, 65536] {
        let token = "x".repeat(size);
        let params = format!("none{}", ";x=1".repeat((size - 4) / 4));
        let digits = format!("none;x={}", "9".repeat(size - 7));
        for (name, input, expected) in [
            ("token", token, Ok(Unknown)),
            ("repeated parameters", params, Ok(FetchSite::None)),
            ("oversized integer", digits, Err(Malformed)),
        ] {
            assert_eq!(input.len(), size);
            measure(
                &format!("{name} ({size} B)"),
                FetchSite::parse,
                &[(&input, expected)],
            );
        }
    }
}
