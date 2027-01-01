#!/usr/bin/env bash
# Map the numbered client-request dumps back to their benchmark names.
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
valgrind --quiet --tool=callgrind --instr-atstart=no \
    --callgrind-out-file="$tmp/profile" "${1:?supply the library probe}" > "$tmp/parts"

awk '/^summary:/ {print FILENAME, $2}' "$tmp"/profile.* |
    jq -R -s -e --slurpfile parts "$tmp/parts" '
        split("\n") | map(select(length > 0) | split(" ") |
            {key: (.[0] | split(".") | last), value: (.[1] | tonumber)}) |
        from_entries as $counts |
        $parts[0] | map_values({instructions: $counts[.part | tostring]}) |
        select(length > 0 and all(.[]; .instructions > 0))'
