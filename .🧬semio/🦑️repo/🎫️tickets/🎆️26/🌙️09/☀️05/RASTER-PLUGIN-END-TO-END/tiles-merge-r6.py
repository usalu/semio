"""Three-way merge of one tile part into r6. base = a tree the part applies to (cloned from live and advanced part by part), theirs = base
with the part, ours = r6. Keeps the pre-state of r6 and base for every touched file, so one part can be redone alone.
Usage: merge.py <part name> <patch file>|--script <command...>"""
import os, sys, shutil, subprocess, filecmp, hashlib
R6, BASE = "/private/tmp/r6", "/private/tmp/p4-base"
HOME = "/private/tmp/claude-501/s/804294356597/scratchpad/s1/r6"
part = sys.argv[1]
store = f"{HOME}/pre/{part}"
assert not os.path.exists(store), "this part was merged already; restore it first"

def copy(src, dst):
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    shutil.copy2(src, dst)

def listed(patch):
    files = []
    for line in open(patch, "rb").read().split(b"\n"):
        if line.startswith((b"--- ", b"+++ ")):
            name = line[4:].split(b"\t")[0].decode()
            if name != "/dev/null" and "/" in name:
                name = name.split("/", 1)[1]
                if os.path.exists(f"{BASE}/{name}") or line.startswith(b"+++ "):
                    files.append(name)
    return sorted(set(files))

def snapshot():
    found = {}
    for top in ["✏️s", "🧰️framework"]:
        for d, ds, fs in os.walk(f"{BASE}/{top}"):
            ds[:] = [x for x in ds if x not in ("target", "node_modules", ".cache", ".git")]
            for f in fs:
                p = os.path.join(d, f)
                if not os.path.islink(p):
                    found[p[len(BASE) + 1:]] = os.stat(p).st_mtime_ns, os.stat(p).st_size
    for f in ["Cargo.toml", "Cargo.lock", "📋️build-owners.json", "🔒️dependencies.json"]:
        found[f] = os.stat(f"{BASE}/{f}").st_mtime_ns, os.stat(f"{BASE}/{f}").st_size
    return found

if sys.argv[2] == "--script":
    before = snapshot()
    keep = f"{HOME}/base-all"
    shutil.rmtree(keep, ignore_errors=True)
    for f in before:
        if f.endswith(("Cargo.toml", "Cargo.lock", ".rs", ".json", ".ts", ".py")) and ("raster" in f or "plugin/🌐host" in f or "/" not in f):
            copy(f"{BASE}/{f}", f"{keep}/{f}")
    subprocess.run(sys.argv[3:], check=True)
    after = snapshot()
    touched = sorted(f for f in set(before) | set(after) if before.get(f) != after.get(f))
    for f in touched:
        if os.path.exists(f"{keep}/{f}"):
            copy(f"{keep}/{f}", f"{store}/base/{f}")
        else:
            assert f not in before, ("no pre-state", f)
    shutil.rmtree(keep)
else:
    patch = sys.argv[2]
    touched = listed(patch)
    for f in touched:
        if os.path.exists(f"{BASE}/{f}"):
            copy(f"{BASE}/{f}", f"{store}/base/{f}")
    run = subprocess.run(["patch", "-p1", "-f", "-N", "-E", "--no-backup-if-mismatch", "-r", "-", "-i", patch], cwd=BASE, capture_output=True, text=True)
    bad = [l for l in (run.stdout + run.stderr).splitlines() if "failed" in l or "ignored" in l]
    for l in bad:
        print("BASE REJECT:", l[:300])
os.makedirs(store, exist_ok=True)
report = []
for f in touched:
    ours, base, theirs = f"{R6}/{f}", f"{store}/base/{f}", f"{BASE}/{f}"
    if os.path.exists(ours):
        copy(ours, f"{store}/ours/{f}")
    else:
        report.append(("absent-in-r6-before", f))
    if not os.path.exists(theirs):
        if os.path.exists(ours):
            if os.path.exists(base) and filecmp.cmp(ours, base, shallow=False):
                os.remove(ours); report.append(("deleted", f))
            else:
                report.append(("DELETE-CHANGED-IN-R6", f))
        continue
    if not os.path.exists(base):
        if not os.path.exists(ours):
            copy(theirs, ours); report.append(("new", f))
        elif filecmp.cmp(ours, theirs, shallow=False):
            report.append(("already", f))
        else:
            report.append(("NEW-DIFFERS", f))
        continue
    if not os.path.exists(ours):
        report.append(("MISSING-IN-R6", f)); continue
    if filecmp.cmp(ours, theirs, shallow=False):
        report.append(("already", f))
    elif filecmp.cmp(ours, base, shallow=False):
        copy(theirs, ours); report.append(("taken", f))
    else:
        merged = subprocess.run(["git", "merge-file", "-p", "--diff3", "-L", "r5", "-L", "base", "-L", part, ours, base, theirs], capture_output=True)
        assert merged.returncode >= 0 and merged.returncode < 128, (f, merged.stderr)
        open(ours, "wb").write(merged.stdout)
        report.append((f"CONFLICT-{merged.returncode}" if merged.returncode else "merged", f))
open(f"{store}/files.txt", "w").write("".join(f"{k}\t{f}\n" for k, f in report))
from collections import Counter
print(part, dict(Counter(k for k, _ in report)))
for k, f in report:
    if k.isupper() or k.startswith("CONFLICT"):
        print(" ", k, f)
