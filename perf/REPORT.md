# Compare two runs

Use jq from mise. Save JSON keyed by case name and then metric
for both revisions and run the following with the baseline first.

```sh
jq -sr -f perf/compare.jq base.json candidate.json
```

Positive changes indicate more work, time or memory. Percentages are
advisory. A zero baseline has no percentage increase. Compare identical
workloads on the same machine and compiler, including after tool upgrades.
