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

Install Valgrind. On Linux, mise installs the matching prebuilt
[Gungraun](https://gungraun.github.io/gungraun/)
runner. The benchmark has its own Cargo workspace so the library and its
MSRV tests do not depend on Gungraun.

```sh
mise install github:gungraun/gungraun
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

## GitHub Actions

The `CLI checks` job runs on pull requests, pushes to main, scheduled CI
and manual CI runs. It tests the release CLI and measures all six cases on
the same runner with the same fixtures and benchmark code. The base is the
target of the PR merge, or the first parent of the selected commit for
other runs.

Gungraun saves a named baseline using the base binary selected by
`TIKTOKEN_BIN`. Hyperfine runs both revisions with its parameter lists.
The Actions job summary shows instruction counts, median wall time and
median peak RSS for both revisions. Performance changes are advisory.
Test failures, failed commands and missing or invalid measurements fail
the check and block publication.

Check the current PR or start a manual run after the workflow lands on main.

```sh
gh pr checks --watch
gh workflow run ci.yml --ref main
gh run list --workflow ci.yml --event workflow_dispatch
```
