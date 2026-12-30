"""➕️ Adds the crates of stack-members.txt to their workspace manifest: every row `<workspace manifest><tab><crate folder>` whose crate exists in the tree and is not a member yet. Prints each manifest it changed. Usage: python3 add-members.py <tree>"""
import os, re, sys

tree, rows = sys.argv[1], os.path.join(os.path.dirname(os.path.abspath(__file__)), "stack-members.txt")
changed = []
for row in filter(None, map(str.strip, open(rows, encoding="utf-8"))):
    manifest, crate = row.split("\t")
    path = os.path.join(tree, manifest)
    text = open(path, encoding="utf-8").read()
    listed = re.search(r"^members = \[\n(.*?)^\]", text, re.S | re.M)
    if not os.path.isfile(os.path.join(tree, crate, "Cargo.toml")) or f'"{crate}"' in listed.group(1):
        continue
    entries = listed.group(1).splitlines(keepends=True) + [f'    "{crate}",\n']
    at = next((place for place, entry in enumerate(entries[:-1]) if entry > entries[-1]), len(entries) - 1)
    entries.insert(at, entries.pop())
    open(path, "w", encoding="utf-8").write(text[: listed.start(1)] + "".join(entries) + text[listed.end(1) :])
    if manifest not in changed:
        changed.append(manifest)
print("\n".join(changed))
