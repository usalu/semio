import json
from pathlib import Path
rows = json.loads(Path(__file__).with_name("shortcut-full-roster.json").read_text())
assert len(rows) == 29 and len({r["action"] for r in rows}) == 29
recognized = {"shift", "mod", "pageup", "pagedown", "escape", "delete", "backspace", "enter", "arrowleft", "arrowright", "arrowup", "arrowdown", "f1"} | set("= -0g][dctp".replace(" ", "")) | {"o"}
result = []
for row in rows:
    variants = []
    for chord in row["keys"].split(","):
        tokens = chord.split("+")
        assert all(t in recognized for t in tokens), (row, tokens)
        for apple in ([False, True] if "mod" in tokens else [False]):
            variants.append({"key": next(t for t in tokens if t not in ("mod", "shift")), "control": "mod" in tokens and not apple, "meta": "mod" in tokens and apple, "shift": "shift" in tokens, "alt": False})
    result.append({**row, "alternatives": variants})
print(json.dumps(result, ensure_ascii=False, indent=2))
