"""🧹️ Removes superseded units of one of our own build folders under .cache/b/tmp. A unit is superseded only by a newer unit of the
same crate with the same targets, features, profile, flags and dependency names in its fingerprint (two hashes of one crate are
otherwise variants that are both in use). Refuses to run while a guarded build of this ticket is active.
Usage: python -I prune-builds.py <folder name> <older than minutes> [--dry-run]"""
import collections, json, os, re, shutil, subprocess, sys, time

name, minutes = sys.argv[1], int(sys.argv[2])
assert re.fullmatch(r"xlsx-[a-z-]+", name)
if "--dry-run" not in sys.argv and any("lowpoly" not in line for line in subprocess.run(["pgrep", "-fl", "GET-XLSX-PLUGIN-WORKING-END-TO-END/resource-guard.sh"], capture_output=True, text=True).stdout.splitlines()):
    sys.exit("refused: a build of this ticket is active")
root = f"/Users/ueli/Documents/semio/.cache/b/tmp/{name}/build"
limit, groups = time.time() - minutes * 60, collections.defaultdict(list)
for base, folders, _ in os.walk(root):
    if "fingerprint" not in folders or not re.fullmatch(r"[0-9a-f]{16}", os.path.basename(base)):
        continue
    folders.clear()
    prints = os.path.join(base, "fingerprint")
    key = []
    for file in sorted(os.listdir(prints)):
        if file.endswith(".json"):
            facts = json.load(open(os.path.join(prints, file)))
            key.append((file, *(str(facts.get(field)) for field in ("target", "profile", "features", "rustflags", "config", "compile_kind")),
                        tuple(sorted(dependency[1] for dependency in facts.get("deps", [])))))
    held = [os.path.join(folder, file) for folder, _, files in os.walk(base) for file in files]
    if key and held:
        groups[(os.path.dirname(base), tuple(key))].append((max(map(os.path.getmtime, held)), sum(map(os.path.getsize, held)), base))
gone = [(path, size) for versions in groups.values() for at, size, path in sorted(versions)[:-1] if at < limit]
for path, _ in gone:
    if "--dry-run" not in sys.argv:
        shutil.rmtree(path)
print(f"{len(gone)} superseded units {'found' if '--dry-run' in sys.argv else 'removed'}, {sum(size for _, size in gone) // 2**20} MB")
