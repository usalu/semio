"""Independent oracle of the changed-file to play-scope table: recomputes every corpus case from the rules and graph and compares with the stored expectation."""
import json
import sys
from pathlib import Path

root = Path(__file__).resolve().parent.parent
data = json.loads((root / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf8"))
rules, graph = data["rules"], data["graph"]
variants_of = {}
for pane in graph["panes"]:
    for component in pane["components"]:
        variants_of.setdefault(component, []).append(pane["variant"])
order = [pane["variant"] for pane in graph["panes"]]


def select(changed):
    picked, shell, full, relevant = set(), False, False, False
    for raw in changed:
        path = raw.replace("\\", "/")
        if path.startswith("./"):
            path = path[2:]
        if any(path.startswith(p) for p in rules["ignoredPrefixes"]) or any(path.endswith(s) for s in rules["ignoredSuffixes"]):
            continue
        relevant = True
        owners = [(len(c["ownerRoot"]), c["id"]) for c in graph["components"] if path.startswith(c["ownerRoot"])]
        if owners:
            best = max(length for length, _ in owners)
            for length, identifier in owners:
                if length == best:
                    picked.update(variants_of.get(identifier, []))
        elif any(path.startswith(p) for p in rules["fullPrefixes"]):
            full = True
        elif any(path.startswith(p) for p in rules["shellPrefixes"]):
            shell = True
        else:
            full = True
    chosen = [v for v in order if v in picked]
    if not relevant or (not full and not chosen and not shell):
        return {"kind": "none", "variants": [], "scope": None}
    if not chosen:
        chosen = [rules["shellVariant"]]
    if full or len(chosen) > rules["maxScopedVariants"]:
        return {"kind": "full", "variants": order, "scope": None}
    return {"kind": "scoped", "variants": chosen, "scope": ",".join(chosen)}


bad = [case["name"] for case in data["cases"] if select(case["changed"]) != case["expected"]]
print(f"{len(data['cases'])} cases, {len(bad)} mismatches {bad}")
sys.exit(1 if bad else 0)
