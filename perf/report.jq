def expected:
  ["chat/gpt4o",
   (("cl100k", "o200k") as $enc |
    ("init", "special") + "/" + $enc,
    ("count", "encode", "decode") + "/" + $enc + ("", "_256", "_coding", "_i18n", "_office"),
    "bounded/" + $enc + "_" + ("1", "32", "256", "2048"),
    "merge/" + $enc + "_" + ("99", "100", "101", "1024", "2048", "4096"))] | sort;

map({case: (.function_name + "/" + .id), ir: .profiles[0].data.total.metrics.Ir.values}) |
if (map(.case) | sort) != expected
   or any(.[] | .ir.old, .ir.new; type != "number" or . <= 0)
then error("expected base and candidate instructions for every library case") end |
"### Library instructions (advisory)",
"",
"Case | Base | Candidate | Change",
"--- | ---: | ---: | ---:",
(.[] | .ir as $ir |
  "\(.case) | \($ir.old) | \($ir.new) | \((($ir.new - $ir.old) * 10000 / $ir.old | round) / 100)%")
