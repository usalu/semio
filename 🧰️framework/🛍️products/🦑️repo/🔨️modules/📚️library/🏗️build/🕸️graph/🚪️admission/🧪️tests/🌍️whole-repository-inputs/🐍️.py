"""🧪️ Independent reading of the same law: every target of an owner whose expanded inputs hold a whole-repository source pattern and that declares no freshness role. Prints the sorted `project:target` names. Standard library only; argument: the repository root."""
import json
import pathlib
import re
import sys

root = pathlib.Path(sys.argv[1])
law = json.loads((pathlib.Path(__file__).parent / "🔣️.json").read_text("utf-8"))
whole = re.compile(law["whole"])
shared = json.loads((root / "nx.json").read_text("utf-8")).get("namedInputs", {})


def expand(values, named, active):
    for value in values:
        if isinstance(value, dict):
            if isinstance(value.get("fileset"), str):
                yield value["fileset"]
            elif isinstance(value.get("input"), str) and "projects" not in value and not value.get("dependencies"):
                yield from expand([value["input"]], named, active)
        elif value.startswith("^"):
            continue
        elif value in named and value not in active:
            yield from expand(named[value], named, active | {value})
        else:
            yield value


found = []
registry = json.loads((root / "📋️build-owners.json").read_text("utf-8"))
for owner in registry["owners"]:
    if not owner["manifest"].endswith("project.json"):
        continue
    project = json.loads((root / owner["manifest"]).read_text("utf-8"))
    named = {**shared, **project.get("namedInputs", {})}
    for name, target in project.get("targets", {}).items():
        if target.get("metadata", {}).get("semio", {}).get("sourceInputObservation") == "freshness":
            continue
        if any(whole.search(pattern) for pattern in expand(target.get("inputs", ["default"]), named, frozenset())):
            found.append(f"{project['name']}:{name}")
print(json.dumps(sorted(found)))
