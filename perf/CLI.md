# Tokenizer performance

On Linux with Hyperfine 2 from mise and jq, run from the repository root.

```sh
cargo build --release --features cli
perf/cli.sh target/release/tiktoken
```

Each row reports the median elapsed nanoseconds and median peak resident KiB
of five new processes. This includes startup, vocabulary construction, file
I/O and teardown. OS caches may be warm. Validate stdout before each Hyperfine series.
The fixed UTF-8 input includes code, multilingual text and a special-token
spelling treated as ordinary text. The token IDs were captured from the
existing CLI. Run the matching contract with
`cargo test --features cli --test cli mixed_text_matches_fixed_token_ids`.

With Valgrind installed, run `perf/cli.sh target/release/tiktoken --instructions`
to include startup and teardown in whole-process Callgrind instruction counts.
