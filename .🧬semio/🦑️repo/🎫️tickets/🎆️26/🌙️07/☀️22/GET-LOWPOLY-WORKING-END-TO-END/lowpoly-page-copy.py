"""🪞️ Makes the frozen Rust copy ~/.lp/src servable as a page: root manifests, node_modules whose workspace links point into the copy, and clones of the built browser files. Repeatable; writes nothing into the live tree."""
import ctypes
import os
import shutil
import subprocess
import sys
import time

LIVE = os.path.realpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../../../.."))
COPY = os.path.expanduser("~/.lp/src")
SOURCES = ("✏️s", "🧰️framework", "🌎️hub")
MANIFESTS = ("package.json", "bun.lock", "tsconfig.json", "bunfig.toml", "nx.json")
BUILT = ".cache/b/p/m"
TRANSIENT = {"vite", "tmp"}
SKIPPED = {"node_modules", "target", ".git", ".cache", "dist"}
clonefile = ctypes.CDLL(None, use_errno=True).clonefile
clonefile.argtypes = (ctypes.c_char_p, ctypes.c_char_p, ctypes.c_uint32)


def clone(source, target):
    remove(target)
    os.makedirs(os.path.dirname(target), exist_ok=True)
    if clonefile(os.fsencode(source), os.fsencode(target), 0) != 0:
        raise OSError(ctypes.get_errno(), f"clonefile {source} -> {target}")


def remove(path):
    if os.path.islink(path) or os.path.isfile(path):
        os.remove(path)
    elif os.path.isdir(path):
        for folder, _, _ in os.walk(path):
            writable(folder)
        shutil.rmtree(path)


def writable(folder):
    os.chmod(folder, os.stat(folder).st_mode | 0o200)


def redirected(link):
    goal = os.readlink(link)
    if not os.path.isabs(goal) or not goal.startswith(LIVE + os.sep):
        return None
    inside = goal[len(LIVE) + 1:]
    return os.path.join(COPY, inside) if inside.split(os.sep)[0] in SOURCES else None


def relink(modules):
    count = 0
    scopes = [modules] + [entry.path for entry in os.scandir(modules) if entry.name.startswith("@") and entry.is_dir(follow_symlinks=False)]
    for scope in scopes:
        writable(scope)
        for entry in os.scandir(scope):
            goal = entry.is_symlink() and redirected(entry.path)
            if goal:
                os.remove(entry.path)
                os.symlink(goal, entry.path)
                count += 1
    return count


def module_folders():
    yield "node_modules"
    for source in SOURCES:
        for folder, names, _ in os.walk(os.path.join(LIVE, source)):
            if "node_modules" in names:
                yield os.path.relpath(os.path.join(folder, "node_modules"), LIVE)
            names[:] = [name for name in names if name not in SKIPPED]


def main():
    started = time.monotonic()
    if not os.path.isdir(os.path.join(COPY, "🧰️framework")):
        sys.exit(f"no frozen copy at {COPY}; run a check-full or wasm build through lowpoly-native.sh first")
    for name in MANIFESTS:
        if os.path.isfile(os.path.join(LIVE, name)):
            clone(os.path.join(LIVE, name), os.path.join(COPY, name))
    links = 0
    for relative in module_folders():
        source, target = os.path.join(LIVE, relative), os.path.join(COPY, relative)
        if not os.path.isdir(source) or not os.path.isdir(os.path.dirname(target)):
            continue
        clone(os.path.realpath(source), target)
        links += relink(target)
    built = os.path.join(LIVE, BUILT)
    for name in os.listdir(built) if os.path.isdir(built) else []:
        if name in TRANSIENT:
            continue
        target = os.path.join(COPY, BUILT, name)
        remove(target)
        os.makedirs(os.path.dirname(target), exist_ok=True)
        subprocess.run(["cp", "-cRp", os.path.join(built, name), target], check=True)
    print(f"page copy ready at {COPY}: {links} workspace links into the copy, {time.monotonic() - started:.1f} s")


if __name__ == "__main__":
    main()
