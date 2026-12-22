"""🐍 Independent model of the closure-only inventory.

Reads the fixture of the scenarios, applies the edits of every step to a real directory tree, walks the whole tree with
`os.walk` (the standard library, no code of the implementation) under the declared walk rule and restricts the members to
the areas of the closure: below the root of a project, the direct files of the workspace root project, and the declared
paths. A root the full walk never reaches contributes nothing.
  🐍️.py   fail with the diff when a stored member list differs from the model (`SEMIO_FIXTURES_UPDATE=1` stores the model's member lists in the fixture)
Standard library only.
"""
import importlib.util
import json
import os
import pathlib
import sys
import tempfile

HELPER = "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py"
SPEC = importlib.util.spec_from_file_location("fixture_update", next(folder / HELPER for folder in pathlib.Path(__file__).resolve().parents if (folder / HELPER).is_file()))
fixtures = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fixtures)

FIXTURE = pathlib.Path(__file__).resolve().parent / "🧫️fixtures" / "🔣️.json"


def walk_members(root, rule):
    excluded, found = set(rule["excluded"]), []
    for directory, names, files in os.walk(root):
        names[:] = [name for name in names if name not in excluded and not os.path.islink(os.path.join(directory, name))]
        relative = os.path.relpath(directory, root).replace(os.sep, "/")
        for name in files:
            path = name if relative == "." else relative + "/" + name
            if os.path.islink(os.path.join(directory, name)):
                continue
            if name in rule["basenames"] or any(name.endswith(suffix) for suffix in rule["suffixes"]):
                found.append(path)
    return found


def restrict(members, owners, closure, declared):
    roots = {owner["name"]: owner["root"] for owner in owners}
    kept = set()
    for name in closure:
        root = roots[name]
        if root == ".":
            kept.update(path for path in members if "/" not in path)
        else:
            kept.update(path for path in members if path == root or path.startswith(root + "/"))
    for path in declared:
        if not any(owner_root != "." and (path == owner_root or path.startswith(owner_root + "/")) for owner_root in (roots[name] for name in closure)):
            kept.update(member for member in members if member == path or member.startswith(path + "/"))
    return sorted(kept)


def model(document):
    out = {}
    for scenario in document["scenarios"]:
        files, owners, rows = dict(scenario["files"]), scenario["owners"], []
        with tempfile.TemporaryDirectory() as temporary:
            root = pathlib.Path(temporary)
            for step in scenario["steps"]:
                files.update(step["edit"])
                owners = step.get("owners", owners)
                for path, content in step["edit"].items():
                    target = root / path
                    if content is None:
                        target.unlink(missing_ok=True)
                    else:
                        target.parent.mkdir(parents=True, exist_ok=True)
                        target.write_text(content, encoding="utf8")
                for path, content in scenario["files"].items():
                    if path not in step["edit"] and not (root / path).exists() and files.get(path) is not None:
                        (root / path).parent.mkdir(parents=True, exist_ok=True)
                        (root / path).write_text(content, encoding="utf8")
                rows.append(restrict(walk_members(root, document["walk"]), owners, scenario["closure"], scenario["declared"]))
        out[scenario["id"]] = rows
    return out


def main():
    document = json.loads(FIXTURE.read_text(encoding="utf8"))
    computed = model(document)
    bad = [(scenario["id"], at) for scenario in document["scenarios"] for at, (step, members) in enumerate(zip(scenario["steps"], computed[scenario["id"]])) if step["expect"].get("members") != members]
    for scenario in document["scenarios"]:
        for step, members in zip(scenario["steps"], computed[scenario["id"]]):
            step["expect"]["members"] = members
    try:
        fixtures.expect_fixture(FIXTURE, json.dumps(document, ensure_ascii=False, indent=2) + "\n")
    except fixtures.FixtureMismatch as mismatch:
        sys.exit(str(mismatch))
    print(json.dumps({"scenarios": {key: len(rows) for key, rows in computed.items()}, "mismatches": [] if fixtures.mode() == "update" else bad}, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
