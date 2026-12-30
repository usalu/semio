#!/usr/bin/env python3
"""🧶️ Derives a recipe lock from the root bun.lock (the closure of the recipe manifest, entries as they resolve today), proves every edge
and names where it differs from the lock the recipe has: python3 -I lock-nx-recipe.py <root bun.lock> <recipe package.json> <recipe bun.lock> [<derived bun.lock>]"""
import json, re, sys

GROUPS = ("dependencies", "devDependencies", "optionalDependencies", "peerDependencies")
load = lambda path: json.loads(re.sub(r",(\s*[}\]])", r"\1", open(path, encoding="utf-8").read()))
info = lambda entry: next((value for value in entry if isinstance(value, dict)), {})
root, manifest, kept = load(sys.argv[1]), load(sys.argv[2]), load(sys.argv[3])


def names(key):
    parts, result = key.split("/"), []
    while parts:
        take = 2 if parts[0].startswith("@") else 1
        result.append("/".join(parts[:take]))
        parts = parts[take:]
    return tuple(result)


def places(lock):
    return {names(key): entry for key, entry in lock["packages"].items()}


def find(packages, home, name):
    for depth in range(len(home), -1, -1):
        if home[:depth] + (name,) in packages:
            return home[:depth] + (name,)
    return None


def walk(packages):
    taken, missing, todo = {}, set(), [((), manifest)]
    while todo:
        home, owner = todo.pop()
        for group in GROUPS:
            for name in owner.get(group, {}):
                place = find(packages, home, name)
                if place is None:
                    if group == "dependencies":
                        missing.add(("/".join(home), name))
                elif place not in taken:
                    taken[place] = packages[place]
                    todo.append((place, info(packages[place])))
    return taken, missing


source = places(root)
derived, missing = walk(source)
if missing:
    sys.exit(f"requirements without an entry: {sorted(missing)}")
again, _ = walk(derived)
edges = [(home, group, name) for home, owner in [((), manifest), *((p, info(e)) for p, e in derived.items())] for group in GROUPS for name in owner.get(group, {})]
for home, group, name in edges:
    a, b = find(source, home, name), find(derived, home, name)
    if (a and source[a]) != (b and derived[b]):
        sys.exit(f"edge differs from the root lock: {'/'.join(home)} {group} {name}")
print(f"derived: {len(derived)} entries, {len(edges)} edges, every edge as in the root lock; reachable again: {len(again)}")

have, _ = walk(places(kept))
ident = lambda taken: {(entry[0], entry[-1]) for entry in taken.values()}
print(f"kept recipe lock: {len(kept['packages'])} entries")
print(f"packages only derived: {len(ident(derived) - ident(have))}, only kept: {len(ident(have) - ident(derived))}")
for name, side in (("derived", ident(derived) - ident(have)), ("kept", ident(have) - ident(derived))):
    print(f"  only {name}:", " ".join(sorted(identifier for identifier, _ in side)))

if len(sys.argv) > 4:
    lock = {"lockfileVersion": root["lockfileVersion"], "workspaces": {"": {"name": manifest["name"], "dependencies": manifest["dependencies"]}},
            "patchedDependencies": manifest["semio"]["toolPatches"], "packages": {"/".join(place): derived[place] for place in sorted(derived, key="/".join)}}
    open(sys.argv[4], "w", encoding="utf-8").write(json.dumps(lock, ensure_ascii=False, indent=2) + "\n")
