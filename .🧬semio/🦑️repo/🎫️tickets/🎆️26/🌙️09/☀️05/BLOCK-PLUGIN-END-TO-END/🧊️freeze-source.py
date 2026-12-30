"""🧊️ Clones the current source state into a plain build copy outside the replicated folder (APFS clonefile, no git)."""
import ctypes, hashlib, os, sys, time

SOURCE = "/Users/ueli/Documents/semio"
libc = ctypes.CDLL("/usr/lib/libSystem.B.dylib", use_errno=True)
SKIP = {".git", ".cache", "node_modules", "🗑️generated", "🎫️tickets", "__pycache__", ".DS_Store"}
CACHES = ["p", "t", "r", "g", "c", "l"]
HASHED = (".rs", ".toml", ".lock", ".ts", ".tsx", ".mts", ".mjs", ".js", ".jsx", ".json", ".css", ".wit", ".py", ".semio")


def clone(source, target):
    if libc.clonefile(source.encode(), target.encode(), 0) != 0:
        raise OSError(ctypes.get_errno(), "clonefile failed", source)


def walk(source, target, rows, modules):
    os.makedirs(target, exist_ok=True)
    for entry in os.scandir(source):
        destination = os.path.join(target, entry.name)
        if entry.name == "node_modules" and entry.is_dir(follow_symlinks=False):
            modules.append((entry.path, destination))
        elif entry.name in SKIP:
            continue
        elif entry.is_symlink():
            link = os.readlink(entry.path)
            os.symlink(link.replace(SOURCE, rows.root) if link.startswith(SOURCE) else link, destination)
        elif entry.is_dir():
            if not os.path.exists(os.path.join(entry.path, "CACHEDIR.TAG")):
                walk(entry.path, destination, rows, modules)
        elif entry.is_file():
            clone(entry.path, destination)
            if entry.name.endswith(HASHED):
                with open(destination, "rb") as file:
                    rows.append(hashlib.sha256(file.read()).hexdigest() + "  " + os.path.relpath(destination, rows.root))


class Rows(list):
    def __init__(self, root):
        super().__init__()
        self.root = root


def main(target, hashes):
    if os.path.exists(target):
        raise SystemExit(f"{target} already exists")
    started = time.strftime("%Y-%m-%dT%H:%M:%S%z")
    rows, modules = Rows(target), []
    walk(SOURCE, target, rows, modules)
    for source, destination in modules:
        clone(source, destination)
    for name in CACHES:
        source = os.path.join(SOURCE, ".cache", "b", name)
        if os.path.isdir(source):
            os.makedirs(os.path.join(target, ".cache", "b"), exist_ok=True)
            try:
                clone(source, os.path.join(target, ".cache", "b", name))
            except OSError as error:
                print(f"cache {name}: {error}")
    relinked = 0
    for _, destination in modules:
        for folder, directories, files in os.walk(destination):
            for name in directories + files:
                path = os.path.join(folder, name)
                if os.path.islink(path) and os.readlink(path).startswith(SOURCE + "/"):
                    link = os.readlink(path).replace(SOURCE, target)
                    os.unlink(path)
                    os.symlink(link, path)
                    relinked += 1
    with open(hashes, "w") as file:
        file.write(f"# source {SOURCE} frozen into {target} at {started}\n" + "\n".join(sorted(rows, key=lambda row: row[66:])) + "\n")
    print(f"frozen at {started}: {len(rows)} hashed sources, {len(modules)} node_modules cloned, {relinked} links rewritten")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
