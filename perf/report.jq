map({case: (.function_name + "/" + .id), ir: .profiles[0].data.total.metrics.Ir.values}) |
if (map(.case) | sort) != ["count/cl100k", "count/o200k", "decode/cl100k",
                           "decode/o200k", "encode/cl100k", "encode/o200k"]
   or any(.[] | .ir.old, .ir.new; type != "number" or . <= 0)
then error("expected base and candidate instructions for all six library cases") end |
"### Library instructions (advisory)",
"",
"Case | Base | Candidate | Change",
"--- | ---: | ---: | ---:",
(.[] | .ir as $ir |
  "\(.case) | \($ir.old) | \($ir.new) | \((($ir.new - $ir.old) * 10000 / $ir.old | round) / 100)%")
