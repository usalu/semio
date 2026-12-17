"""🧪 Compare the captured raw scanner and verdict with Python and registered counts with SQLite."""
from pathlib import Path
import ast
import importlib.util
import json
import sqlite3
import sys

sys.dont_write_bytecode = True
root = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🚷️raw-process-spawn")
capture = Path(__file__).parent / "🗑️generated/tool-spawns-capture-result.json"
actual = json.loads(capture.read_bytes())
spec = importlib.util.spec_from_file_location("raw_process_oracle", root / "🧪️tests/🐍️oracle/🐍️.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
fixture = json.loads((root / "🧪️tests/🧫️fixtures/🔣️.json").read_bytes())
registry, base = fixture["registry"], fixture["law"]
cfg = oracle.build_cfg(registry, base)
for case, row in zip(fixture["scanCases"], actual["raw"]["scans"], strict=True):
    assert oracle.scan(case["path"], case["text"], cfg) == row["sites"], case["name"]
for case, row in zip(fixture["lawCases"], actual["raw"]["laws"], strict=True):
    sites = [s for f in case["files"] for s in oracle.scan(f["path"], f["text"], cfg)]
    assert sites == row["sites"], case["name"]
    law = dict(base, exceptions=case.get("exceptions", []),
               interfaces=case.get("interfaces", base["interfaces"]),
               roots=case.get("roots", base["roots"]))
    assert oracle.evaluate(sites, registry, law) == (row["rows"], row["findings"], row["stale"]), case["name"]
for case, row in zip(json.loads((capture.parent.parent / "tool-spawns-raw-rust.json").read_bytes()),
                     actual["raw"]["rust"], strict=True):
    assert oracle.scan(case["path"], case["text"], cfg) == row["sites"], case["id"]
for case, row in zip(json.loads((capture.parent.parent / "tool-spawns-raw-go.json").read_bytes()),
                     actual["raw"]["go"], strict=True):
    assert oracle.scan(case["path"], case["text"], cfg) == row["sites"], case["id"]
for case, row in zip(json.loads((capture.parent.parent / "tool-spawns-raw-python.json").read_bytes()),
                     actual["raw"]["python"], strict=True):
    assert oracle.scan(case["path"], case["text"], cfg) == row["sites"], case["id"]
    calls = {(node.lineno, node.func.value.id + "." + node.func.attr)
             for node in ast.walk(ast.parse(case["text"])) if isinstance(node, ast.Call)
             and isinstance(node.func, ast.Attribute) and isinstance(node.func.value, ast.Name)}
    assert all((site["line"], site["callee"]) in calls for site in row["sites"]), case["id"]
for case, row in zip(json.loads((capture.parent.parent / "tool-spawns-raw-ecma.json").read_bytes()),
                     actual["raw"]["ecma"], strict=True):
    assert oracle.scan(case["path"], case["text"], cfg) == row["sites"], case["id"]
evidence = json.loads((capture.parent.parent / "tool-spawns-registry-evidence.json").read_bytes())
files = set(evidence["files"])
source = evidence["source"]
checked = []

def evidence_row(tool, path, detail):
    checked.append(dict(rule="registry", path=path, tool=tool, detail=detail))

def json_pointer(rule):
    if rule["file"] not in source:
        return None
    document = json.loads(source[rule["file"]])
    for part in rule["pointer"].split("/")[1:]:
        document = document.get(part) if isinstance(document, dict) else None
    return document

for tool in evidence["tools"]:
    name = tool["id"]
    for field, role in [(tool["adapter"], "adapter"), (tool["provision"].get("installer"), "installer")]:
        if field is not None and field not in files and field not in source:
            evidence_row(name, field, f"the {role} module does not exist")
    pin = tool["pin"]
    if pin["state"] in {"pinned", "constrained"} and json_pointer(pin["version"]) is None:
        evidence_row(name, pin["version"]["file"], "the pin file gives no version")
    if "digests" in pin:
        digests = pin["digests"]
        if not any(all(row.get(key) == value for key, value in digests["where"].items())
                   for row in json_pointer(digests) or []):
            evidence_row(name, digests["file"], "the pin file gives no digests")
    if pin["state"] == "floating" and "gap" not in pin:
        evidence_row(name, "", "a floating pin must state its gap")
    for pattern in tool["adapterScope"] + tool["allowedCallers"]:
        if "**" not in pattern and not any(oracle.glob_regex(pattern).fullmatch(file) for file in files):
            evidence_row(name, pattern, "the glob matches no file")
for funnel in evidence["funnels"]:
    path, marker = funnel["path"], funnel["marker"]
    if path not in source:
        evidence_row("funnels", path, "the process funnel does not exist")
    elif marker not in source[path]:
        evidence_row("funnels", path, f"the process funnel no longer routes registered tools through the registry ({marker} is missing)")
assert checked == actual["registryEvidence"]

db = sqlite3.connect(":memory:")
db.execute("create table sites (path, tool, form, scope)")
registered = actual["registered"]
db.executemany("insert into sites values (:path,:tool,:form,:scope)", registered["scan"]["sites"])
counts = db.execute("""
    select path, tool, form, scope, count(*) from sites where form != 'declared'
    group by path, tool, form, scope order by path, tool, form
""").fetchall()
assert counts == [tuple(row[k] for k in ("path", "tool", "form", "scope", "count"))
                  for row in registered["summary"]["entries"]]
print("Exact Python raw scanner and law records, plus SQLite registered aggregates, matched.")
