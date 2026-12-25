"""🐍️ Second oracle of the exit decision of the sidecar launcher: reads the schema and the fixture and prints one JSON decision per fixture row, computed without the TypeScript."""
import json
import pathlib

here = pathlib.Path(__file__).resolve().parent
rest = json.loads((here.parents[1] / "🧬️schema" / "🔣️.json").read_text(encoding="utf-8"))["definitions"]["Restart"]["const"]["rest"]
fixture = json.loads((here / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf-8"))
decisions = []
for row in fixture["exits"]:
    if row["code"] == 75:
        decisions.append({"kind": "code"})
    elif row["code"] == rest["exitStatus"] and row["role"] in rest["milliseconds"]:
        decisions.append({"kind": "rest", "waitMilliseconds": rest["milliseconds"][row["role"]]})
    else:
        decisions.append({"kind": "crash"})
assert all(wait < fixture["freshMilliseconds"] for wait in rest["milliseconds"].values()), "a resting role would read as gone"
print(json.dumps(decisions))
