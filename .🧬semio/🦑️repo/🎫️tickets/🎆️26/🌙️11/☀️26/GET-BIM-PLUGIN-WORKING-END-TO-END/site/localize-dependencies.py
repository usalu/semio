""" 🔗️ Makes the dependency links of a site copy independent of live installations, which delete the generation other copies link to.
Run once after source.sh and rest.sh, while live holds a current installation: python3 -I localize-dependencies.py <copy>/src """
import collections, os, subprocess, sys

copy = os.path.realpath(sys.argv[1]) + "/"
live = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), *[".."] * 8)) + "/"


def clone(path, source):
    real = os.path.realpath(source)
    os.unlink(path)
    subprocess.run(["cp", "-Rc", real, path], check=True)
    os.chmod(path, 0o755)
    for base, folders, names in os.walk(path):
        for name in folders + names:
            link = os.path.join(base, name)
            if not os.path.islink(link):
                continue
            target = os.readlink(link)
            full = os.path.normpath(target if target.startswith("/") else os.path.join(real, os.path.relpath(base, path), target))
            tail = full.split("/.cache/b/d/m/j/")[-1].split("/", 1)[-1] if "/.cache/b/d/m/j/" in full else ""
            if tail.startswith("node_modules/"):
                os.chmod(base, 0o755)
                os.unlink(link)
                os.symlink(os.path.relpath(copy + tail, base), link)


counts = collections.Counter()
root = copy + "node_modules"
if os.path.islink(root):
    clone(root, live + "node_modules")
    counts["root cloned"] += 1
for base, folders, names in os.walk(copy):
    if "node_modules" in folders + names and base != copy.rstrip("/"):
        path = os.path.join(base, "node_modules")
        if os.path.islink(path) and not os.path.exists(path) and os.path.isdir(live + path[len(copy):]):
            clone(path, live + path[len(copy):])
            counts["package cloned"] += 1
for base, folders, names in os.walk(copy):
    for name in folders + names:
        link = os.path.join(base, name)
        if "/node_modules" not in link or not os.path.islink(link):
            continue
        target = os.readlink(link)
        if not target.startswith(live) or target.startswith(live + ".cache/"):
            continue
        destination = copy + target[len(live):]
        if not os.path.exists(destination):
            counts["missing in copy: " + target[len(live):]] += 1
            continue
        mode = os.stat(base).st_mode
        os.chmod(base, mode | 0o200)
        os.unlink(link)
        os.symlink(destination, link)
        os.chmod(base, mode)
        counts["repointed"] += 1
for what, count in sorted(counts.items()):
    print("[dependencies]", count, what)
