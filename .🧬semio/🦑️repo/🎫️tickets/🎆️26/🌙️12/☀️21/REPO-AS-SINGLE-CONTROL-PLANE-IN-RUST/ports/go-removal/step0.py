"""🧹️ Step 0: dead references and the `repo benchmark` verb with its metrics module. Deletes nothing; `step0-delete.txt` lists what goes by hand after the list was checked.

Usage / Aufruf: python3 -B step0.py [--check | --apply | --overlay DIR]"""
from patch import MODULES, Patch

patch = Patch()
CLI = MODULES + "⌨️cli/"
METRICS = MODULES + "📊️metrics/"

patch.edit(".github/dependabot.yml", '      - "/' + MODULES + '💻️client/🔌️mcp"\n', "")
for suffix in ("server", "server.exe"):
    patch.cut(".gitignore", "^" + MODULES + "🖥️server/🎛️coordinator/⚡️implementations/🐹️go/" + suffix.replace(".", r"\.") + "\n")
    patch.edit("🧪️tests/🧱️checked-in-asset-contracts/🟦️.ts", "    `${modules}/🖥️server/🎛️coordinator/⚡️implementations/🐹️go/" + suffix + "`,\n", "")
patch.cut(".github/actions/repo-launcher/action.yml", r"then the launcher built from the checkout with the pinned Go.*?so the runner needs no Go of its own\)\.", "then the launcher built from the checkout.")

patch.edit(CLI + "🧭️repo-cli/🚦️verbs/📊️code-metric-verbs/🦀️.rs", "technologies, bundles and `benchmark`.", "technologies and bundles.")
patch.cut(CLI + "🧭️repo-cli/🚦️verbs/📊️code-metric-verbs/🦀️.rs", r"\n(?:///[^\n]*\n)?pub fn benchmark\(invocation.*?\n}\n")
patch.edit(CLI + "🧭️repo-cli/🚦️verbs/🦀️.rs", "code_metric_verbs::{benchmark, ", "code_metric_verbs::{")
patch.cut(CLI + "🧭️repo-cli/🌳️command-tree/🦀️.rs", r'^ +root_command\("benchmark"\)[^\n]*\n', gone='root_command("benchmark")')
patch.cut(CLI + "🧭️repo-cli/🌳️command-tree/root.json", r'^  \{"usage": "benchmark",[^\n]*\n', gone='"usage": "benchmark"')
patch.edit(CLI + "🧪️tests/🧫️fixtures/📖️usage-text/📖️usage-goldens.json", '    "benchmark",\n', "")
patch.edit(CLI + "🧪️tests/🧫️fixtures/🚪️entrypoint/language-flag.json", '  "benchmark",\n', "")

patch.edit(METRICS + "🦀️.rs", "UTC time bucketing and the benchmark timing model.", "and UTC time bucketing.")
patch.cut(METRICS + "🦀️.rs", r'^#\[path = "⏱️benchmark/🦀️\.rs"\]\nmod benchmark;\npub use benchmark::\{[^}]*\};\n\n?')
unit = METRICS + "🧪️tests/🔬️unit/🦀️.rs"
patch.edit(unit, "the LOC table, the benchmark table) are replayed", "the LOC table) are replayed")
patch.cut(unit, r"^#\[test\]\nfn the_recorded_benchmark_stdout.*?(?=^#\[test\]\nfn percentages_round)")
schema = METRICS + "🧬️schema/🔣️.json"
patch.cut(schema, r',\n    "BenchmarkResult": \{.*?(?=\n  \},\n  "properties")')
patch.cut(schema, r',\n    "benchmark": \{ "\$ref": "#/\$defs/BenchmarkSummary" \}')
patch.cut(METRICS + "🔮️oracles/🔣️.json", r',\n    \{\n      "id": "repo-metrics-benchmark",.*?\n    \}(?=\n  \])')
readme = METRICS + "README.md"
patch.edit(readme, "the\ntime bucketing that folds those deltas into a series, and the benchmark summary every ecosystem\nreports into.", "and the\ntime bucketing that folds those deltas into a series.")
patch.edit(readme, "the aggregation, bucketing and benchmark shapes rest", "the aggregation and bucketing shapes rest")
patch.edit(readme, "`⏳️time-bucketing`, `📈️benchmark-summary`.", "`⏳️time-bucketing`.")
patch.finish()
