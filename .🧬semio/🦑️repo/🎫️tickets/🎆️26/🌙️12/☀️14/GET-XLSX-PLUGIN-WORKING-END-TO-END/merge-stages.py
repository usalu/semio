"""🧩️ Merges landable stages into one: later stages are three-way merged against `stage-full`, or the live file, as common base. Usage: merge-stages.py [--onto=<trunk stage>] <target> <base stage> <stage>...; with --onto the target starts from the trunk while the base stays the common ancestor."""
import hashlib, json, os, shutil, subprocess, sys, tempfile

trunk = next((a[7:] for a in sys.argv[1:] if a.startswith("--onto=")), None)
target, base, *others = [a for a in sys.argv[1:] if not a.startswith("--onto=")]
if os.path.exists(target):
    shutil.rmtree(target)
shutil.copytree(trunk or base, target)
manifest = json.load(open(f"{target}/stage.json", encoding="utf-8"))
manifest["id"] = os.path.basename(target)


def files(stage):
    for folder, _, names in os.walk(f"{stage}/tree"):
        for name in names:
            yield os.path.relpath(os.path.join(folder, name), f"{stage}/tree")


conflicts, merged, added = [], [], 0
for stage in others:
    own = json.load(open(f"{stage}/stage.json", encoding="utf-8")) if os.path.exists(f"{stage}/stage.json") else {"bases": {}}
    for path in sorted(files(stage)):
        theirs, ours = f"{stage}/tree/{path}", f"{target}/tree/{path}"
        os.makedirs(os.path.dirname(ours), exist_ok=True)
        if not os.path.exists(ours):
            shutil.copyfile(theirs, ours)
            added += 1
        elif open(ours, "rb").read() != open(theirs, "rb").read():
            common = f"{base}/tree/{path}"
            common = common if os.path.exists(common) else path if os.path.exists(path) else os.devnull
            result = subprocess.run(["git", "merge-file", "-p", "--diff3", "-L", "merged", "-L", "base", "-L", os.path.basename(stage), ours, common, theirs], capture_output=True)
            open(ours, "wb").write(result.stdout)
            (conflicts if result.returncode else merged).append((os.path.basename(stage), result.returncode, path))
        manifest["bases"].setdefault(path, own["bases"].get(path))
        old = f"{stage}/base/{path}"
        if os.path.exists(old) and not os.path.exists(f"{target}/base/{path}"):
            os.makedirs(os.path.dirname(f"{target}/base/{path}"), exist_ok=True)
            shutil.copyfile(old, f"{target}/base/{path}")
    manifest["deletes"] = sorted(set(manifest.get("deletes", [])) | set(own.get("deletes", [])))
json.dump(manifest, open(f"{target}/stage.json", "w", encoding="utf-8"), ensure_ascii=False, indent=1)
stale = [p for p, h in manifest["bases"].items() if h and (not os.path.exists(p) or hashlib.sha256(open(p, "rb").read()).hexdigest() != h)]
print(f"added {added}, merged cleanly {len(merged)}, conflicts {len(conflicts)}, files {len(list(files(target)))}")
for stage, count, path in merged:
    print("merged  ", stage, path[-90:])
for stage, count, path in conflicts:
    print("CONFLICT", stage, count, path[-90:])
print("live changed since staging:", *(p[-90:] for p in stale) or ["nothing"], sep="\n  ")
