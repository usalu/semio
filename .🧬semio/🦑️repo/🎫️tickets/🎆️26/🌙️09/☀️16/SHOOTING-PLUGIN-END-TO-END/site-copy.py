#!/usr/bin/env python3
"""🧬️ Makes or refreshes the build copy of the static Shooting site with APFS clones, so edits and half-arrived files of other machines cannot stop a running build. A file edited in the copy is replaced again; the patch scripts reapply theirs. Files the copy holds and live lost stay. Usage (repo root): python3 -I <this file> [copy] [--only=<repo-relative path>]..."""
import ctypes, json, os, shutil, sys

live = os.path.abspath(os.environ.get("SEMIO_SITE_SOURCE_ROOT", os.getcwd()))
only = [word.split("=", 1)[1] for word in sys.argv[1:] if word.startswith("--only=")]
words = [word for word in sys.argv[1:] if not word.startswith("--")]
copy = os.path.abspath(words[0] if words else os.path.expanduser("~/.rb/shooting"))
dependencies = os.path.join(live, ".cache/b/d/m/j")
skipped = {".git", ".cache", ".nx", ".venv", ".claude", "🗑️generated", ".🧬semio", ".attempts", ".boot-recovery-guards", "--help"}
clonefile = getattr(ctypes.CDLL(None, use_errno=True), "clonefile", None)
state_path = os.path.join(copy, ".site-copy.json")
state = json.load(open(state_path)) if os.path.exists(state_path) else {}
counts = {"cloned": 0, "linked": 0, "kept": 0, "repaired": 0, "vanished": 0}
used = set()


def relink(target):
    if target.startswith(dependencies + os.sep):
        used.add(target[len(dependencies) + 1:].split(os.sep)[0])
    for origin, moved in ((dependencies, os.path.join(copy, ".deps")), (live, copy)):
        if target == origin or target.startswith(origin + os.sep):
            return moved + target[len(origin):]
    return target


def place(source, destination, key):
    try:
        info = os.lstat(source)
        stamp = [info.st_mtime_ns, info.st_size]
        if state.get(key) == stamp and os.path.lexists(destination):
            held, link = os.lstat(destination), os.path.islink(source)
            if link or [held.st_mtime_ns, held.st_size] == stamp:
                counts["kept"] += 1
                if link:
                    relink(os.readlink(source))
                return
            counts["repaired"] += 1
        if os.path.lexists(destination):
            os.remove(destination)
        if os.path.islink(source):
            os.symlink(relink(os.readlink(source)), destination)
            counts["linked"] += 1
        else:
            if clonefile is None or clonefile(os.fsencode(source), os.fsencode(destination), 0) != 0:
                shutil.copy2(source, destination)
            counts["cloned"] += 1
        state[key] = stamp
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
        if (top and entry.name in skipped) or (not whole and entry.name == "🗑️generated"):
            continue
        target, child = os.path.join(destination, entry.name), f"{key}/{entry.name}" if key else entry.name
        if entry.is_dir(follow_symlinks=False):
            if entry.name == "target" and any(os.path.exists(os.path.join(entry.path, mark)) for mark in ("CACHEDIR.TAG", ".rustc_info.json")):
                continue
            if entry.name == "node_modules" and not whole:
                continue
            walk(entry.path, target, child, whole=whole)
        else:
            place(entry.path, target, child)


if only:
    for key in only:
        if not key or os.path.isabs(key) or ".." in key.replace("\\", "/").split("/"):
            sys.exit(f"Expected a workspace-relative source path: {key}")
        source, destination = os.path.join(live, key), os.path.join(copy, key)
        if os.path.isdir(source) and not os.path.islink(source):
            walk(source, destination, key)
        elif os.path.lexists(source):
            os.makedirs(os.path.dirname(destination), exist_ok=True)
            place(source, destination, key)
        else:
            sys.exit(f"Source path is missing: {key}")
else:
    walk(live, copy, "", top=True)
    config = ".🧬semio/🦑️repo/📋️config.toml"
    os.makedirs(os.path.join(copy, os.path.dirname(config)), exist_ok=True)
    place(os.path.join(live, config), os.path.join(copy, config), config)
done = set()
while used - done:
    identity = (used - done).pop()
    done.add(identity)
    if not os.path.isdir(os.path.join(copy, ".deps", identity)):
        walk(os.path.join(dependencies, identity), os.path.join(copy, ".deps", identity), ".deps/" + identity, whole=True)
with open(state_path, "w") as handle:
    json.dump(state, handle)
print(json.dumps(counts), "dependency generations", len(done))
