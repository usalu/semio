"""🧫️ Writes the fixture of the staged inertial-consistency oracle into the stage: `python3 fixture.py <stage tree> <live staffage folder>` runs the staged `🐍️.py` as if it stood in the live tree (its oracle helpers and the sample figure are read there), builds the case and its numpy values as `oracle.run` does, keeps every stored value of the live fixture (they equal the built ones within the tolerance of the oracle; the last digit of the random accelerations depends on the machine), adds the sampling and writes `🧫️fixtures/🏃️inertial-consistency/🔣️.json` of the stage with the same formatting. The adapter module of the test host is not needed to build the case and is replaced by an empty one."""
import json
import sys
import types
from pathlib import Path

sys.modules["semio_repo_test"] = types.SimpleNamespace(Adapter=object, Outcome=object)

stage, live = Path(sys.argv[1]), Path(sys.argv[2])
case = Path("🧪️tests") / "🏃️inertial-consistency" / "🐍️.py"
scope = {"__file__": str(live / case), "__name__": "staged"}
exec(compile((stage / case).read_text(encoding="utf8"), str(stage / case), "exec"), scope)
doc = scope["build"]()
values = scope["compute"](doc)
doc["oracle"] = {"tool": values.pop("_tool"), "version": values.pop("_version"), "values": values}
out = stage / "🧫️fixtures" / "🏃️inertial-consistency" / "🔣️.json"
stored = json.loads((live / "🧫️fixtures" / "🏃️inertial-consistency" / "🔣️.json").read_text(encoding="utf8"))
close = scope["oracle"].close
same = all(close(stored[k], doc[k]) for k in stored if k != "oracle") and all(close(stored["oracle"]["values"][k], values[k]) for k in stored["oracle"]["values"])
merged = {k: stored.get(k, doc[k]) for k in doc}
merged["oracle"] = {**stored["oracle"], "values": {k: stored["oracle"]["values"].get(k, values[k]) for k in values}}
out.write_text(json.dumps(merged, ensure_ascii=False, indent=1) + "\n", encoding="utf8")
print("sampling", json.dumps(values["sampling"]))
print("the stored case equals the built one within the tolerance of the oracle:", same, "; its values are kept, the sampling is added")
