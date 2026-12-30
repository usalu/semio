"""🧩️ Completes a frozen build copy: workspace `node_modules` links and the dependency stores they name, every link pointing inside the copy."""
import ctypes, os, sys

SOURCE = "/Users/ueli/Documents/semio"
STORES = os.path.join(".cache", "b", "d", "m", "j")
libc = ctypes.CDLL("/usr/lib/libSystem.B.dylib", use_errno=True)


def clone(source, target):
    if libc.clonefile(source.encode(), target.encode(), 1) != 0:
        raise OSError(ctypes.get_errno(), "clonefile failed", source)


def relink(path, target):
    link = os.readlink(path)
    if not link.startswith(SOURCE + "/"):
        return 0
    parent = os.path.dirname(path)
    mode = os.stat(parent).st_mode
    os.chmod(parent, mode | 0o200)
    os.unlink(path)
    os.symlink(target + link[len(SOURCE):], path)
    os.chmod(parent, mode)
    return 1


def links_under(folder):
    for base, directories, files in os.walk(folder):
        for name in directories + files:
            path = os.path.join(base, name)
            if os.path.islink(path):
                yield path


def main(target):
    target = target.rstrip("/")
    workspaces = []
    for base, directories, files in os.walk(SOURCE):
        for name in directories + files:
            path = os.path.join(base, name)
            if name == "node_modules" and os.path.islink(path):
                workspaces.append(path[len(SOURCE) + 1:])
        directories[:] = [name for name in directories if name not in {".git", ".cache", "target", "node_modules", "🎫️tickets", "🗑️generated"}]
    stores = sorted({os.readlink(os.path.join(SOURCE, relative)).split("/m/j/")[1].split("/")[0] for relative in workspaces})
    os.makedirs(os.path.join(target, STORES), exist_ok=True)
    for store in stores:
        destination = os.path.join(target, STORES, store)
        if not os.path.exists(destination):
            clone(os.path.join(SOURCE, STORES, store), destination)
    created = 0
    for relative in workspaces:
        path = os.path.join(target, relative)
        if os.path.lexists(path) or not os.path.isdir(os.path.dirname(path)):
            continue
        link = os.readlink(os.path.join(SOURCE, relative))
        os.symlink(target + link[len(SOURCE):] if link.startswith(SOURCE + "/") else link, path)
        created += 1
    rewritten = sum(relink(path, target) for folder in [os.path.join(target, STORES), os.path.join(target, "node_modules")] for path in list(links_under(folder)))
    live = [path for folder in [os.path.join(target, STORES), os.path.join(target, "node_modules")] for path in links_under(folder) if os.readlink(path).startswith(SOURCE + "/")]
    print(f"{created} workspace links, {len(stores)} stores, {rewritten} links rewritten, {len(live)} left pointing into the source")


if __name__ == "__main__":
    main(sys.argv[1])
