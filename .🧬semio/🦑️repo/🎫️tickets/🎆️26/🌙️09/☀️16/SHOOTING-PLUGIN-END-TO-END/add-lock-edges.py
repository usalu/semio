"""🔗️ Adds dependency edges of one crate to every Cargo.lock that contains it. Usage: add-lock-edges.py <crate> <dependency>… [--apply]"""
import os, re, sys

root = os.path.abspath(os.path.join(os.path.dirname(__file__), *[".."] * 7))
crate, *edges = [word for word in sys.argv[1:] if not word.startswith("--")]
locks = []
for folder, folders, files in os.walk(root):
    folders[:] = [name for name in folders if name not in (".git", ".cache", "target", "node_modules", ".🧬semio")]
    if "Cargo.lock" in files:
        locks.append(os.path.join(folder, "Cargo.lock"))
changed = lacking = 0
for lock in locks:
    text = open(lock, encoding="utf8").read()
    entry = re.search(rf'\[\[package\]\]\nname = "{re.escape(crate)}"\n(?:[^\n\[]+\n)*?dependencies = \[\n(.*?)\]', text, re.S)
    if not entry:
        continue
    absent = [edge for edge in edges if f'name = "{edge}"\n' not in text]
    if absent:
        lacking += 1
        print("NOT LOCKED", os.path.relpath(lock, root), *absent)
        continue
    rows = entry.group(1).splitlines()
    wanted = sorted(set(rows) | {f' "{edge}",' for edge in edges})
    if wanted != rows:
        changed += 1
        if "--apply" in sys.argv:
            open(lock, "w", encoding="utf8").write(text[: entry.start(1)] + "\n".join(wanted) + "\n" + text[entry.end(1):])
print(f"{changed} lock files need the edges, {lacking} lack a crate" + (", written" if "--apply" in sys.argv else ""))
