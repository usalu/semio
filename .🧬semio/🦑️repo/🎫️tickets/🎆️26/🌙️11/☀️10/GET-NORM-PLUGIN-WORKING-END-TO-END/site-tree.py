"""🌳️ The clone step of site-tree.sh: plans (and unless --dry-run makes) the standalone site tree with its package folder and proves where its symlinks lead."""
import glob, json, os, shutil, subprocess, sys

here, flags = sys.argv[1], sys.argv[2:]
if [f for f in flags if f != "--dry-run"]:
    sys.exit("usage: site-tree.sh [--dry-run]")
dry = "--dry-run" in flags
home = os.path.expanduser("~")
live = os.path.realpath(os.environ.get("SITE_LIVE", os.path.join(home, "Documents/semio")))
frozen = os.path.realpath(os.environ.get("SITE_FROZEN", os.path.join(home, "norm-frozen")))
tree = os.path.abspath(os.environ.get("SITE_TREE", os.path.join(home, "norms-web")))
store = os.path.join(live, ".cache/b/d/m/j")
own = os.path.join(live, ".cache/b/d/m/norms-web")
site = os.path.join(live, "🏢️semio-tech/🎡️play")
tools = ("vite", "@vitejs/plugin-react", "@tailwindcss/vite", "tailwindcss", "react", "react-dom", "@bytecodealliance/preview2-shim", "vitest", "ajv", "typescript", "@bytecodealliance/jco", "pngjs")
growth_limit, free_floor = 1.5e9, 18e9
started_free = shutil.disk_usage(home).free

def inside(path, root):
    return path == root or path.startswith(root + os.sep)

def target_of(link):
    return os.path.normpath(os.path.join(os.path.dirname(link), os.readlink(link)))

def mapped(target):
    """🧭️ Where a link target of the live or frozen tree lives for the site tree, None for a target outside both."""
    if inside(target, own) or inside(target, tree):
        return target
    if inside(target, store):
        return os.path.join(own, os.path.relpath(target, store))
    for root in (frozen, live):
        if inside(target, root):
            return os.path.normpath(os.path.join(tree, os.path.relpath(target, root)))
    return None

def walk(root):
    """🚶️ Every file and link below root, links never followed."""
    for directory, names, files in os.walk(root):
        for name in list(names):
            path = os.path.join(directory, name)
            if os.path.islink(path):
                names.remove(name)
                yield path
        for name in files:
            yield os.path.join(directory, name)

def guard():
    """🛑️ Stops the copy before it eats the disk."""
    free = shutil.disk_usage(home).free
    if started_free - free > growth_limit or free < free_floor:
        sys.exit(f"stopped: {(started_free - free) / 1e9:.2f} GB grown, {free / 1e9:.2f} GB free")

def clone(source, destination):
    """🧬️ An APFS clone, refused when source and destination lie on different volumes (cp -c would silently write real copies)."""
    parent = os.path.dirname(destination)
    os.makedirs(parent, exist_ok=True)
    if os.lstat(source).st_dev != os.stat(parent).st_dev:
        sys.exit(f"refused: {source} and {parent} lie on different volumes")
    subprocess.run(["cp", "-c", "-R", "-P", source, destination], check=True)
    guard()

def relink(link, target):
    wanted = os.path.relpath(target, os.path.dirname(link))
    if os.path.islink(link):
        if os.readlink(link) == wanted:
            return
        os.remove(link)
    elif os.path.isdir(link):
        if not inside(link, tree) and not inside(link, own):
            sys.exit(f"refused: would remove {link}")
        shutil.rmtree(link)
    elif os.path.exists(link):
        os.remove(link)
    os.makedirs(os.path.dirname(link), exist_ok=True)
    os.symlink(wanted, link)

def package(name, start):
    directory = start
    while directory != os.sep:
        candidate = os.path.join(directory, "node_modules", name)
        if os.path.isfile(os.path.join(candidate, "package.json")):
            return os.path.realpath(candidate)
        directory = os.path.dirname(directory)

