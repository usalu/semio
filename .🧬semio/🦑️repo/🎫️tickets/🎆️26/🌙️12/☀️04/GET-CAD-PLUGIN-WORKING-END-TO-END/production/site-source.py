"""🧊️ Prepares the tree the public site is built from: a clone of the frozen sources, its own dependency links, and the named live files. Usage: site-source.py <live> <frozen> <site tree>"""
import json, os, shutil, subprocess, sys

live, frozen, tree = sys.argv[1:4]
UI = "🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite"
FROM_LIVE = ["🧰️framework/🔨️modules/🚥️boot-progress", UI + "/🚥️boot-progress"]

if not os.path.exists(os.path.join(tree, "package.json")):
    subprocess.run(["cp", "-cR", frozen, tree], check=True)
    print("cloned", tree)

store = os.path.realpath(os.path.join(live, "node_modules"))
modules = os.path.join(tree, "node_modules")
if os.path.islink(modules):
    os.unlink(modules)
elif os.path.isdir(modules):
    shutil.rmtree(modules)
os.makedirs(modules)
own = 0
for name in os.listdir(store):
    source = os.path.join(store, name)
    entries = [(name + "/" + inner, os.path.join(source, inner)) for inner in os.listdir(source)] if name.startswith("@") else [(name, source)]
    if name.startswith("@"):
        os.makedirs(os.path.join(modules, name))
    for relative, path in entries:
        target = os.readlink(path) if os.path.islink(path) else path
        if target.startswith(live + "/") and not target.startswith(live + "/.cache/"):
            target = tree + target[len(live):]
            own += 1
        os.symlink(target, os.path.join(modules, relative))
print("dependency links:", own, "to the site tree")
missing = [entry for scope in os.listdir(modules) if scope.startswith("@semio") for entry in os.listdir(os.path.join(modules, scope)) if not os.path.exists(os.path.join(modules, scope, entry))]
print("packages the tree lacks:", ", ".join(sorted(missing)) or "none")

named = 0
for path, folders, names in os.walk(tree):
    folders[:] = [name for name in folders if name not in (".cache", ".git", "node_modules", "target")]
    if "package.json" in names:
        try:
            name = json.load(open(os.path.join(path, "package.json"), encoding="utf8")).get("name") or ""
        except ValueError:
            continue
        link = os.path.join(modules, name)
        if name.startswith("@") and not os.path.lexists(link):
            os.makedirs(os.path.dirname(link), exist_ok=True)
            os.symlink(path, link)
            named += 1
print("further packages of the tree linked by name:", named)

for relative in FROM_LIVE:
    shutil.copytree(os.path.join(live, relative), os.path.join(tree, relative), dirs_exist_ok=True)
print("live files:", len(FROM_LIVE))

added = 0
for path, folders, _ in os.walk(live):
    folders[:] = [name for name in folders if name not in (".cache", ".git", "node_modules", ".nx", "target", "🗑️generated", ".venv") and not (name == "🎫️tickets" and "/.🧬semio" in path)]
    if "⚡️cache" in folders:
        source = os.path.join(path, "⚡️cache")
        target = tree + source[len(live):]
        if not os.path.exists(target) and any(name.endswith((".ts", ".json")) for _, _, names in os.walk(source) for name in names):
            shutil.copytree(source, target, ignore=shutil.ignore_patterns("node_modules", "target"))
            added += 1
print("source folders the clone had skipped:", added)
