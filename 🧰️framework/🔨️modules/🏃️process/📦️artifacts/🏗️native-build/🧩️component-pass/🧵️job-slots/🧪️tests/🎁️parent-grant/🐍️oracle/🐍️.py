"""🎁️ Independent Python oracle (standard library only) of a component pass inside a parent memory grant. It models the contract, not the implementation: the pass needs `peak + footprint` beside the controller (`baseline`); the grant carries `grant - baseline`. A pass that fits starts. Otherwise a need that cannot be carried even by the most this machine could ever give (`baseline + need > ceiling`) is refused at once, as is a need whose grant has no growth object at all (`none`, the ceiling is unknown). Within the ceiling the pass is never refused: with a supplementary reservation the difference `baseline + need - grant` is asked once; granted, the grant grows by it and the pass starts; refused (or an exact grant with no growth path) the pass runs alone with the rest of the grant, under the warden (`alone`). `python3 🐍️.py` prints the outcome of every case."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = json.load(open(os.path.join(HERE, "..", "🧫️fixtures", "🔣️.json"), encoding="utf-8"))


def decide(case):
    need = case["peakMegabytes"] + case["footprintMegabytes"]
    carried = case["grantMegabytes"] - case["baselineMegabytes"]
    if need <= carried:
        return {"outcome": "started", "acquired": 0, "allowance": case["grantMegabytes"], "alone": False}
    refused = {"outcome": "refused", "acquired": 0, "allowance": case["grantMegabytes"], "alone": False}
    if case["baselineMegabytes"] + need > case["ceilingMegabytes"] or case["growth"] == "none":
        return refused
    extra = case["baselineMegabytes"] + need - case["grantMegabytes"]
    if case["growth"] == "exact":
        return {"outcome": "started", "acquired": 0, "allowance": case["grantMegabytes"], "alone": True}
    if case["growth"] == "acquire-refused":
        return {"outcome": "started", "acquired": extra, "allowance": case["grantMegabytes"], "alone": True}
    return {"outcome": "started", "acquired": extra, "allowance": case["grantMegabytes"] + extra, "alone": False}


print(json.dumps({case["name"]: decide(case) for case in FIX["cases"]}))