def closure():
    """📦️ The installed external packages the site build can import: the manifests of the play site, its tools and every workspace package they depend on."""
    workspaces = {}
    for pattern in json.load(open(os.path.join(live, "package.json")))["workspaces"]:
        for directory in glob.glob(os.path.join(live, pattern)):
            manifest = os.path.join(directory, "package.json")
            if os.path.exists(manifest):
                workspaces[json.load(open(manifest))["name"]] = directory
    manifest = json.load(open(os.path.join(site, "package.json")))
    todo = [(n, site) for k in ("dependencies", "devDependencies") for n in manifest.get(k, {})] + [(n, live) for n in tools]
    found, seen = set(), set()
    while todo:
        name, start = todo.pop()
        directory = workspaces.get(name) or package(name, start)
        if directory is None or directory in seen:
            continue
        seen.add(directory)
        if not inside(directory, live) or inside(directory, store):
            found.add(directory)
        manifest = json.load(open(os.path.join(directory, "package.json")))
        todo += [(n, directory) for k in ("dependencies", "peerDependencies", "optionalDependencies") for n in manifest.get(k, {})]
    foreign = [p for p in found if not inside(p, store)]
    if foreign:
        sys.exit(f"refused: packages outside the store: {foreign[:3]}")
    return sorted(found, key=len)

if subprocess.run(["cmp", "-s", os.path.join(live, "bun.lock"), os.path.join(frozen, "bun.lock")]).returncode:
    sys.exit("refused: bun.lock of the live tree differs from the frozen one")
packages = closure()
hashes = sorted({os.path.relpath(p, store).split(os.sep)[0] for p in packages})
size = sum(os.lstat(f).st_blocks * 512 for p in packages for f in walk(p))
print(f"packages: {len(packages)} from {len(hashes)} store folders, {size / 1e6:.0f} MB logical, cloned inside the store volume; {started_free / 1e9:.2f} GB free")
if dry:
    sys.exit(0)
guard()

if not os.path.isdir(tree):
    clone(frozen, tree)
elif open(os.path.join(tree, ".frozen-at"), "rb").read() != open(os.path.join(frozen, ".frozen-at"), "rb").read():
    sys.exit(f"refused: {tree} is not a clone of this frozen state")
for directory, names, files in os.walk(tree):
    for name in names + files:
        path = os.path.join(directory, name)
        original = os.path.join(frozen, os.path.relpath(path, tree))
        if os.path.islink(path) and os.path.islink(original):
            wanted = mapped(target_of(original))
            if wanted is not None:
                relink(path, wanted)

for source in packages:
    destination = os.path.join(own, os.path.relpath(source, store))
    if not os.path.exists(destination):
        clone(source, destination)
for digest in hashes:
    for path in walk(os.path.join(store, digest)):
        if os.path.islink(path):
            wanted = mapped(target_of(path))
            if wanted is not None and (inside(wanted, tree) or os.path.exists(wanted)):
                relink(os.path.join(own, os.path.relpath(path, store)), wanted)

skip = {".git", ".cache", "target", ".nx", "🗑️generated", ".🧬semio", "dist"}
for directory, names, files in os.walk(live):
    names[:] = [n for n in names if n not in skip]
    for name in names + files:
        entry = os.path.join(directory, name)
        if name == "node_modules" and os.path.islink(entry) and os.path.isdir(os.path.join(tree, os.path.relpath(directory, live))):
            wanted = mapped(target_of(entry))
            if wanted is not None and os.path.exists(wanted):
                relink(os.path.join(tree, os.path.relpath(entry, live)), wanted)
    if "node_modules" in names:
        names.remove("node_modules")

overlay = os.path.join(here, "site-overlay.patch")
applied = os.path.join(tree, ".out/site-overlay.applied")
if os.path.exists(overlay):
    for line in open(applied) if os.path.exists(applied) else []:
        if line.startswith("+++ b/"):
            name = line[6:].rstrip("\n").split("\t")[0]
            target, original = os.path.join(tree, name), os.path.join(frozen, name)
            if os.path.isfile(original):
                shutil.copyfile(original, target)
            elif os.path.isfile(target):
                os.remove(target)
    subprocess.run(["patch", "-p1", "--forward", "--no-backup-if-mismatch", "-d", tree, "-i", overlay], check=True)
    os.makedirs(os.path.dirname(applied), exist_ok=True)
    shutil.copyfile(overlay, applied)

leaks, dangling, links = [], 0, 0
for root in (tree, own):
    for path in walk(root):
        if not os.path.islink(path):
            continue
        links += 1
        real = os.path.realpath(path)
        if inside(real, frozen) or (inside(real, live) and not inside(real, own)):
            leaks.append(f"{path} -> {os.readlink(path)}")
        elif not os.path.exists(path):
            dangling += 1
free = shutil.disk_usage(home).free
print(f"done: {(started_free - free) / 1e9:.2f} GB growth, {free / 1e9:.2f} GB free, {links} links, {dangling} dangling")
if leaks:
    print("\n".join(leaks[:20]))
    sys.exit(f"refused: {len(leaks)} symlinks lead into the live or frozen tree; do not use {tree}")
print("proof: no symlink resolves into the frozen tree or into live outside the own package folder")
