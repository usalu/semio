# 🧪️ Runs the coverage cases of `🔣️coverage.json` against the spec-trace generator, and the `complete` switch: `python -I -B 🐍️.py`.
import importlib.util, json, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("spec_trace", os.path.join(HERE, "..", "..", "🧰️codegen", "🐍️.py"))
generator = importlib.util.module_from_spec(spec)
spec.loader.exec_module(generator)


def trace(rows, inputs):
    reason = {"en": "Judges only the entered data.", "de": "Beurteilt nur die eingegebenen Daten."}
    return {"items": [{"id": "R-1", "realisation": {"kind": "check", "checks": rows}}], "inputChecks": [{"pattern": pattern, "reason": reason} for pattern in inputs]}


cases = json.load(open(os.path.join(HERE, "🔣️coverage.json"), encoding="utf-8"))
for case in cases:
    doc = trace(case["rows"], case["inputs"])
    found = generator.coverage("en9", doc, [" ".join(json.dumps(value) for value in case["ids"])])
    assert {kind: ids for kind, ids in found.items() if ids} == case["found"], (case["name"], found)
    stale, unnamed = len(case["found"].get("stale", [])), len(case["found"].get("unnamed", []))
    assert len(generator.accounting(doc, found)) == stale, case["name"]
    assert len(generator.accounting({**doc, "complete": True}, found)) == stale + unnamed, case["name"]
sources = json.load(open(os.path.join(HERE, "🔣️sources.json"), encoding="utf-8"))
for case in sources:
    assert generator.check_templates("en9", ["\n".join(case["source"])]) == case["ids"], (case["name"], generator.check_templates("en9", ["\n".join(case["source"])]))
print(len(cases) + len(sources), "cases ok")
