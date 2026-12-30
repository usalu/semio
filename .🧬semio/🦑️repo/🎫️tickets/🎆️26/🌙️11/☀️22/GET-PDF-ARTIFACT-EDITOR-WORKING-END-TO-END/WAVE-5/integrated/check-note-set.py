"""🤝️ Stacks live + wave 4 + the note session's staged sets (in the order given) + wave5.patch + wave5-raw.patch in a scratch tree, reading the sets only: check-note-set.py <set folder> [<set folder> …]. A staged file replaces the file (as apply.py copies it); its base/ copy must equal the tree at that point."""
import os, re, shutil, subprocess, sys, tempfile
HERE = os.path.dirname(os.path.abspath(__file__)); T = os.path.dirname(os.path.dirname(HERE)); ROOT = os.path.abspath(os.path.join(T, *[".."] * 7)); SETS = [os.path.abspath(a) for a in sys.argv[1:]]
WAVE4 = os.path.join(T, "WAVE-4", "integrated", "wave4.patch"); FIVE = [os.path.join(HERE, n) for n in ("wave5.patch", "wave5-raw.patch", "pdf-displaced-states.patch")]
def names(path):
    hits = (re.match(r"^(?:---|\+\+\+) (?:[ab]/)?(.+?)(?:\t.*)?$", l) for l in open(path, encoding="utf8", errors="replace").read().split("\n"))
    return {m.group(1).strip('"') for m in hits if m and m.group(1) != "/dev/null" and "/" in m.group(1)}
def patch(tree, path, *flags):
    return subprocess.run(["patch", "-p1", "-F0", "--batch", "--no-backup-if-mismatch", *flags, "-d", tree], stdin=open(path, "rb"), capture_output=True, text=True, errors="replace")
def read(path): return open(path, "rb").read() if os.path.isfile(path) else None
def staged(folder):
    return sorted(os.path.relpath(os.path.join(d, f), folder) for d, _, fs in os.walk(folder) for f in fs if os.path.relpath(d, folder).split(os.sep)[0] != "base" and not (d == folder and (f == "apply.py" or f.endswith(".md"))))
five = set().union(*(names(p) for p in FIVE)); four = names(WAVE4)
with tempfile.TemporaryDirectory() as tree:
    for n in set().union(four, five, *(staged(s) for s in SETS)):
        if os.path.isfile(os.path.join(ROOT, n)): os.makedirs(os.path.dirname(os.path.join(tree, n)), exist_ok=True); shutil.copy2(os.path.join(ROOT, n), os.path.join(tree, n))
    landed = subprocess.run([sys.executable, os.path.join(HERE, "wave4-landed.py"), tree]).returncode == 0
    if not landed:
        r = patch(tree, WAVE4, "--forward"); assert r.returncode == 0, r.stdout
    print("live tree", "with wave 4" if landed else "+ wave4.patch", "| wave 4 files", len(four), "| wave 5 files", len(five))
    seen = {}
    for folder in SETS:
        label = os.path.basename(folder); files = staged(folder)
        stale = [n for n in files if read(os.path.join(folder, "base", n)) != read(os.path.join(tree, n)) and read(os.path.join(folder, n)) != read(os.path.join(tree, n))]
        print(f"== {label}: {len(files)} files | base differs from the tree at this point: {len(stale)} | also in wave 4: {len(set(files) & four)} | also in wave 5: {len(set(files) & five)}")
        for n in stale: print("    STALE", n)
        for n in sorted(set(files) & five): print("    BOTH wave 5 and", label, n)
        for n in files:
            if n in seen: print("    also staged by", seen[n], ":", n.split("🔨️modules/")[-1])
            if n.endswith((".orig", ".rej", ".bak")): print("    STRAY FILE its apply.py would copy:", n.split("🔨️modules/")[-1])
            seen[n] = label
            os.makedirs(os.path.dirname(os.path.join(tree, n)), exist_ok=True); shutil.copyfile(os.path.join(folder, n), os.path.join(tree, n))
    for p in FIVE:
        r = patch(tree, p, "--forward")
        print(os.path.basename(p), "on top:", "applies" if r.returncode == 0 else "REJECTS")
        if r.returncode: print("\n".join(l for l in r.stdout.splitlines() if "patching" not in l or "FAIL" in l))
