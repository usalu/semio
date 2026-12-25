#!/usr/bin/env python3
"""🧬️ Makes or refreshes the frozen build copy of the live tree with APFS clones, so that arriving changes of other machines do not reach a running build. Only changed files are cloned again. Usage (repo root): python3 clone.py <copy> [<path prefix to refresh>…]; without prefixes everything is refreshed."""
import ctypes, fcntl, json, os, shutil, sys

live, copy = os.getcwd(), os.path.abspath(os.path.expanduser(sys.argv[1]))
prefixes = [prefix.rstrip("/") for prefix in sys.argv[2:]]
home = os.path.expanduser("~/.g")
if __name__ != "__main__" or not copy.startswith(home + os.sep) or not os.path.isdir(os.path.join(live, ".🧬semio")) or any(os.path.isabs(prefix) or ".." in prefix.split("/") for prefix in prefixes):
    sys.exit(f"clone.py: refuses to write {copy}; the copy lies in {home}, the call runs in the repository root and prefixes are relative to it")
dependencies = os.path.join(live, ".cache/b/d/m/j")
skipped = {".git", ".cache", ".nx", ".venv", ".claude", "node_modules", "🗑️generated", ".🧬semio", ".attempts", ".boot-recovery-guards", "test-results"}
libc = ctypes.CDLL(None, use_errno=True)
os.makedirs(copy, exist_ok=True)
turn = open(copy + ".lock", "w")
fcntl.flock(turn, fcntl.LOCK_EX)
record = os.path.join(copy, ".copy.json")
manifest = json.load(open(record)) if os.path.exists(record) else {}
counts, used, seen = {"cloned": 0, "kept": 0, "vanished": 0, "removed": 0}, set(), set()


def relink(target):
    if target.startswith(dependencies + os.sep):
        used.add(target[len(dependencies) + 1:].split(os.sep)[0])
    for origin, moved in ((dependencies, os.path.join(copy, ".deps")), (live, copy)):
        if target == origin or target.startswith(origin + os.sep):
            return moved + target[len(origin):]
    return target


def place(source, destination, key):
    seen.add(key)
    try:
        state = os.lstat(source)
        stamp = [state.st_mtime_ns, state.st_size]
        if manifest.get(key) == stamp and os.path.lexists(destination):
            counts["kept"] += 1
            if os.path.islink(source):
                relink(os.readlink(source))
            return
        if os.path.lexists(destination):
            os.remove(destination)
        if os.path.islink(source):
            os.symlink(relink(os.readlink(source)), destination)
        elif libc.clonefile(os.fsencode(source), os.fsencode(destination), 0) != 0:
            shutil.copy2(source, destination)
        counts["cloned"] += 1
        manifest[key] = stamp
    except FileNotFoundError:
        counts["vanished"] += 1


def walk(source, destination, key, top=False, whole=False):
    os.makedirs(destination, exist_ok=True)
    os.chmod(destination, 0o755)
    try:
        entries = list(os.scandir(source))
    except FileNotFoundError:
        return
    for entry in entries:
        name = entry.name
        if (top and name in skipped) or name == "🗑️generated" or name == ".DS_Store":
            continue
        child, target = f"{key}/{name}" if key else name, os.path.join(destination, name)
        if entry.is_dir(follow_symlinks=False):
            if name == "target" and any(os.path.exists(os.path.join(entry.path, mark)) for mark in ("CACHEDIR.TAG", ".rustc_info.json")) or name == "node_modules" and not whole:
                continue
            walk(entry.path, target, child, whole=whole)
        else:
            place(entry.path, target, child)


if prefixes:
    for prefix in prefixes:
        source = os.path.join(live, prefix)
        os.makedirs(os.path.dirname(os.path.join(copy, prefix)), exist_ok=True)
        walk(source, os.path.join(copy, prefix), prefix) if os.path.isdir(source) else place(source, os.path.join(copy, prefix), prefix)
else:
    walk(live, copy, "", top=True)
    place(os.path.join(live, "node_modules"), os.path.join(copy, "node_modules"), "node_modules")
for key in [key for key in manifest if not key.startswith((".deps/", "node_modules", ".🧬semio/")) and key not in seen]:
    if (not prefixes or key.startswith(tuple(prefix + "/" for prefix in prefixes))) and not os.path.lexists(os.path.join(live, key)):
        if os.path.lexists(os.path.join(copy, key)):
            os.remove(os.path.join(copy, key))
        del manifest[key]
        counts["removed"] += 1
pending = set(used)
done = set()
while pending:
    identity = pending.pop()
    done.add(identity)
    if not os.path.isdir(os.path.join(copy, ".deps", identity)):
        known = set(used)
        walk(os.path.join(dependencies, identity), os.path.join(copy, ".deps", identity), ".deps/" + identity, whole=True)
        pending |= used - known - done
config = ".🧬semio/🦑️repo/📋️config.toml"
os.makedirs(os.path.dirname(os.path.join(copy, config)), exist_ok=True)
place(os.path.join(live, config), os.path.join(copy, config), config)
with open(record + ".new", "w") as handle:
    json.dump(manifest, handle)
os.replace(record + ".new", record)
print(json.dumps(counts), "dependency trees", len(used))
