# Tokenizer library benchmarks

Run from the repository root with stable Rust. This standalone benchmark
workspace depends on the local library with the CLI feature disabled.

```sh
cargo bench --locked --manifest-path perf/library/Cargo.toml --bench native
```

Divan reports time and allocation statistics per call. Its allocation
profiler is active during timing, so compare runs with the same settings.
The peak allocation figures describe memory allocated during the operation.
They exclude the loaded vocabulary and other pre-existing allocations.

On Linux, install Valgrind and use mise for the matching Gungraun runner.

```sh
mise install github:gungraun/gungraun
cargo bench --locked --manifest-path perf/library/Cargo.toml --bench instructions
```

Gungraun counts instructions with Callgrind. Both suites exercise
`count_ordinary`, `encode_ordinary` and `decode` for cl100k_base and o200k_base.
Setup loads the singleton, checks the fixed token IDs and decoded text,
and warms each operation. Each measurement covers one library call.
Decode uses the fixture IDs directly. No CLI process is launched.

## CI

The Library benchmarks job uses the same workload on both revisions.
The base is the first parent of the checked-out commit, which is the PR
target for GitHub's pull request merge commits. The Actions summary shows
instruction changes and both Divan reports. Performance changes are advisory.
Incorrect results, failed tools and missing instruction comparisons fail CI.
The separate CLI checks job tests command behavior only.

```sh
gh pr checks --watch
gh workflow run ci.yml --ref main
```
