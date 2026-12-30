"""🧺️ Composes one part of the l2n candidate into `~/raster-integrated` (base = current live) from the owners' decisions:
`live-wins` leaves a file alone, `resolved/` wins over the mechanical merge, a clean file is merged again against live as it
is now. `compose.py 1` takes plugin, renderer and other without the paint host; `compose.py 2` takes raster and the paint
host, `compose.py 0` everything. Files that fixes already applied to live cover are left alone. Nothing in the repository is written."""
import collections, json, pathlib, re, shutil, subprocess, sys, tempfile
import land, l2n

OUT = pathlib.Path.home() / "raster-integrated"
PAINT = "🧱️elements/🖌️Paint2dHost/"
SPLITS = ("l2n-limit-splits-2026-12-27.patch",)
APPLIED = ("identity-and-slot-port", "checkpoint-restore-work-lender", "slot-release-law", "host-releases-abandoned-load", "browser-bundle-clock-and-byte-lists")


def part(path):
    return 2 if l2n.owner(path) == "raster" or PAINT in path else 1


def decisions():
    listed = {}
    for name in l2n.OWNERS:
        for line in (l2n.LISTS / f"{name}.txt").read_text(encoding="utf-8").split("\n"):
            if line and line[0] != "#":
                kind, path, note = (line.split("\t") + [""])[:3]
                listed[path] = (kind, note)
    wins = {}
    for file in [*l2n.OUT.glob("live-wins-*.txt"), *l2n.LISTS.glob("live-wins-*.txt")]:
        for line in file.read_text(encoding="utf-8").split("\n"):
            if "\t" in line:
                wins[line.split("\t")[0].strip().strip("`")] = file.name
    applied = set()
    for name in APPLIED:
        applied |= set(re.findall(r"(?m)^\+\+\+ (?:b/)?([^\t\n]+)", (l2n.LISTS / f"{name}.patch").read_text(encoding="utf-8")))
    resolved = {str(file.relative_to(l2n.OUT / "resolved")): file for file in (l2n.OUT / "resolved").rglob("*") if file.is_file()}
    return listed, wins, applied, resolved


def split(name, files, root=land.REPO):
    """🪓️ Applies one patch made against the composed tree and returns the file list with what it touched."""
    text = (l2n.LISTS.parent / name).read_text(encoding="utf-8")
    touched = sorted({found.group(1) for found in re.finditer(r"(?m)^(?:---|\+\+\+) (?!/dev/null)(?:[ab]|base\w*|new\w*)/([^\t\n]+)", text)})
    with tempfile.TemporaryDirectory() as folder:
        work = pathlib.Path(folder)
        for path in touched:
            content = land.read(OUT / "new" / path) if path in files else land.read(root / path)
            if content is not None:
                (work / path).parent.mkdir(parents=True, exist_ok=True)
                (work / path).write_bytes(content)
        parts = re.split(r"(?m)^(?=diff |--- [^\n]*\n\+\+\+ )", text)
        gone = [part for part in parts if re.search(r"(?m)^\+\+\+ (?:/dev/null|[^\n]*\t1970-01-01)", part) and not any((work / path).is_file() for path in touched if path + "\t" in part)]
        (work / ".split.patch").write_text("".join(part for part in parts if part not in gone), encoding="utf-8")
        run = subprocess.run(["patch", "-p1", "-E", "-F0", "-f", "-s", "-i", ".split.patch"], cwd=work, capture_output=True, text=True)
        assert run.returncode == 0, run.stdout + run.stderr
        for path in touched:
            live, content = land.read(root / path), land.read(work / path)
            for side, data in (("base", live), ("new", content)):
                target = OUT / side / path
                target.unlink(missing_ok=True)
                if data is not None:
                    target.parent.mkdir(parents=True, exist_ok=True)
                    target.write_bytes(data)
            files = [other for other in files if other != path] + ([path] if content != live else [])
    print(f"{name}: {len(touched)} files")
    return sorted(files)


def main(wanted):
    listed, wins, applied, resolved = decisions()
    for folder in ("base", "new", "conflicts", "resolved"):
        shutil.rmtree(OUT / folder, ignore_errors=True)
    files, tally, open_items, stale, dropped = [], collections.Counter(), [], [], []
    with tempfile.TemporaryDirectory() as scratch:
        for path in sorted(set(listed) | set(resolved)):
            if wanted and part(path) != wanted:
                continue
            kind, note = listed.get(path, ("outside the lists", ""))
            live = land.read(land.REPO / path)
            if path in applied:
                tally["already applied to live"] += 1
                continue
            if path in wins:
                tally["live wins"] += 1
                continue
            if path in resolved:
                content = resolved[path].read_bytes()
                if live is not None and (land.REPO / path).stat().st_mtime > resolved[path].stat().st_mtime:
                    stale.append(path)
                    continue
                tally["resolved by owner"] += 1
            elif kind == "equivalent" or path.endswith("Cargo.lock") and kind != "clean":
                tally["nothing to do" if kind == "equivalent" else "lockfile left to cargo"] += 1
                continue
            elif kind == "clean":
                content, reason = land.merge(path, live, land.read(l2n.OUT / "base" / path), land.read(l2n.OUT / "result" / path), pathlib.Path(scratch))
                if reason:
                    open_items.append((path, "no longer merges: " + reason))
                    continue
                tally["clean merge"] += 1
                if "reversed" in note and live is not None:
                    base, result = (land.read(l2n.OUT / side / path) or b"" for side in ("base", "result"))
                    lost = [line for line in set(result.split(b"\n")) & set(base.split(b"\n")) - set((content or b"").split(b"\n")) if len(line.strip()) > 24]
                    if lost:
                        dropped.append((path, len(lost)))
            else:
                open_items.append((path, kind))
                continue
            if content == live:
                continue
            files.append(path)
            for side, data in (("base", live), ("new", content)):
                if data is not None:
                    target = OUT / side / path
                    target.parent.mkdir(parents=True, exist_ok=True)
                    target.write_bytes(data)
    if wanted == 0:
        for name in SPLITS:
            files = split(name, files)
    (OUT / "manifest.json").write_text(json.dumps({"files": files, "l2n": wanted}, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    for path, why in open_items:
        print("OPEN:", why, "-", path)
    for path in stale:
        print("STALE (live changed after it was resolved):", path)
    for path, count in dropped:
        print(f"CHECK (rebuilt base holds {count} l2n line(s) live lacks):", path)
    print(f"part {wanted}: {len(files)} files to change; {dict(tally)}; {len(open_items)} open, {len(stale)} stale")


if __name__ == "__main__":
    main(int(sys.argv[1]))
