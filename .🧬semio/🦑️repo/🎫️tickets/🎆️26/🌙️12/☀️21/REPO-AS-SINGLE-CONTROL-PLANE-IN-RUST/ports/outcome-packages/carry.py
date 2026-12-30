"""🚚️ Carries the converted files from one copy of the tree to a newer one.
Usage: python3 -I carry.py pack <base.tgz> <outside-base folder> <copy> <changes folder>   keeps every changed file twice: `base/` and `mine/`
       python3 -I carry.py merge <changes folder> <new copy>   writes them there, three-way where both sides changed; conflicts are listed and left out"""
import os, pathlib, shutil, subprocess, sys, tarfile

HOME = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
SKIPPED = {"node_modules", "target", ".venv", "🗑️generated"}


def files(root):
    for folder, folders, names in os.walk(root):
        folders[:] = [name for name in folders if name not in SKIPPED]
        for name in names:
            if not name.startswith("._") and not os.path.islink(os.path.join(folder, name)):
                yield os.path.relpath(os.path.join(folder, name), root)


def put(target, data):
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(data)


def pack(packed, outside, copy, changes):
    changes.mkdir()
    seen, count = set(), {"changed": 0, "new": 0, "removed": 0}
    with tarfile.open(packed, "r|gz") as archive:
        for entry in archive:
            parts = entry.name.split("/")
            if not entry.isfile() or not entry.name.startswith(HOME) or set(parts) & SKIPPED or parts[-1].startswith("._"):
                continue
            seen.add(entry.name)
            data, mine = archive.extractfile(entry).read(), copy / entry.name
            if mine.is_file() and mine.read_bytes() == data:
                continue
            put(changes / "base" / entry.name, data)
            if mine.is_file():
                put(changes / "mine" / entry.name, mine.read_bytes())
            count["changed" if mine.is_file() else "removed"] += 1
    for name in files(copy / HOME):
        if HOME + name not in seen:
            put(changes / "mine" / (HOME + name), (copy / HOME / name).read_bytes())
            count["new"] += 1
    for name in files(outside):
        put(changes / "base" / name, (outside / name).read_bytes())
        put(changes / "mine" / name, (copy / name).read_bytes())
        count["changed"] += 1
    print(count)


def merge(changes, copy):
    count, conflicts = {"taken": 0, "merged": 0, "removed": 0, "same": 0}, []
    for name in sorted({*files(changes / "base"), *files(changes / "mine")}):
        base, mine, live = changes / "base" / name, changes / "mine" / name, copy / name
        before, after, now = (path.read_bytes() if path.is_file() else None for path in (base, mine, live))
        if now == after:
            count["same"] += 1
        elif now == before:
            live.unlink() if after is None else put(live, after)
            count["removed" if after is None else "taken"] += 1
        elif None in (before, after, now):
            conflicts.append(f"{name}: base {before is not None}, mine {after is not None}, now {now is not None}")
        else:
            done = subprocess.run(["git", "merge-file", "-p", "--diff3", "-L", "now", "-L", "base", "-L", "mine", live, base, mine], capture_output=True)
            if done.returncode == 0:
                put(live, done.stdout)
                count["merged"] += 1
            else:
                put(changes / "conflicts" / name, done.stdout)
                conflicts.append(f"{name}: {done.returncode} conflicts")
    print(count, *conflicts, sep="\n")
    return 1 if conflicts else 0


if __name__ == "__main__":
    paths = [pathlib.Path(word).resolve() for word in sys.argv[2:]]
    sys.exit(pack(*paths) if sys.argv[1] == "pack" else merge(*paths))
