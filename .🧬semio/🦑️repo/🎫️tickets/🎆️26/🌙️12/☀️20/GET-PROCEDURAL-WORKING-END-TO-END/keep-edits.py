"""🛟️ Keeps a rolling safety copy of the unpublished edits of this machine and reports every edit that an incoming fleet version replaced.

Usage: python3 keep-edits.py <repository root> <folder for the copies>
"""
import json, os, sys, tarfile, time

root, folder = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
os.chdir(root)
lost, known, seen, copied = ".cache/f/lost", set(os.listdir(".cache/f/lost")), set(), 0.0
while True:
    for name in sorted(set(os.listdir(lost)) - known):
        known.add(name)
        try:
            entry = json.load(open(os.path.join(lost, name, ".lost.json"), encoding="utf8"))
            path = entry.get("path", "")
            if not path.endswith("Cargo.lock"):
                print(f"REPLACED by {entry.get('winner', '?')}: {path} (ours: {lost}/{name})", flush=True)
        except (OSError, ValueError):
            known.discard(name)
    if time.time() - copied > 300:
        copied = time.time()
        for name in sorted(name for name in os.listdir(".cache/f") if name.startswith("unpublished-edits.jsonl")):
            for line in open(os.path.join(".cache/f", name), encoding="utf8", errors="replace"):
                try:
                    seen.add(json.loads(line)["path"])
                except (ValueError, KeyError):
                    pass
        for directory, names, files in os.walk(os.path.dirname(folder.rsplit("/🗑️generated", 1)[0] + "/")):
            names[:] = [name for name in names if name != "🗑️generated"]
            seen.update(os.path.relpath(os.path.join(directory, name), root) for name in files)
        paths = sorted(path for path in seen if os.path.isfile(path) and "node_modules" not in path)
        target = os.path.join(folder, time.strftime("edits-%Y%m%d-%H%M%S.tar.gz"))
        with tarfile.open(target, "w:gz") as archive:
            for path in paths:
                try:
                    archive.add(path)
                except FileNotFoundError:
                    continue
        for old in sorted(name for name in os.listdir(folder) if name.startswith("edits-"))[1:-4]:
            os.unlink(os.path.join(folder, old))
    time.sleep(10)
