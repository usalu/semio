"""🪜️ Carries a frozen candidate onto the current tree: `rebase.py NAME` rebuilds `~/raster-integrated` with live as base and the
candidate merged into it, ready for `freeze.py`. `--onto OTHER` takes OTHER's landed contents as the merge base, so only what
NAME adds to OTHER is carried; `--root DIR` rebases onto a copy (for example one
that already holds OTHER). A conflicting file is written with markers under `~/raster-integrated/conflicts`; put the resolved
file at the same path under `--resolved DIR` (or name it with `--keep-live`) and run again. Nothing in the repository is written."""
import argparse, json, pathlib, shutil, subprocess, sys, tempfile
import land

OUT = pathlib.Path.home() / "raster-integrated"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("name")
    parser.add_argument("--onto")
    parser.add_argument("--root", type=pathlib.Path, default=land.REPO)
    parser.add_argument("--resolved", type=pathlib.Path)
    parser.add_argument("--keep-live", action="append", default=[], help="a path ending whose candidate change is dropped")
    args = parser.parse_args()
    base, new = land.trees(args.name)
    paths = set(base) | set(new)
    if args.onto:
        other_base, other_new = land.trees(args.onto)
        for path in set(other_base) | set(other_new):
            if path not in paths:
                continue
            for side, data in ((base, other_new.get(path)),):
                if data is None:
                    side.pop(path, None)
                else:
                    side[path] = data
    for folder in ("base", "new", "conflicts"):
        shutil.rmtree(OUT / folder, ignore_errors=True)
    files, conflicts, merged = [], [], []
    with tempfile.TemporaryDirectory() as scratch:
        for path in sorted(paths):
            live, old, wanted = land.read(args.root / path), base.get(path), new.get(path)
            if old == wanted or any(path.endswith(ending) for ending in args.keep_live):
                continue
            resolved = args.resolved and land.read(args.resolved / path)
            content, reason = (resolved, None) if resolved else land.merge(path, live, old, wanted, pathlib.Path(scratch))
            if not reason and content != live:
                reason = land.refusal(path, content, wanted if not resolved else content)
            if reason:
                conflicts.append((path, reason))
                marked = OUT / "conflicts" / path
                marked.parent.mkdir(parents=True, exist_ok=True)
                for label, side in (("live", live), ("base", old), ("candidate", wanted)):
                    (pathlib.Path(scratch) / label).write_bytes(side or b"")
                marked.write_bytes(subprocess.run(["git", "merge-file", "-p", "--diff3", "-L", "live", "-L", "base", "-L", "candidate", *(str(pathlib.Path(scratch) / label) for label in ("live", "base", "candidate"))], capture_output=True).stdout)
                continue
            if content == live:
                continue
            if live != old and not resolved:
                merged.append(path)
            files.append(path)
            for side, data in (("base", live), ("new", content)):
                if data is not None:
                    target = OUT / side / path
                    target.parent.mkdir(parents=True, exist_ok=True)
                    target.write_bytes(data)
    OUT.mkdir(exist_ok=True)
    (OUT / "manifest.json").write_text(json.dumps({"files": files, "rebased": args.name, "onto": args.onto}, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    for path in merged:
        print("merged with others' edits:", path)
    for path, reason in conflicts:
        print("CONFLICT:", path, "-", reason)
    print(f"{len(paths)} files: {len(files)} to change ({len(merged)} of them merged), {len(conflicts)} conflicting")
    sys.exit(1 if conflicts else 0)


if __name__ == "__main__":
    main()
