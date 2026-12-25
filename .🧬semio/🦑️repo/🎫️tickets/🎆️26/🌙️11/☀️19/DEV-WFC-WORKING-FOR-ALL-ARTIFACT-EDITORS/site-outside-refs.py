"""🔭️ Lists what a live folder copied into another checkout needs outside itself that is missing there or differs: path and include targets,
manifest dependencies and `use` of workspace crates. Usage: site-outside-refs.py <live> <checkout> <folder>"""
import os
import re
import sys

live, copy, folder = sys.argv[1:]
top = os.path.join(live, folder)
reference = re.compile(r'(?:include(?:_str|_bytes)?!\s*\(\s*|#\[path\s*=\s*|path\s*=\s*)"([^"]+)"')
crate = re.compile(r"\b(semio_[a-z0-9_]+)\b")
names, used, found = {}, set(), set()
for root, folders, files in os.walk(copy):
    folders[:] = [f for f in folders if f not in {".cache", "node_modules", "target", ".git"} and not os.path.islink(os.path.join(root, f))]
    if "Cargo.toml" in files:
        match = re.search(r'^name\s*=\s*"([^"]+)"', open(os.path.join(root, "Cargo.toml"), encoding="utf-8").read(), re.M)
        if match:
            names[match[1].replace("-", "_")] = root
for root, _, files in os.walk(top):
    for name in files:
        if not name.endswith((".rs", "Cargo.toml")):
            continue
        text = open(os.path.join(root, name), encoding="utf-8").read()
        for target in reference.findall(text):
            path = os.path.normpath(os.path.join(root, target))
            if not path.startswith(top + os.sep):
                found.add(os.path.relpath(path, live))
        if name.endswith(".rs") and "/🧪️tests" not in root:
            used.update(crate.findall(text))
for path in sorted(found):
    there, here = os.path.join(live, path), os.path.join(copy, path)
    if not os.path.exists(here):
        print("missing", path)
    elif os.path.isfile(there) and open(there, "rb").read() != open(here, "rb").read():
        print("differs", path)
for name in sorted(used):
    if name in names:
        relative = os.path.relpath(names[name], copy)
        own = os.path.join(relative, "Cargo.toml")
        if not relative.startswith(folder) and open(os.path.join(live, own), "rb").read() != open(os.path.join(copy, own), "rb").read():
            print("manifest differs", own)
print(f"{len(found)} outside paths, {len(used)} crate names seen")
