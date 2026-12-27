"""🧊️ Clones the live sources with APFS clonefile, leaving out caches, git, dependencies, tickets and build outputs."""
import ctypes, os, shutil, sys, time

live, frozen = sys.argv[1], sys.argv[2]
clonefile = ctypes.CDLL(None, use_errno=True).clonefile
skip = {".cache", ".git", "node_modules", ".nx", "target", "🎫️tickets", "🗑️generated", ".venv", ".lake"}


def excluded(path, name):
    if name in {"🎫️tickets", "⚡️cache"}:
        return "/.🧬semio/" in path
    return name in skip and not (name == "target" and os.path.isfile(os.path.join(path, "Cargo.toml")))


def dirty(path):
    for entry in os.scandir(path):
        if entry.is_dir(follow_symlinks=False) and (excluded(entry.path, entry.name) or dirty(entry.path)):
            return True
    return False


def clone(source, target):
    if os.path.isdir(source) and not os.path.islink(source) and dirty(source):
        os.makedirs(target, exist_ok=True)
        for entry in os.scandir(source):
            if not (entry.is_dir() and excluded(entry.path, entry.name)):
                clone(entry.path, os.path.join(target, entry.name))
    elif clonefile(os.fsencode(source), os.fsencode(target), 1) != 0:
        error = ctypes.get_errno()
        if os.path.exists(source):
            raise OSError(error, os.strerror(error), source)


if os.path.exists(frozen):
    shutil.rmtree(frozen)
started = time.time()
clone(live, frozen)
with open(os.path.join(frozen, ".frozen"), "w") as stamp:
    stamp.write(time.strftime("%Y-%m-%d %H:%M:%S"))
print(f"frozen {live} -> {frozen} in {time.time() - started:.0f} s")
