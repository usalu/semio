"""🔂️ Re-freezes candidate 5 from `~/.l/raster/second`: each file's base is what the previous freeze had, or for a file only
`start.patch` and `limits.patch` touch the tree's content with them reversed; the landed side is the tree. Files written in the tree since
the previous freeze that neither covers are listed and left out when live holds something else."""
import datetime, json, os, pathlib, re, shutil, subprocess, tempfile
import land, freeze5

PATCHES = [pathlib.Path.home() / "raster-features-style" / name for name in ("start.patch", "limits.patch")]
SINCE = datetime.datetime(2026, 12, 27, 19, 22).timestamp()
OUT, TREE = freeze5.OUT, freeze5.TREE


def main():
    before, _ = land.trees("candidate5-2026-12-27")
    previous = set(before) | set(land.trees("candidate5-2026-12-27")[1])
    patched = {}
    for patch in PATCHES:
        for part in re.split(r"(?m)^(?=diff |--- [^\n]*\n\+\+\+ )", patch.read_text(encoding="utf-8")):
            found = re.search(r"(?m)^--- [^/\n]+/([^\t\n]+)[^\n]*\n\+\+\+ [^/\n]+/([^\t\n]+)", part)
            if found:
                patched.setdefault(found.group(2), []).append(part)
    bases = {}
    with tempfile.TemporaryDirectory() as scratch:
        for path, parts in patched.items():
            if path in previous:
                continue
            target = pathlib.Path(scratch) / "file"
            target.unlink(missing_ok=True)
            content = land.read(TREE / path)
            if content is not None:
                target.write_bytes(content)
            for part in reversed(parts):
                (pathlib.Path(scratch) / "part").write_text(part, encoding="utf-8")
                run = subprocess.run(["patch", "-R", "-E", "-f", "-s", "-F0", str(target), str(pathlib.Path(scratch) / "part")], capture_output=True, text=True)
                if run.returncode:
                    print("BASE FROM LIVE (the file changed again after its patch)", path.split("✏️editor/")[-1])
                    bases[path] = land.read(land.REPO / path)
                    break
            else:
                bases[path] = land.read(target)
    listed = [line.strip().removeprefix("removed: ") for line in (pathlib.Path.home() / "raster-features-style/fit.files").read_text(encoding="utf-8").split("\n") if line.strip()]
    earlier = [land.trees(name)[1] for name in freeze5.EARLIER]
    for path in set(listed) | set(freeze5.written()):
        if path in previous or path in patched or path.endswith("Cargo.lock") or path not in listed and not any(path in after for after in earlier):
            continue
        base = next((after[path] for after in reversed(earlier) if path in after), land.read(land.REPO / path))
        if land.read(TREE / path) != base:
            bases[path], patched[path] = base, []
            print("added on the earlier candidates' content", path.split("modules/")[-1][-100:])
    unknown = []
    for path in freeze5.written():
        if path not in previous and path not in patched and os.lstat(TREE / path).st_ctime > SINCE and land.read(TREE / path) != land.read(land.REPO / path):
            unknown.append(path)
    for folder in ("base", "new"):
        shutil.rmtree(OUT / folder, ignore_errors=True)
    files = []
    for path in sorted(previous | set(patched)):
        base = before.get(path) if path in previous else bases[path]
        final = land.read(TREE / path)
        if base == final:
            continue
        files.append(path)
        for side, content in (("base", base), ("new", final)):
            if content is not None:
                (OUT / side / path).parent.mkdir(parents=True, exist_ok=True)
                (OUT / side / path).write_bytes(content)
    (OUT / "manifest.json").write_text(json.dumps({"files": files, "on": "candidate4"}, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    for path in unknown:
        print("NOT COVERED", path)
    print(len(files), "files;", len(patched), "from the patches;", len(unknown), "not covered")


if __name__ == "__main__":
    main()
