"""🧱️ Python oracle for trusted catalog resume: derives from the dependency table alone which package phases a changed input must rebuild.
Run `python3 🐍️.py` to verify, `python3 🐍️.py --write` to regenerate the fixture."""
import json, os, sys

PACKAGES = [
    {"pluginId": "stdio", "dependencies": []},
    {"pluginId": "stdio-text", "dependencies": ["stdio"]},
    {"pluginId": "gis", "dependencies": []},
    {"pluginId": "note", "dependencies": ["gis"]},
    {"pluginId": "space", "dependencies": ["note", "stdio"]},
]
SCENARIOS = [
    {"name": "leaf-edit", "changed": ["stdio-text"]},
    {"name": "root-edit", "changed": ["gis"]},
    {"name": "shared-dependency-edit", "changed": ["stdio"]},
    {"name": "two-edits", "changed": ["stdio-text", "note"]},
    {"name": "no-edit", "changed": []},
]

def rebuilt(scenario):
    names = [p["pluginId"] for p in PACKAGES]
    dirty = set(scenario["changed"])
    for p in PACKAGES:
        if set(p["dependencies"]) & dirty:
            dirty.add(p["pluginId"])
    return [n for n in names if n in dirty]

def build():
    return {"packages": PACKAGES, "scenarios": [{**s, "rebuilt": rebuilt(s)} for s in SCENARIOS], "crashAfter": ["stdio", "stdio-text"]}

if __name__ == "__main__":
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧫️fixtures", "🔣️.json")
    data = build()
    if "--write" in sys.argv:
        open(path, "w", encoding="utf-8").write(json.dumps(data, indent=1, ensure_ascii=False) + "\n")
    elif json.load(open(path, encoding="utf-8")) != data:
        sys.exit("trusted catalog resume fixture differs from the oracle")
    by = {s["name"]: s["rebuilt"] for s in data["scenarios"]}
    assert by["shared-dependency-edit"] == ["stdio", "stdio-text", "space"] and by["root-edit"] == ["gis", "note", "space"] and by["no-edit"] == []
    print(f"trusted-catalog resume oracle: {len(data['scenarios'])} scenarios ok")
