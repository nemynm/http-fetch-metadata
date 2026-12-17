# Parser benchmarks

Run from the repository root with stable Rust. The unpublished benchmark
package depends only on the local library.

```sh
cargo bench --locked --manifest-path bench/Cargo.toml
```

Each workload checks its expected results before timing. The harness doubles
the number of rounds until a warm-up batch takes at least 5 ms, then reports
the median of nine batches in nanoseconds per parse. Input construction and
validation of the results happen outside the timed loop.

The token tables and mixed fields run in a fixed order with equal weight per
input. Compare revisions on the same machine with the same Rust toolchain.
For the fastest cases, loop and timing harness overhead can be significant.

The size sweep uses total field lengths of 64 B, 1 KiB and 64 KiB. Tokens and
repeated parameters require a full scan. Oversized integers should take
roughly the same time at each size because the parser stops at the 16th digit.
