# CLI benchmarks

Run from the repository root on Linux with stable Rust and Cargo's default
target directory. Check the fixed token IDs, counts and decoded bytes before
benchmarking. Both tools launch a fresh process for each operation, including
tokenizer construction, file I/O and teardown.

```sh
cargo test --features cli --test cli mixed_text_matches_fixed_token_ids
cargo build --release --features cli
```

## Instructions

Install Valgrind and the matching [Gungraun](https://gungraun.github.io/gungraun/)
runner. The benchmark has its own Cargo workspace so the library and its
MSRV tests do not depend on Gungraun.

```sh
cargo install --locked gungraun-runner --version 0.20.2
cargo bench --locked --manifest-path perf/cli/Cargo.toml
```

Callgrind reports executed instructions and compares against the previous
run. Append `-- --output-format=json` for machine-readable results.
In containers that block setarch, also pass `--allow-aslr=yes` after `--`.

## Wall time and peak resident memory

Use Hyperfine 2 from mise. Its parameter list runs each command with both
encodings. Add `--export-json results.json` to save the samples.

```sh
hyperfine --shell=none --runs 5 --metrics time_wall_clock,memory_peak_resident \
  -L enc cl100k_base,o200k_base \
  'target/release/tiktoken count -e {enc} perf/fixtures/mixed.txt' \
  'target/release/tiktoken encode -e {enc} -o json perf/fixtures/mixed.txt' \
  'target/release/tiktoken decode -e {enc} perf/fixtures/{enc}.json'
```
