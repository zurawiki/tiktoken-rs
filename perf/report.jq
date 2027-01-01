# Gungraun compares the two binaries by case ID. Match Hyperfine's command
# and encoding to the same ID, e.g. count_cl100k.
def measurements($rev; $side):
  (map({(.id): .profiles[0].data.total.metrics.Ir.values[$side]}) | add) as $ir |
  $timings[0].results | map(select(.parameters.rev.value == $rev) |
    ((.command | split(" ")[1]) + "_" + (.parameters.enc.value | rtrimstr("_base"))) as $id |
    {($id): {
      instructions: $ir[$id],
      ns: (.summary.time_wall_clock.median * 1e9 | round),
      peak_rss_kib: (.summary.memory_peak_resident.median / 1024)
    }}) | add |
  if length != 6 or keys != ($ir | keys) or any(.[][]; type != "number" or . <= 0)
  then error("expected six CLI cases with positive measurements") end;

def delta($before; $after):
  "\((($after - $before) * 10000 / $before | round) / 100)%";

measurements("target/base"; "old") as $base |
measurements("."; "new") as $head |
"### CLI performance (advisory)",
"",
"Case | Metric | Base | Candidate | Change",
"--- | --- | ---: | ---: | ---:",
($base | keys[] as $name | .[$name] | keys[] as $key |
  .[$key] as $before | $head[$name][$key] as $after |
  "\($name) | \($key) | \($before) | \($after) | \(delta($before; $after))")
