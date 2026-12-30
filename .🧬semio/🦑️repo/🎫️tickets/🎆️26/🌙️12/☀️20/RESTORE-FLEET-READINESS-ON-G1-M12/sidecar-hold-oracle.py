from pathlib import Path
import json

root = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree")
policy = json.loads((root / "🔁️replica/🧷️sidecars/🧬️schema/🔣️.json").read_bytes())["definitions"]["Retirement"]["const"]["starts"]
cases = json.loads(Path(__file__).with_name("sidecar-hold-cases.json").read_bytes())
diagnostics = {"launch": 0,"continuity": 0,"adopt-while-launch-denied":0}
for case in cases:
    launch = case["healthy"] and (case["retirement"] == "none" or case["retirement"] in policy["execute-only"])
    adopted = case["adopt"] and case["state"] == "running"
    if not case["adopt"]:
        assert (case["state"] == "running") == launch
        diagnostics["launch"] += 1
    elif adopted:
        diagnostics["continuity"] += 1
        if not launch:
            diagnostics["adopt-while-launch-denied"] += 1
assert diagnostics == {"launch":1,"continuity":3,"adopt-while-launch-denied":2}
print(json.dumps(diagnostics))
