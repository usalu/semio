"""🔗️ Gives the frozen tree the workspace packages its TypeScript tests import: relative links inside the frozen tree only, never into the live one. Run after every freeze."""
import json, os, re, sys
FROZEN = os.path.expanduser("~/norm-frozen")
wanted, found = set(), {}
for folder, folders, files in os.walk(os.path.join(FROZEN, "✏️s/🔌️plugins/📕️norm")):
    folders[:] = [name for name in folders if name not in ("node_modules", "target")]
    for name in files:
        if name.endswith((".ts", ".tsx", ".mjs")):
            with open(os.path.join(folder, name), encoding="utf-8", errors="replace") as source:
                wanted.update(re.findall(r"""["'](@semio-tech/[a-z0-9-]+)""", source.read()))
for top in ("🧰️framework", "✏️s", "🌎️hub"):
    for folder, folders, files in os.walk(os.path.join(FROZEN, top)):
        folders[:] = [name for name in folders if name not in ("node_modules", "target")]
        if "package.json" in files:
            try:
                name = json.load(open(os.path.join(folder, "package.json"), encoding="utf-8")).get("name")
            except ValueError:
                continue
            found[name] = folder
queue, done = sorted(wanted), set()
while queue:
    name = queue.pop()
    if name in done or name not in found:
        continue
    done.add(name)
    package = json.load(open(os.path.join(found[name], "package.json"), encoding="utf-8"))
    queue += [other for other in {**package.get("dependencies", {}), **package.get("devDependencies", {})} if other.startswith("@semio-tech/")]
    link = os.path.join(FROZEN, "node_modules", name)
    os.makedirs(os.path.dirname(link), exist_ok=True)
    if os.path.islink(link):
        os.remove(link)
    os.symlink(os.path.relpath(found[name], os.path.dirname(link)), link)
    assert os.path.realpath(link).startswith(os.path.realpath(FROZEN) + "/"), link
print("linked", len(done), "missing", sorted(name for name in wanted if name not in found))
