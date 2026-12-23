"""🔁️ Moves the three mount snapshots from /private/tmp/r5-base onto the sources `next-sync-2026-12-23.md` names.

Usage: rebase.py <checkout>. Writes /private/tmp/r5-newbase and merges r5-colour, r5-geometry and r5 in place; prints every conflict.
"""
import ctypes, filecmp, os, shutil, subprocess, sys

LIVE = os.path.abspath(sys.argv[1])
OLD, NEW = "/private/tmp/r5-base", "/private/tmp/r5-newbase"
SNAPSHOTS = ["/private/tmp/r5-colour", "/private/tmp/r5-geometry", "/private/tmp/r5"]
F = "🧰️framework/🔨️modules"
OS = "🧰️framework/🛍️products/💻️os/🔨️modules"
P = f"{OS}/🔌️plugin"
I = f"{P}/🧵️instance"
E = f"{OS}/📺️renderer/🧑‍🎨engine/🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu"
SCOPE = [
    "✏️s/🔌️plugins/🖨️raster",
    f"{F}/🗺️surface/🎨️paint",
    f"{F}/🔲️pixels/📤️png-encoding-core",
    f"{F}/🔲️pixels/📦️packages",
    f"{F}/🔲️pixels/🎞️codecs/📦️packages",
    f"{E}/🖌️paint2d",
    f"{E}/🧩️engine-surface-attach/🖌️paint-editor-and-composite",
    f"{I}/🏪️stores",
    f"{I}/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit",
    f"{I}/🧷️command-routes/📥️staging/🧊️reserved-routes",
    f"{I}/🔌️plugin-app-impl",
    f"{P}/⏪️time-travel/🧵️instance/🔄️reprojection-turns-and-base-watch",
    f"{P}/📜️declaration/🧩️app/🎛️artifact-app-trait",
    f"{P}/📜️declaration/🪟️surface/✏️artifact-editor-trait",
    f"{P}/📜️declaration/🪟️surface/🖊️editor-app",
]
SKIP = {"node_modules", "🗑️generated", "target", ".cache", "__pycache__"}


def files(root, scope):
    top = f"{root}/{scope}"
    for folder, folders, names in os.walk(top):
        folders[:] = [n for n in folders if n not in SKIP]
        for name in names:
            yield os.path.relpath(f"{folder}/{name}", root)


def same(a, b):
    if not os.path.exists(a) or not os.path.exists(b):
        return os.path.exists(a) == os.path.exists(b)
    return filecmp.cmp(a, b, shallow=False)


def put(source, target):
    if not os.path.exists(source):
        if os.path.exists(target):
            os.remove(target)
        return
    os.makedirs(os.path.dirname(target), exist_ok=True)
    shutil.copyfile(source, target)


changed = sorted({path for scope in SCOPE for root in (LIVE, OLD) for path in files(root, scope) if not same(f"{OLD}/{path}", f"{LIVE}/{path}")})
assert not os.path.exists(NEW), "r5-newbase exists"
assert ctypes.CDLL(None, use_errno=True).clonefile(OLD.encode(), NEW.encode(), 1) == 0, os.strerror(ctypes.get_errno())
for path in changed:
    put(f"{LIVE}/{path}", f"{NEW}/{path}")
print("changed in scope:", len(changed))
for snapshot in SNAPSHOTS:
    merged = conflicts = 0
    for path in changed:
        base, ours, theirs = f"{OLD}/{path}", f"{snapshot}/{path}", f"{NEW}/{path}"
        if same(ours, base):
            put(theirs, ours)
        elif not same(theirs, base) and not same(ours, theirs):
            if not all(map(os.path.exists, (base, ours, theirs))):
                print("CONFLICT (added or removed on both sides)", snapshot, path)
                conflicts += 1
                continue
            result = subprocess.run(["git", "merge-file", "-p", "--diff3", ours, base, theirs], capture_output=True)
            assert result.returncode >= 0 and result.returncode < 128, path
            with open(ours, "wb") as out:
                out.write(result.stdout)
            merged += 1
            if result.returncode:
                print("CONFLICT", result.returncode, snapshot, path)
                conflicts += 1
    print(snapshot, "merged", merged, "conflicts", conflicts)
