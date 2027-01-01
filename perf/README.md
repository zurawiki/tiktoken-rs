# Tokenizer performance

## Library timings

```sh
cargo run --release --locked --manifest-path perf/Cargo.toml
```

The unpublished workspace pins its own dependencies. Rows show the median
of nine calls in nanoseconds, excluding output destruction. Init constructs
a new tokenizer per call. Other rows reuse one after a warm-up. The mixed
document repeats the fixture 256 times. Bounded counts vary the tail length
while the first 300 tokens stay fixed. Merge inputs straddle the 100-byte
switch and double from 1 to 4 KiB. Treat short timings as advisory.
