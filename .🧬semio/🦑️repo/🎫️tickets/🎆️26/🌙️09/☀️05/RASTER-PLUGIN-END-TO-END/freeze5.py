"""🖐️ Composes candidate 5 into `~/raster-integrated`: every file written in `~/.l/raster/second` after candidates 3 and 4
were put there, against live with those two landed. Reports a path that live changed after the tree was reset."""
import datetime, json, os, pathlib, shutil, tempfile
import land, tree

TREE = pathlib.Path.home() / ".l/raster/second"
OUT = pathlib.Path.home() / "raster-integrated"
RESET = datetime.datetime(2026, 12, 27, 18, 39, 10).timestamp()
EARLIER = ("candidate3-2026-12-27", "candidate4-2026-12-27")


def written():
    for folder, names, files in os.walk(TREE):
        names[:] = [name for name in names if name not in tree.SKIP]
        for name in files:
            path = os.path.join(folder, name)
            if not os.path.islink(path) and not name.endswith((".rej", ".orig")) and os.lstat(path).st_ctime > RESET:
                yield os.path.relpath(path, TREE)


def main():
    frozen = [land.trees(name) for name in EARLIER]
    paths = set(written())
    for before, after in frozen:
        paths |= {path for path in set(before) | set(after) if land.read(TREE / path) != after.get(path)}
    for folder in ("base", "new"):
        shutil.rmtree(OUT / folder, ignore_errors=True)
    files, moved = [], []
    with tempfile.TemporaryDirectory() as scratch:
        for path in sorted(paths):
            reference = land.read(land.REPO / path)
            for before, after in frozen:
                if path in before or path in after:
                    reference, reason = land.merge(path, reference, before.get(path), after.get(path), pathlib.Path(scratch))
                    assert not reason, (path, reason)
            final = land.read(TREE / path)
            if final == reference:
                continue
            source = land.REPO / path
            if source.is_file() and os.lstat(source).st_ctime > RESET:
                moved.append(path)
            files.append(path)
            for side, content in (("base", reference), ("new", final)):
                if content is not None:
                    target = OUT / side / path
                    target.parent.mkdir(parents=True, exist_ok=True)
                    target.write_bytes(content)
    (OUT / "manifest.json").write_text(json.dumps({"files": files, "on": EARLIER[-1]}, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    for path in moved:
        print("LIVE MOVED", path)
    for path in files:
        print(("new  " if not (OUT / "base" / path).is_file() else "gone " if not (OUT / "new" / path).is_file() else "edit ") + path.split("modules/")[-1].split("plugins/")[-1][-120:])
    print(len(files), "files")


if __name__ == "__main__":
    main()
