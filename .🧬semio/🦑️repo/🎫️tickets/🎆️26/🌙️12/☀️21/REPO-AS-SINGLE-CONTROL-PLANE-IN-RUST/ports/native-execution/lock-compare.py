#!/usr/bin/env python3
"""🧭️ Walks two bun.lock files in step: from every workspace along every requirement, whatever place an entry has: python3 -I lock-compare.py <old> <new>"""
import json, re, sys

GROUPS = ("dependencies", "devDependencies", "optionalDependencies", "peerDependencies")
load = lambda path: json.loads(re.sub(r",(\s*[}\]])", r"\1", open(path, encoding="utf-8").read()))
info = lambda entry: next((value for value in entry if isinstance(value, dict)), {})
old, new = load(sys.argv[1]), load(sys.argv[2])


def find(packages, home, name):
    for depth in range(len(home), -1, -1):
        key = "/".join(home[:depth] + (name,))
        if key in packages:
            return home[:depth] + (name,)
    return None


seen, todo, edges, bad = set(), [], 0, {}
for path, owner in new["workspaces"].items():
    home = () if path == "" else (owner["name"],)
    todo.append((owner["name"], home, home, owner, (owner["name"],)))
while todo:
    asker, left, right, owner, chain = todo.pop()
    for group in GROUPS:
        for name in owner.get(group, {}):
            edges += 1
            a, b = find(old["packages"], left, name), find(new["packages"], right, name)
            x, y = a and old["packages"]["/".join(a)], b and new["packages"]["/".join(b)]
            if x != y:
                bad.setdefault((asker, group, name, x and x[0], y and y[0], name in owner.get("optionalPeers", [])), chain + (name,))
            if x and y and (a, b) not in seen and "@workspace:" not in y[0]:
                seen.add((a, b))
                todo.append((y[0], a, b, info(y), chain + (name,)))
print(edges, "edges walked,", len(seen), "pairs of places,", len(bad), "kinds of edge differ")
for (asker, group, name, x, y, optional), chain in sorted(bad.items(), key=str):
    print(f"  {asker} {group}{' (optional)' if optional else ''} {name}: {x} -> {y}   first by {' > '.join(chain)}")
sys.exit(1 if bad else 0)
