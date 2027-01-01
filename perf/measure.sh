#!/usr/bin/env bash
# One release build per instrumentation mode. Keep DHAT out of native timings.
set -euo pipefail

out=${1:?supply an output directory}
mkdir -p "$out"
cargo build --release --features cli
probe=(--release --manifest-path perf/Cargo.toml --locked)

cargo run "${probe[@]}" --features dhat > "$out/heap.json"
cargo build "${probe[@]}" --features valgrind-requests
perf/instructions.sh perf/target/release/tokenizer-perf > "$out/library-ir.json"
perf/cli.sh target/release/tiktoken --instructions > "$out/cli-ir.json"

if [[ ${2:-} == --timings ]]; then
    cargo run "${probe[@]}" > "$out/library-time.json"
    perf/cli.sh target/release/tiktoken > "$out/cli-time.json"
fi
