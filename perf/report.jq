# Feed two result objects, each indexed by case name and then metric.
def delta($before; $after):
  if $before == $after then "0%"
  elif $before == 0 then "from zero"
  else "\((($after - $before) * 10000 / $before | round) / 100)%"
  end;

def validate:
  if type != "object" or length == 0 or
     any(.[]; type != "object" or length == 0 or
         any(.[]; type != "number" or . < 0))
  then error("expected nonempty cases with numeric measurements") end;

map(validate) |
if length != 2 or (.[0] | map_values(keys)) != (.[1] | map_values(keys))
then error("base and candidate must have identical cases and metrics") end |
. as [$base, $head] |
"Case | Metric | Base | Candidate | Change",
"--- | --- | ---: | ---: | ---:",
($base | keys[] as $name | .[$name] | keys[] as $key |
  .[$key] as $before | $head[$name][$key] as $after |
  "\($name) | \($key) | \($before) | \($after) | \(delta($before; $after))")
