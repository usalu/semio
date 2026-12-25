#!/bin/zsh
# 🔁️ Brings the serving copy `serve2` up to date: the wfc plugin and the site's web pieces from the live tree, the rest from the test copy `tree2`. Nothing is deleted.
# Usage: site-sync.sh [--dry-run] [--web <path relative to the checkout>]…
# The wfc plugin from live, by content, without Cargo.lock files: live is the truth, `tree2` is synced editor by editor by the test runs.
# Other Rust from `tree2`, by content: every *.rs, *.toml and *.wit, and a Cargo.lock that `tree2` changed since it was
# last taken (site-release.sh may repair a lock of the copy). Other files only where `tree2` changed them since `serve-sync.sh` took them.
# Never taken: the trimmed hub workspace (`🌎️hub/Cargo.toml`, `Cargo.lock`) and wfc3d's scene file (the copy's older 3D framework has no `color`).
# Web pieces and named framework repairs from live: the entries of `web` below; other files are only listed.
export LC_ALL=en_US.UTF-8
python3 -I - "$HOME/.cache/semio-wfc" /Users/ueli/Documents/semio "$@" <<'PY'
import ctypes, hashlib, json, os, sys
base, live, *options = sys.argv[1:]
source, copy = f"{base}/tree2", f"{base}/serve2"
dry, extra, rest = False, [], iter(options)
for option in rest:
    if option == "--dry-run": dry = True
    elif option == "--web": extra.append(next(rest))
    else: sys.exit("usage: site-sync.sh [--dry-run] [--web <path>]…")
if not os.path.isdir(source) or not os.path.isdir(copy) or os.path.realpath(copy) != copy:
    sys.exit(f"refused: {source} or {copy} is missing or reached through a link")
os_ = "🧰️framework/🛍️products/💻️os/🔨️modules"
plugin = "✏️s/🔌️plugins/🀄️wfc/"
web = ["✏️s/🧑‍💻dev/🎭️variants/🀄️wfc", f"{os_}/🧑‍💻dev/🌐️site", f"{os_}/🧑‍💻dev/⚙️engine", f"{os_}/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed",
       f"{os_}/🏪️store/👷️worker/📁️folder", f"{os_}/📺️renderer/🧑‍🎨engine/🧱️elements/🗃️browser-documents"] + extra
# Half-published in `tree2`: its tiled map calls functions that only the live folder has.
web.append("🧰️framework/🔨️modules/🗺️surface/🗺️tiled-map")
web += ["🧰️framework/🔨️modules/🗺️surface/🧪️tests/🧫️fixtures/✏️map-editing", "🧰️framework/🔨️modules/🗺️surface/🧪️tests/🧫️fixtures/📏️map-measures",
        f"{os_}/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧪️tests/🧫️fixtures/🧾️attribution"]
web.append(plugin.rstrip("/"))
# Repaired live on 24 December (no `world` facade on wasip2); `tree2` is older.
web.append(f"{os_}/♾️infinite/📦️packages/🦀️rust/🦀️.rs")
held = {"🌎️hub/Cargo.toml", "🌎️hub/Cargo.lock"}
scene = "🧊️preview/🧱️scene/🦀️.rs"
skip = {".cache", "target", "node_modules", ".git", "dist", "📤️dist"}

def files(root):
    if os.path.isfile(root):
        yield root
    for folder, folders, names in os.walk(root):
        folders[:] = [f for f in folders if f not in skip and not os.path.islink(os.path.join(folder, f))]
        for name in names:
            path = os.path.join(folder, name)
            if not os.path.islink(path):
                yield path

def read(path):
    with open(path, "rb") as handle:
        return handle.read()

def same(a, b):
    return os.path.isfile(b) and os.path.getsize(a) == os.path.getsize(b) and read(a) == read(b)

def load(path):
    return json.loads(read(path)) if os.path.isfile(path) else {}

taken, locks = load(f"{base}/serve2-sync.json"), load(f"{base}/serve2-site-locks.json")
if not taken:
    sys.exit("refused: serve2-sync.json is missing")
plan, kept, stamps = [], [], {}
for path in files(source):
    name = os.path.relpath(path, source)
    if name in held:
        state = os.lstat(path)
        if taken.get(name) not in (None, [state.st_size, state.st_mtime_ns]):
            kept.append(f"held back although tree2 changed it: {name}")
        continue
    if any(name == root or name.startswith(root + "/") for root in web):
        continue
    target = f"{copy}/{name}"
    if name.endswith("Cargo.lock"):
        digest = hashlib.sha256(read(path)).hexdigest()
        if locks.get(name) != digest and not same(path, target):
            plan.append((path, name, "tree2"))
        stamps[name] = digest
        continue
    rust = name.endswith((".rs", ".toml", ".wit"))
    state = os.lstat(path)
    if (rust or taken.get(name) != [state.st_size, state.st_mtime_ns]) and not same(path, target):
        plan.append((path, name, "tree2"))
for root in web:
    for path in files(f"{live}/{root}"):
        name = os.path.relpath(path, live)
        if name.startswith(plugin) and (name.endswith("Cargo.lock") or ("/🧊️3d/" in name and name.endswith(scene))):
            continue
        if not same(path, f"{copy}/{name}"):
            plan.append((path, name, "live"))
    for path in files(f"{copy}/{root}"):
        name = os.path.relpath(path, copy)
        if not os.path.exists(f"{live}/{name}"):
            kept.append(f"only in serve2, kept: {name}")

libc = ctypes.CDLL(None, use_errno=True)
for path, name, origin in plan:
    target = f"{copy}/{name}"
    parent = os.path.dirname(target)
    if not (os.path.realpath(parent) + "/").startswith(copy + "/") or os.path.islink(target):
        sys.exit(f"refused: {target} is reached through a link")
    print(("would copy " if dry else "copy ") + f"[{origin}] {name}")
    if dry:
        continue
    os.makedirs(parent, exist_ok=True)
    staged = f"{target}.sync-{os.getpid()}"
    if libc.clonefile(os.fsencode(path), os.fsencode(staged), 1) != 0:
        sys.exit(f"could not clone {name}: {os.strerror(ctypes.get_errno())}")
    os.replace(staged, target)
    if origin == "tree2":
        state = os.lstat(path)
        taken[name] = [state.st_size, state.st_mtime_ns]
for line in kept[:20]:
    print(line)
if not dry:
    with open(f"{base}/serve2-sync.json", "w", encoding="utf-8") as handle:
        json.dump(taken, handle, ensure_ascii=False)
    with open(f"{base}/serve2-site-locks.json", "w", encoding="utf-8") as handle:
        json.dump(stamps, handle, ensure_ascii=False)
print(f"{len(plan)} to copy, {len(kept)} notes" if dry else f"{len(plan)} copied, {len(kept)} notes")
PY
