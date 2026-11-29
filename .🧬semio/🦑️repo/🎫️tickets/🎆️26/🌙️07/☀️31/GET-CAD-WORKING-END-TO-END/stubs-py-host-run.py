"""Runs the cad Python reference through the REAL repository Python test host (🖥️host/🐍️.py), natively: builds the plan the coordinator would build from the feature (scenario ids, outline bases, doc strings, declared fixtures) and executes the host."""
import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path("/Users/ueli/Documents/semio")
SUBSET = ROOT / "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any"
CASE = SUBSET / "🧪️tests/📐️mutate-cad-1"
WORK = ROOT / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/🗑️generated/stubs-host-work"
HOST = ROOT / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🖥️host/🐍️.py"
feature = (CASE / "🥒️.feature").read_text(encoding="utf8")
scenarios, inputs = [], {}
for block in re.split(r"\n  (?=@id-)", feature)[1:]:
    tag = block.split("\n", 1)[0].strip()[4:]
    doc = re.search(r'"""\n(.*?)\n\s*"""', block, re.S)
    if not doc or "Examples:" not in block:
        continue
    table = block.split("Examples:", 1)[1].strip().splitlines()
    header = [c.strip() for c in table[0].strip().strip("|").split("|")]
    for row in table[1:]:
        values = dict(zip(header, [c.strip() for c in row.strip().strip("|").split("|")]))
        text = doc.group(1)
        for key, value in values.items():
            text = text.replace("<%s>" % key, value)
        for uri in re.findall(r"shared://\S+?\.json", text):
            inputs[uri] = str((SUBSET / "🧪️tests/🧫️fixtures" / uri[len("shared://"):]).relative_to(ROOT))
        scenarios.append({"id": "%s-%s" % (tag, values["id"]), "outlineOf": tag, "level": "exhaustive", "seed": "", "steps": [{"text": "", "docString": text}]})
scenarios.append({"id": "identity-round-trip", "level": "long", "seed": "", "steps": [{"text": "Given the committed before-snapshot shared://🧬️mutations/📎replace-references/🔄️swaps/📸️snapshot/⬅️before/🔣️.json"}]})
inputs["shared://🧬️mutations/📎replace-references/🔄️swaps/📸️snapshot/⬅️before/🔣️.json"] = str((SUBSET / "🧪️tests/🧫️fixtures/🧬️mutations/📎replace-references/🔄️swaps/📸️snapshot/⬅️before/🔣️.json").relative_to(ROOT))
WORK.mkdir(parents=True, exist_ok=True)
plan = {"workDir": str(WORK), "outputDir": str(WORK / "out"), "owner": "s.cad.cad", "case": "mutate-cad-1", "implementation": "python", "role": "oracle", "scenarios": scenarios, "inputs": [{"uri": u, "path": p} for u, p in inputs.items()]}
(WORK / "plan.json").write_text(json.dumps(plan), encoding="utf8")
done = subprocess.run([sys.executable, str(HOST), "--plan", str(WORK / "plan.json"), "--out", str(WORK / "results.jsonl"), "--adapter", str(CASE / "🐍️.py")], cwd=ROOT)
results = [json.loads(line) for line in (WORK / "results.jsonl").read_text(encoding="utf8").splitlines()]
bad = [r for r in results if r["status"] != "passed"]
print("host exit", done.returncode, "scenarios", len(results), "passed", len(results) - len(bad))
for r in bad[:10]:
    print(r["scenario"], r["status"], r["diagnostics"][0]["message"][:200])
