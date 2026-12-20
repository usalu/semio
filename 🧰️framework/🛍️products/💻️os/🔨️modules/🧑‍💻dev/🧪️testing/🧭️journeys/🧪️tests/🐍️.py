"""🐍️ Independent oracle of affected-journey selection: reads the real suite and matrix, derives each journey's trigger paths from its own file, its touches, the shared paths, the suite, the matrix and the catalogues its label references name, and prints every vector it disagrees with."""
import json, pathlib, re, sys

root = pathlib.Path(sys.argv[1])
vectors = json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "🔣️.json").read_text())
suite = json.loads((root / vectors["suite"]).read_text())
matrix = json.loads((root / suite["matrix"]).read_text())
source = lambda entry: "🧰️framework/🔨️modules/🖱️ui/🌐️i18n" if entry["kind"] == "ui-chrome" else entry.get("file") or entry["directory"]

def references(value, key=""):
    if isinstance(value, str): return [value] if (key in ("name", "text") or key.endswith("Label")) and re.match(r"^[a-z][a-z0-9-]*:", value) else []
    if isinstance(value, list): return [item for row in value for item in references(row, key)]
    if isinstance(value, dict): return [item for name, row in value.items() for item in references(row, name)]
    return []

def triggers(journey):
    scope = {"mount": matrix["mount"], "introduction": suite["mount"].get("introduction")} if journey["id"] == "mount" else {"mount": matrix["mount"], "row": next(row for row in matrix["rows"] if row["id"] == journey["id"])["steps"]}
    names = {reference.split(":", 1)[0] for reference in references(scope)}
    return [journey["file"], *journey["touches"], *suite["shared"], vectors["suite"], suite["matrix"], *(source(suite["catalogues"][name]) for name in names)]

inside = lambda path, prefix: path == prefix or path.startswith(prefix.rstrip("/") + "/")
failures = []
for vectors in (vectors, json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "generation2d.json").read_text())):
    suite = json.loads((root / vectors["suite"]).read_text())
    matrix = json.loads((root / suite["matrix"]).read_text())
    for case in vectors["cases"]:
        selected = [journey["id"] for journey in suite["journeys"] if any(inside(path, prefix) for path in case["changed"] for prefix in triggers(journey))]
        if selected != case["selected"]: failures.append([case["name"], selected])
print(json.dumps({"failures": failures}, ensure_ascii=False))
sys.exit(1 if failures else 0)
