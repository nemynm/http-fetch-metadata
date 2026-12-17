# Fuzzing http-fetch-metadata

The unpublished workspace keeps [sfv](https://docs.rs/sfv/0.17/sfv/)
and libFuzzer out of the library build and integration tests.

## Differential checks

The `metadata` target compares each input against the independent RFC 9651
Item parser in `sfv`. It strips only outer spaces and horizontal tabs for
the reference parser, then expects tokens for site, mode and destination
and a Boolean for user. The library always receives the original bytes.
The [expected mappings](../tests/known/mod.rs) are shared with the
[integration tests](../tests/parse.rs) and independent of the library's
classifiers. When adding a known token, append its spelling and variant to
the appropriate table. Keep the original selector widths (4 sites, 6 modes,
24 destinations) fixed. For example, after appending a seventh mode, each
input that selected the first mode exercises both the first and seventh
modes with the same parameters. Saved inputs still generate their original
fields.

The target compares the full result, including the error variant. If `sfv`
reports trailing data, the target checks for a comma at the error position
after skipping spaces and tabs. It requires `sfv` to accept the preceding
bytes as a complete Item before expecting `MultipleValues`, regardless of
the Item type. This distinguishes `none;x=,` from `none;x=1,` without
trying every comma inside a quoted string.

Each input also drives the `sfv` serializer to generate one or more valid
token or Boolean Items. The generator draws from every known token, an
unknown token and both Booleans. Parameters exercise all eight bare item types and
repeated keys. Each parameter uses a separate type byte. Numeric parameters
use up to eight little-endian bytes, zero-padded to an `i64`. Taking the
signed remainder modulo 10¹⁵ preserves every valid integer. The generator
also selects both limits explicitly. Dates use seconds and decimals use
thousandths. The reference parser must accept every generated Item.

The two parsers agree on [Base64](https://www.rfc-editor.org/rfc/rfc9651.html#section-4.2.7).
A final group may omit some or all padding, so `:Zg==:`, `:Zg=:` and `:Zg:`
are accepted. Nonzero unused bits such as those in `:Zh==:` are accepted
too. A lone final symbol, excess or misplaced padding, whitespace and
non-alphabet bytes fail. The target makes no exceptions for Base64.

## Systematic seed edits

The following command checks both signs at every numeric width from 1 to
15 digits, including scaled decimals. It also runs the differential checks
on each seed, trying every single-byte insertion, deletion and substitution
and repeating each byte 2 through 16 times. Cases can overlap. Long seeds
cost more because each edit rechecks the whole input.

```sh
cargo test --release --locked --manifest-path fuzz/Cargo.toml --bin metadata
```

## Replay and fuzz

Run from the repository root with nightly Rust and cargo-fuzz installed.

```sh
cargo +nightly fuzz run metadata fuzz/seeds/*
mkdir -p fuzz/corpus/metadata
cargo +nightly fuzz run metadata fuzz/corpus/metadata fuzz/seeds -- \
  -max_total_time=60 -max_len=4096 -print_final_stats=1
```

The first directory collects new inputs. The second holds regression seeds.
The [fuzz workflow](../.github/workflows/fuzz.yml) runs the systematic
checks and replays the seeds before fuzzing. Pull requests and pushes to
main get 60 seconds of fuzzing. Daily and manual runs get 1,800 seconds,
cache the corpus and report seed coverage separately from the integration
suite's 100% measured line and branch coverage gate.

## Investigate a failure

For a systematic comparison failure, replay the original input even when
the assertion failed on a generated field. Replace the example below with
the bracketed list after `raw bytes` in the assertion message.

```sh
artifact="$(mktemp)"
printf '%s' '[6e, 6f, 6e, 65]' | xxd -r -p > "$artifact"
```

For a libFuzzer failure, set `artifact` to the path it reports. Replay the
input before minimizing it.

```sh
cargo +nightly fuzz run metadata "$artifact"
cargo +nightly fuzz tmin metadata "$artifact"
```

Check the reduced case against the parsing contract. For a confirmed bug,
add the minimized bytes to `fuzz/seeds/` and an assertion to `tests/parse.rs`.
