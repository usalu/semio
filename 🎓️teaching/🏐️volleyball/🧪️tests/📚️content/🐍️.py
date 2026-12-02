"""📚️ Independent oracle of the content catalogs: jsonschema (Draft 7) validates the technique, rules and lesson catalogs against their schemas, then the cross-document laws are checked a second time in Python: unique ids, both languages non-empty in every text, technique clips from the staffage clip list, lesson steps that point at a role, rotation and phase that exist in the rotation schema (and in the system catalogs once they exist).
@see ./🟦️.ts — the TypeScript test that compares its ajv verdict and counts with this report
@see ./🥒️.feature — the language-agnostic specification
Usage: python -I 🐍️.py (prints the JSON report; exit code 1 when anything is wrong)."""
import json
import sys
from pathlib import Path

from jsonschema import Draft7Validator

ROOT = Path(__file__).resolve().parents[2]
CLIPS = ["ready-stance", "walk", "jog", "run", "backpedal", "shuffle-left", "shuffle-right", "crossover-left", "crossover-right", "transition-to-approach", "approach-spike", "block-jump", "swing-block-jump", "underhand-serve", "float-serve", "topspin-serve", "jump-serve", "jump-float-serve", "overhand-set", "bump-set", "back-set", "forearm-pass", "dig", "overhand-pass", "tip", "pokey", "roll-shot", "cut-shot", "sky-ball-serve", "sprawl", "pancake", "celebrate"]
DOCS = {
    "techniques": ("🧬️schema/🎯️technique/🔣️.json", ["🗂️catalog/🎯️techniques/🔣️.json"]),
    "rules": ("🧬️schema/📜️rules/🔣️.json", ["🗂️catalog/📜️rules/indoor/🔣️.json", "🗂️catalog/📜️rules/beach/🔣️.json"]),
    "lessons": ("🧬️schema/📚️lesson/🔣️.json", ["🗂️catalog/📚️lessons/🔣️.json"]),
}


def load(path):
    return json.loads((ROOT / path).read_text(encoding="utf-8"))


def texts(node, path="$"):
    if isinstance(node, dict):
        if set(node) == {"en", "de"}:
            yield path, node
        else:
            for k, v in node.items():
                yield from texts(v, f"{path}.{k}")
    elif isinstance(node, list):
        for i, v in enumerate(node):
            yield from texts(v, f"{path}[{i}]")


def dupes(ids):
    seen, out = set(), []
    for i in ids:
        if i in seen:
            out.append(i)
        seen.add(i)
    return out


def system_facts():
    rotation = load("🧬️schema/🔄️rotation/🔣️.json")["$defs"]
    facts = {"phases": set(rotation["Phase"]["enum"]), "roles": {"5-1": {"S", "OPP", "OH1", "OH2", "MB1", "MB2", "L"}, "beach-2": {"P1", "P2"}}, "rotations": {"5-1": set(range(1, 7)), "beach-2": {1, 2}}}
    for name in ("5-1", "beach-2"):
        file = ROOT / "🗂️catalog/🔄️systems" / name / "🔣️.json"
        if file.exists():
            system = json.loads(file.read_text(encoding="utf-8"))["system"]
            facts["roles"][name] = {r["id"] for r in system["roles"]}
            facts["rotations"][name] = {r["id"] for r in system["rotations"]}
    return facts


