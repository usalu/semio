"""🛬️ Lands the integrated third feature wave: land-wave3.py check | apply | revert takes wave3.patch then slim-app.patch; check-profile | apply-profile | revert-profile takes slim-profile.patch on top (only while no other build runs: it forces a full recompile). Applies without fuzz; refuses while BUILD-HOLD exists, when the patch fails or when a live file changed meanwhile; apply keeps a backup that revert restores."""
import hashlib, json, os, re, shutil, subprocess, sys, tempfile
HERE = os.path.dirname(os.path.abspath(__file__)); T = os.path.dirname(os.path.dirname(HERE)); ROOT = os.path.abspath(os.path.join(T, *[".."] * 7)); VERB, _, PART = (sys.argv[1] if len(sys.argv) > 1 else "check").partition("-"); PART = PART or "wave3"
KEEP = os.path.join(T, "🗑️generated", PART + "-backup"); PATCHES = [os.path.join(HERE, n) for n in {"wave3": ("wave3.patch", "slim-app.patch"), "profile": ("slim-profile.patch",)}[PART]]
digest = lambda p: hashlib.sha256(open(p, "rb").read()).hexdigest() if os.path.isfile(p) else None
def names(patch):
    found = (re.match(r"^(?:---|\+\+\+) (?:[ab]/)?(.+?)(?:\t.*)?$", l) for l in open(patch, encoding="utf8", errors="replace").read().split("\n"))
    return sorted({m.group(1).strip('"') for m in found if m and m.group(1) != "/dev/null" and os.sep in m.group(1)})
def build(copy):
    before = {n: digest(os.path.join(ROOT, n)) for n in sorted({n for p in PATCHES for n in names(p)})}
    for n in before:
        if before[n]: os.makedirs(os.path.dirname(os.path.join(copy, n)), exist_ok=True); shutil.copy2(os.path.join(ROOT, n), os.path.join(copy, n))
    for p in PATCHES:
        with open(p, "rb") as patch:
            r = subprocess.run(["patch", "-p1", "-F0", "--batch", "--forward", "--no-backup-if-mismatch", "-d", copy], stdin=patch, capture_output=True, text=True, errors="replace")
        if r.returncode or "fuzz" in r.stdout: sys.exit(f"REFUSED {os.path.basename(p)}\n" + "\n".join(l for l in r.stdout.splitlines() if "FAIL" in l or "fuzz" in l or "patching" not in l)[-3000:])
    return before
def main(verb):
    if verb == "revert":
        for n, (old, new) in json.load(open(os.path.join(KEEP, "record.json"))).items():
            p = os.path.join(ROOT, n)
            if digest(p) != new: print("kept, edited since:", n); continue
            shutil.copy2(os.path.join(KEEP, "files", n), p) if old else os.remove(p)
        os.rename(KEEP, KEEP + "-reverted-" + str(os.getpid()))
        return
    if verb not in ("check", "apply"): sys.exit("usage: land-wave3.py check | apply | revert [-profile]")
    with tempfile.TemporaryDirectory() as copy:
        before = build(copy); after = {n: digest(os.path.join(copy, n)) for n in before}; changed = [n for n in before if before[n] != after[n]]
        print(", ".join(os.path.basename(p) for p in PATCHES), "apply,", len(changed), "files")
        if verb != "apply": return
        if os.path.exists(os.path.join(T, "🗑️generated", "BUILD-HOLD")): sys.exit("REFUSED: BUILD-HOLD")
        if os.path.exists(KEEP): sys.exit("REFUSED: backup of an earlier landing exists")
        if any(digest(os.path.join(ROOT, n)) != before[n] for n in before): sys.exit("REFUSED: live files changed")
        for n in changed:
            if before[n]: os.makedirs(os.path.dirname(os.path.join(KEEP, "files", n)), exist_ok=True); shutil.copy2(os.path.join(ROOT, n), os.path.join(KEEP, "files", n))
        os.makedirs(KEEP, exist_ok=True)
        json.dump({n: [before[n], after[n]] for n in changed}, open(os.path.join(KEEP, "record.json"), "w"), ensure_ascii=False)
        for n in changed:
            p = os.path.join(ROOT, n)
            if after[n]: os.makedirs(os.path.dirname(p), exist_ok=True); shutil.copy2(os.path.join(copy, n), p)
            else: os.remove(p)
        print("LANDED")
main(VERB)
