"""🧭️ Names the EN 1990 checks without a specification row (check B of waiting-tasks-2026-12-22.md) and corrects the citation of EN 1991-2 Table 4.4a."""
import importlib.util, json, os
from pathlib import Path
A = Path(os.environ["A"]); I = A / "🧬️schema/💡️inferences"
spec = importlib.util.spec_from_file_location("trace", Path(os.environ["P"]) / "⚖️compliance/🧭️spec-trace/🧰️codegen/🐍️.py")
trace = importlib.util.module_from_spec(spec); spec.loader.exec_module(trace)
def sub(path, old, new, count):
    text = path.read_text(); assert text.count(old) == count, (path, text.count(old)); path.write_text(text.replace(old, new))
sub(I / "🏗️ultimate-limit-state/🦀️.rs", '"A2.2.2", "Table 4.4a"', '"A2.2.2", "EN 1991-2 Table 4.4a"', 2)
sub(I / "📐️annex-criteria/🦀️.rs", '"Table A2.4, EN 1991-2 Table 4.4a"', '"EN 1991-2 Table 4.4a"', 1)
doc = json.loads((A / "🧭️spec-trace/🔣️.json").read_text())
rows = {item["id"]: item for item in doc["items"]}
for key, checks in {
    "E90.17": ["en1990.resistance.assumed."], "E90.18": ["en1990.resistance.assumed."],
    "E90.25": ["en1990.a2.traffic-group."], "E90.26": ["en1990.a2.traffic-group-combination.", "en1990.a2.traffic-group-governing."],
    "E90.27": ["en1990.a2.acceleration.", "en1990.a2.twist.", "en1990.a2.deflection."],
}.items():
    rows[key]["realisation"]["checks"] += checks
rows["E90.27"]["clause"] = "A2.4.3-A2.4.4"
problems = trace.verify("en1990", doc)
assert not problems, problems
trace.write("en1990", doc)
