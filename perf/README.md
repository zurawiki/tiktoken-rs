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

## Heap

```sh
cargo run --release --locked --manifest-path perf/Cargo.toml --features dhat
```

Each operation opens its own DHAT profile on the single benchmark thread.
Allocated bytes include temporary storage. Live bytes include the returned
tokenizer, string or token vector before it is dropped. Peak heap excludes
pre-existing inputs and warmed tokenizer storage. These figures measure
Rust allocator requests, independently of CLI process RSS.

## Executed instructions

Install jq, Valgrind, Clang and libclang on Linux. Use a separate build from DHAT.

```sh
cargo build --release --locked --manifest-path perf/Cargo.toml --features valgrind-requests
perf/instructions.sh perf/target/release/tokenizer-perf
```

The Gungraun project's Valgrind client requests enable Callgrind only around
each library operation. Every sample dumps a numbered profile.
The Ir event counts executed instructions, which
can change independently of elapsed time.
