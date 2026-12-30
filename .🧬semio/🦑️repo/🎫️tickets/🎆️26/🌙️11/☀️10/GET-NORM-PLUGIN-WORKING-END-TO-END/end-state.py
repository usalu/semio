"""🪞️ Clones every source file of the live tree (tracked or untracked, never ignored) below `<folder>/tree`, copy on write, for `build-pause.ts --end-state=<folder>`.

`/usr/bin/python3 -I -B end-state.py <new-folder>` (macOS: `clonefile`; elsewhere a plain copy)
"""
import ctypes, os, pathlib, shutil, subprocess, sys

LIVE = next(p for p in pathlib.Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
TREE = pathlib.Path(sys.argv[1]).resolve() / "tree"
TREE.mkdir(parents=True)
clone = getattr(ctypes.CDLL(None, use_errno=True), "clonefile", None)
listed = subprocess.run(["git", "--no-optional-locks", "ls-files", "-co", "--exclude-standard", "-z", "--", "✏️s", "🧰️framework", "🌎️hub", "Cargo.toml", "Cargo.lock", "📋️build-owners.json"], cwd=LIVE, capture_output=True, check=True).stdout
made, count, expected = set(), 0, 0
for name in filter(None, listed.decode("utf-8").split("\0")):
    source, target = LIVE / name, TREE / name
    if source.is_symlink() or not source.is_file():
        continue
    expected += 1
    if target.parent not in made:
        target.parent.mkdir(parents=True, exist_ok=True)
        made.add(target.parent)
    if clone is None or clone(os.fsencode(source), os.fsencode(target), 0):
        shutil.copy2(source, target)
    count += 1
there = sum(len(files) for _, _, files in os.walk(TREE))
print(f"{count} files cloned to {TREE}")
if there < expected or expected < 100000:
    sys.exit(f"REFUSED incomplete clone: {there} of {expected} files below {TREE}")
