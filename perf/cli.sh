#!/usr/bin/env bash
# Run from the repository root with the release binary as the first argument.
set -euo pipefail

binary=${1:?supply the path to tiktoken}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

for encoding in cl100k_base o200k_base; do
    text=perf/fixtures/mixed.txt
    ids=perf/fixtures/$encoding.json
    jq length "$ids" > "$tmp/count"
    for verb in count encode decode; do
        args=("$verb" -e "$encoding")
        input=$text
        case $verb in
            count) expected=$tmp/count ;;
            encode) expected=$ids; args+=(-o json) ;;
            decode) input=$ids; expected=$text ;;
        esac
        if [[ ${2:-} == --instructions ]]; then
            valgrind --quiet --tool=callgrind --callgrind-out-file="$tmp/profile" \
                "$binary" "${args[@]}" < "$input" > "$tmp/output"
            cmp "$expected" "$tmp/output"
            awk '/^summary:/ {print $2}' "$tmp/profile" |
                jq -es --arg name "cli/$encoding/$verb" '
                    select(length == 1 and .[0] > 0) | {($name): {instructions: .[0]}}'
            continue
        fi
        "$binary" "${args[@]}" < "$input" > "$tmp/output"
        cmp "$expected" "$tmp/output"
        hyperfine --shell=none --runs "${SAMPLES:-5}" --input "$input" \
            --export-json "$tmp/timing" "\"$binary\" ${args[*]}" >&2
        jq --arg name "cli/$encoding/$verb" '
            .results[0].summary | {($name): {
                ns: (.time_wall_clock.median * 1e9 | round),
                peak_rss_kib: (.memory_peak_resident.median / 1024)
            }}' "$tmp/timing"
    done
done | jq -s add