def main():
    errors, counts = [], {}
    loaded = {}
    for name, (schema_path, files) in DOCS.items():
        validator = Draft7Validator(load(schema_path))
        for file in files:
            doc = load(file)
            loaded[file] = doc
            errors += [f"{file}: {'/'.join(map(str, e.absolute_path))}: {e.message}" for e in validator.iter_errors(doc)]
            for path, text in texts(doc):
                if not (text["en"].strip() and text["de"].strip()):
                    errors.append(f"{file}: {path}: empty language")
    techniques = loaded["🗂️catalog/🎯️techniques/🔣️.json"]["techniques"]
    counts["techniques"] = len(techniques)
    errors += [f"technique id repeated: {i}" for i in dupes(t["id"] for t in techniques)]
    errors += [f"technique {t['id']}: unknown clip {t['clip']}" for t in techniques if t["clip"] not in CLIPS]
    source_ids = {s["id"] for s in loaded["🗂️catalog/🎯️techniques/🔣️.json"]["sources"]}
    for t in techniques:
        for r in [t["launch"]["speed"], t["launch"]["angle"], t["launch"]["spin"]["rate"], t["contactHeight"], t["timing"]["offsetMs"]]:
            if r["min"] > r["max"]:
                errors.append(f"technique {t['id']}: range min above max")
            if r["basis"] == "literature" and not r["sources"]:
                errors.append(f"technique {t['id']}: literature value without source")
            errors += [f"technique {t['id']}: unknown source {s}" for s in r["sources"] if s not in source_ids]
    for disc in ("indoor", "beach"):
        file = f"🗂️catalog/📜️rules/{disc}/🔣️.json"
        rules = [r for s in loaded[file]["sections"] for r in s["rules"]]
        counts[f"rules-{disc}"] = len(rules)
        errors += [f"{disc}: rule id repeated: {i}" for i in dupes(r["id"] for r in rules)]
        errors += [f"{disc}: section id repeated: {i}" for i in dupes(s["id"] for s in loaded[file]["sections"])]
    lessons = loaded["🗂️catalog/📚️lessons/🔣️.json"]
    counts["lessons"] = len(lessons["lessons"])
    counts["glossary"] = len(lessons["glossary"])
    errors += [f"lesson id repeated: {i}" for i in dupes(l["id"] for l in lessons["lessons"])]
    errors += [f"glossary id repeated: {i}" for i in dupes(g["id"] for g in lessons["glossary"])]
    facts = system_facts()
    steps = 0
    for lesson in lessons["lessons"]:
        errors += [f"{lesson['id']}: step id repeated: {i}" for i in dupes(s["id"] for s in lesson["steps"])]
        states = [s["state"] for s in lesson["steps"]] + [r["state"] for r in lesson.get("responsibilities", [])]
        steps += len(states)
        for st in states:
            sysid = st["system"]
            if sysid != lesson["system"]:
                errors.append(f"{lesson['id']}: state of another system")
            if st["phase"] not in facts["phases"]:
                errors.append(f"{lesson['id']}: unknown phase {st['phase']}")
            if st["rotation"] not in facts["rotations"][sysid]:
                errors.append(f"{lesson['id']}: unknown rotation {st['rotation']}")
            if "role" in st and st["role"] not in facts["roles"][sysid]:
                errors.append(f"{lesson['id']}: unknown role {st['role']}")
        if lesson["kind"] == "role":
            if [s["state"]["rotation"] for s in lesson["steps"]] != [1, 2, 3, 4, 5, 6]:
                errors.append(f"{lesson['id']}: role lesson must narrate rotations 1 to 6 in order")
            if any(s["state"].get("role") != lesson["role"] for s in lesson["steps"]):
                errors.append(f"{lesson['id']}: step of another role")
    for disc, system in (("indoor", "5-1"), ("beach", "beach-2")):
        for s in (x for sec in loaded[f"🗂️catalog/📜️rules/{disc}/🔣️.json"]["sections"] for r in sec["rules"] for x in [r.get("scene")] if x):
            if "rotation" in s and s["rotation"] not in facts["rotations"][s.get("system", system)]:
                errors.append(f"{disc}: scene with unknown rotation {s['rotation']}")
            if "phase" in s and s["phase"] not in facts["phases"]:
                errors.append(f"{disc}: scene with unknown phase {s['phase']}")
    counts["states"] = steps
    print(json.dumps({"errors": errors, "counts": counts}, ensure_ascii=False))
    sys.exit(1 if errors else 0)


main()
