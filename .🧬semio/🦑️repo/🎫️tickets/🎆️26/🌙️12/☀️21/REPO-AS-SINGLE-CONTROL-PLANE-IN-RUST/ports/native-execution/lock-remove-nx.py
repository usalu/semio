#!/usr/bin/env python3
"""🔒️ Takes out of a bun.lock what nothing but Nx needs: python3 -I lock-remove-nx.py <bun.lock> <new bun.lock> <removed.json>

Walks forward from every workspace over the lock's own edges, before and after the Nx requirements are gone. Works on the text: every line that stays is the same line."""
import json, re, sys

NX = ("nx", "@nx/js", "@nxlv/python")
GROUPS = ("dependencies", "devDependencies", "optionalDependencies", "peerDependencies")
source, target, report = sys.argv[1:]
text = open(source, encoding="utf-8", newline="").read()
lock = json.loads(re.sub(r",(\s*[}\]])", r"\1", text))
packages, workspaces = lock["packages"], lock["workspaces"]


def parts(key):
    words = key.split("/")
    out = []
    while words:
        out.append("/".join(words[:2]) if words[0].startswith("@") else words[0])
        words = words[2 if words[0].startswith("@") else 1:]
    return out


def facts(entry):
    return next((value for value in entry if isinstance(value, dict)), {})


def edges(owner):
    return [name for group in GROUPS for name in owner.get(group, {})]


def find(home, name):
    for depth in range(len(home), -1, -1):
        key = "/".join(home[:depth] + [name])
        if key in packages:
            return key
    return None


def reach(roots):
    seen, unresolved = set(), set()
    todo = [([] if path == "" else [owner["name"]], owner) for path, owner in roots.items()]
    while todo:
        home, owner = todo.pop()
        for name in edges(owner):
            key = find(home, name)
            if key is None:
                unresolved.add(("/".join(home), name))
            elif key not in seen:
                seen.add(key)
                entry = packages[key]
                path = entry[0].split("@workspace:", 1)[1] if "@workspace:" in entry[0] else None
                todo.append((parts(key), roots[path] if path in roots else facts(entry)))
    return seen, unresolved


without = {path: {group: ({name: value for name, value in row.items() if name not in NX} if group in GROUPS else row) for group, row in owner.items()} for path, owner in workspaces.items()}
members = {key for key, entry in packages.items() if "@workspace:" in entry[0]}
before, open_before = reach(workspaces)
after, open_after = reach(without)
removed = before - after - members
start = text.index('\n  "packages": {')
head, body = text[:start], text[start:]
for name in NX:
    head = re.sub(r'\n        "%s": "[^"@]*",?(?=\n)' % re.escape(name), "", head)
head = re.sub(r'\n    "nx@[^"]*": "[^"]*",?(?=\n)', "", head)
for key in removed:
    body, count = re.subn(r'\n\n?    %s: (?:\[[^\n]+\]|\[\n.*?\n    \]),?(?=\n)' % re.escape(json.dumps(key, ensure_ascii=False)), "", body, count=1, flags=re.S)
    assert count == 1, key
result = head + body if re.search(r",\n *[}\]]", text) else re.sub(r",(\n *[}\]])", r"\1", head + body)
result = result.replace('"packages": {\n\n', '"packages": {\n')
open(target, "w", encoding="utf-8", newline="").write(result)
json.dump(sorted(removed), open(report, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print(len(packages), "entries,", len(removed), "removed,", len(packages) - len(before | members), "were unreachable before")
print("requirements without an entry, new:", sorted(open_after - open_before))
print("unreachable before:", sorted(set(packages) - before - members)[:20])
