"""🛬️ Lands wave 4: land-wave4.py check | apply | revert takes wave4.patch and on top of it wave4-diagnostic.patch (this test build only). revert-diagnostic takes the diagnostic out again and must run before the release build; apply-diagnostic puts it back. Applies without fuzz; refuses while BUILD-HOLD exists, when a patch fails or when a live file changed meanwhile; apply keeps a backup that revert restores."""
import hashlib, json, os, re, shutil, subprocess, sys, tempfile
HERE = os.path.dirname(os.path.abspath(__file__)); T = os.path.dirname(os.path.dirname(HERE)); ROOT = os.path.abspath(os.path.join(T, *[".."] * 7))
KEEP = os.path.join(T, "🗑️generated", "wave4-backup"); WAVE = os.path.join(HERE, "wave4.patch"); DIAGNOSTIC = os.path.join(HERE, "wave4-diagnostic.patch")
digest = lambda p: hashlib.sha256(open(p, "rb").read()).hexdigest() if os.path.isfile(p) else None
def names(patch):
    found = (re.match(r"^(?:---|\+\+\+) (?:[ab]/)?(.+?)(?:\t.*)?$", l) for l in open(patch, encoding="utf8", errors="replace").read().split("\n"))
    return {m.group(1).strip('"') for m in found if m and m.group(1) != "/dev/null" and "/" in m.group(1)}
def build(copy, steps):
    before = {n: digest(os.path.join(ROOT, n)) for n in sorted(set().union(*(names(p) for p, _ in steps)))}
    for n in before:
        if before[n]: os.makedirs(os.path.dirname(os.path.join(copy, n)), exist_ok=True); shutil.copy2(os.path.join(ROOT, n), os.path.join(copy, n))
    for path, reverse in steps:
        with open(path, "rb") as patch:
            r = subprocess.run(["patch", "-p1", "-F0", "--batch", "-R" if reverse else "--forward", "--no-backup-if-mismatch", "-d", copy], stdin=patch, capture_output=True, text=True, errors="replace")
        if r.returncode or "fuzz" in r.stdout: sys.exit(f"REFUSED {os.path.basename(path)}\n" + "\n".join(l for l in r.stdout.splitlines() if "patching" not in l)[-3000:])
    return before
def write(steps, landing, backup):
    with tempfile.TemporaryDirectory() as copy:
        before = build(copy, steps); after = {n: digest(os.path.join(copy, n)) for n in before}; changed = [n for n in before if before[n] != after[n]]
        print(", ".join(os.path.basename(p) + (" reversed" if r else "") for p, r in steps), "applies,", len(changed), "files")
        if not landing: return
        if os.path.exists(os.path.join(T, "🗑️generated", "BUILD-HOLD")): sys.exit("REFUSED: BUILD-HOLD")
        if backup and os.path.exists(KEEP): sys.exit("REFUSED: backup of an earlier landing exists")
        if any(digest(os.path.join(ROOT, n)) != before[n] for n in before): sys.exit("REFUSED: live files changed")
        if backup:
            for n in changed:
                if before[n]: os.makedirs(os.path.dirname(os.path.join(KEEP, "files", n)), exist_ok=True); shutil.copy2(os.path.join(ROOT, n), os.path.join(KEEP, "files", n))
            os.makedirs(KEEP, exist_ok=True)
            json.dump({n: [before[n], after[n]] for n in changed}, open(os.path.join(KEEP, "record.json"), "w"), ensure_ascii=False)
        for n in changed:
            p = os.path.join(ROOT, n)
            if after[n]: os.makedirs(os.path.dirname(p), exist_ok=True); shutil.copy2(os.path.join(copy, n), p)
            else: os.remove(p)
        print("DONE")
def main(verb):
    if verb in ("check", "apply"): write([(WAVE, False), (DIAGNOSTIC, False)], verb == "apply", True)
    elif verb == "revert-diagnostic": write([(DIAGNOSTIC, True)], True, False)
    elif verb == "apply-diagnostic": write([(DIAGNOSTIC, False)], True, False)
    elif verb == "revert":
        for n, (old, new) in json.load(open(os.path.join(KEEP, "record.json"))).items():
            p = os.path.join(ROOT, n)
            if digest(p) not in (new, old): print("kept, edited since:", n); continue
            if digest(p) != old: shutil.copy2(os.path.join(KEEP, "files", n), p) if old else os.remove(p)
        os.rename(KEEP, KEEP + "-reverted-" + str(os.getpid()))
    else: sys.exit("usage: land-wave4.py check | apply | revert | revert-diagnostic | apply-diagnostic")
main(sys.argv[1] if len(sys.argv) > 1 else "check")
