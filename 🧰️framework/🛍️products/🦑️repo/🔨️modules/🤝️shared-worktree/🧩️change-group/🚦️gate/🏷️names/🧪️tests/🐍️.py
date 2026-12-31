"""🔮️ Independent oracle of the names check (standard library): reads the same cases with its own reader of imports and exports."""
import json
import pathlib
import posixpath
import re
import sys

fixture = json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf-8"))
NAMED = re.compile(r'(import|export)\s*\{([^}]*)\}\s*from\s*"(\.[^"]*)"')
STAR = re.compile(r'export\s*\*\s*from\s*"(\.[^"]*)"')
OWN = re.compile(r"export\s+(?:const|let|function|class|type|interface)\s+(\w+)")


def target(importer, specifier):
    return posixpath.normpath(posixpath.join(posixpath.dirname(importer), specifier))


def offered(path, tree, seen=frozenset()):
    text = tree[path]
    names = set(OWN.findall(text))
    names |= {part.split(" as ")[-1].strip() for kind, body, _ in NAMED.findall(text) if kind == "export" for part in body.split(",") if part.strip()}
    for specifier in STAR.findall(text):
        star = target(path, specifier)
        if star in tree and star not in seen:
            names |= offered(star, tree, seen | {path})
    return names


def lacking(tree):
    found = set()
    for importer, text in tree.items():
        for _, body, specifier in NAMED.findall(text):
            path = target(importer, specifier)
            for part in body.split(","):
                name = part.split(" as ")[0].strip()
                if name and (path not in tree or name not in offered(path, tree)):
                    found.add((importer, path, name, path in tree))
    return found


def decide(case):
    after = case["files"]
    before = dict(after)
    for path, old in case["previous"].items():
        if old is None:
            before.pop(path, None)
        else:
            before[path] = old
    had = lacking(before)
    broken = {}
    for importer, path, name, present in lacking(after):
        if (importer, path, name, True) in had or (importer, path, name, False) in had:
            continue
        removed = path in before and name in offered(path, before)
        if not removed and importer not in case["members"]:
            continue
        broken.setdefault((path, importer, present or removed), set()).add(name)
    return sorted(
        ({"path": path, "reason": (f"missing-export {','.join(sorted(names))}" if named else "missing-file") + f" <- {importer}"} for (path, importer, named), names in broken.items()),
        key=lambda row: (row["path"], row["reason"]),
    )


failures = [case["name"] for case in fixture["cases"] if decide(case) != case["expected"]]
print(f"{len(fixture['cases'])} cases, {len(failures)} failed")
for failure in failures:
    print(failure)
sys.exit(1 if failures else 0)

