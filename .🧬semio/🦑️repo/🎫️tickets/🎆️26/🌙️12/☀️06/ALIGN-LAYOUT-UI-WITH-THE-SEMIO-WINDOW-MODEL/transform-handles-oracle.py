import json, sys

HANDLES = ["move-axes", "rotate", "scale-axes", "scale-uniform"]
HOST_KEYS = {"move-axes": "moveAxes", "rotate": "rotate", "scale-axes": "scaleAxes", "scale-uniform": "scaleUniform"}
CASES = [
    ("defaults arm every handle", []),
    ("rotate off", [("rotate", False)]),
    ("move axes off", [("move-axes", False)]),
    ("both scale handles off", [("scale-axes", False), ("scale-uniform", False)]),
    ("only uniform scale stays", [("move-axes", False), ("rotate", False), ("scale-axes", False)]),
    ("every handle off", [(h, False) for h in HANDLES]),
    ("off then on again", [("rotate", False), ("rotate", True)]),
    ("switching an armed handle on is idempotent", [("scale-axes", True), ("scale-axes", True)]),
    ("switching a disarmed handle off is idempotent", [("move-axes", False), ("move-axes", False)]),
    ("all off then one back on", [(h, False) for h in HANDLES] + [("scale-uniform", True)]),
]
INVALID = ["", "spin", "Rotate", "move_axes", "scale"]


def run(toggles):
    state = {h: True for h in HANDLES}
    changes = 0
    for handle, enabled in toggles:
        if state[handle] != enabled:
            changes += 1
        state[handle] = enabled
    return state, changes


cases = []
for name, toggles in CASES:
    state, changes = run(toggles)
    cases.append({
        "name": name,
        "toggles": [{"handle": h, "enabled": e} for h, e in toggles],
        "changes": changes,
        "handles": {HOST_KEYS[h]: state[h] for h in HANDLES},
        "gumball": any(state.values()),
    })
text = json.dumps({"handles": HANDLES, "hostKeys": [HOST_KEYS[h] for h in HANDLES], "cases": cases, "invalid": INVALID}, indent=2, ensure_ascii=False) + "\n"
if len(sys.argv) > 2 and sys.argv[1] == "--check":
    sys.exit(0 if open(sys.argv[2]).read() == text else "fixture differs from the oracle")
if len(sys.argv) > 1:
    open(sys.argv[1], "w").write(text)
else:
    sys.stdout.write(text)
