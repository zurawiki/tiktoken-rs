# Tokenizer library benchmarks

Run from the repository root with stable Rust. This standalone benchmark
workspace depends on the local library with the CLI feature disabled.

```sh
cargo bench --locked --manifest-path perf/library/Cargo.toml --bench native
```

Divan reports time and allocation statistics per call. Its allocation
profiler is active during timing, so compare runs with the same settings.
The peak allocation figures describe memory allocated during the operation.
They exclude pre-existing allocations such as a warmed vocabulary.

On Linux, install Valgrind and use mise for the matching Gungraun runner.

```sh
mise install github:gungraun/gungraun
cargo bench --locked --manifest-path perf/library/Cargo.toml --bench instructions
```

Gungraun counts instructions with Callgrind. The two suites cover 55
library cases. Each encoding (cl100k_base and o200k_base) has 27 cases.

| Operation | Inputs |
| --- | --- |
| Construct a fresh tokenizer | One vocabulary per call |
| Count, encode and decode | Short fixture, 256 copies of it and three long agent contexts |
| Encode with special tokens | The fixture including the end-of-text marker |
| Count up to 300 tokens | 1 copy fits. 32, 256 and 2048 copies exceed the limit. |
| Encode a single repeated piece | 99, 100 and 101 bytes around the BPE cutoff, then 1, 2 and 4 KiB |

The final case counts a GPT-4o chat message. Except for construction,
setup warms the tokenizer and validates results outside the measured call.
Each decode receives precomputed token IDs. Divan limits construction to
five samples of one tokenizer each.

## Long agent contexts

Each synthetic context is generated deterministically before measurement.
Both revisions process the same bytes. The token counts below are reference
values for sizing the workloads.

| Context | Contents | Bytes | cl100k tokens | o200k tokens |
| --- | --- | ---: | ---: | ---: |
| Coding | Debugging transcript, SQL patch and 512 log entries | 57,023 | 19,681 | 19,682 |
| I18n | Translation review with 384 JSON records in eight languages | 71,988 | 24,424 | 16,648 |
| Office | Budget email, meeting notes and 1,024 CSV invoices | 61,812 | 29,809 | 29,209 |

Count and encode consume the entire text. Decode uses the corresponding
token IDs prepared during setup.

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
