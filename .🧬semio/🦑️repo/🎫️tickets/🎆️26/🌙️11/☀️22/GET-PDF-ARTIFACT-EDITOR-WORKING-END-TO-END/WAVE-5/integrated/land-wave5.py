"""🛬️ Lands round two: land-wave5.py check | apply | revert. check works before wave 4 has landed (it applies wave4.patch to its scratch copy first); apply requires wave 4 in the live tree and the note session's set and raw-route-shared (every line they add): without them wave 5 refuses every picked, dropped or pasted image and the raw media route does not compile. Applies without fuzz; refuses while BUILD-HOLD exists, when a patch fails or when a live file changed meanwhile; apply keeps a backup that revert restores."""
import hashlib, json, os, re, shutil, subprocess, sys, tempfile
HERE = os.path.dirname(os.path.abspath(__file__)); T = os.path.dirname(os.path.dirname(HERE)); ROOT = os.path.abspath(os.path.join(T, *[".."] * 7))
KEEP = os.path.join(T, "🗑️generated", "wave5-backup"); PATCH = os.path.join(HERE, "wave5.patch"); WAVE4 = os.path.join(T, "WAVE-4", "integrated", "wave4.patch")
digest = lambda p: hashlib.sha256(open(p, "rb").read()).hexdigest() if os.path.isfile(p) else None
def names(patch):
    found = (re.match(r"^(?:---|\+\+\+) (?:[ab]/)?(.+?)(?:\t.*)?$", l) for l in open(patch, encoding="utf8", errors="replace").read().split("\n"))
    return {m.group(1).strip('"') for m in found if m and m.group(1) != "/dev/null" and "/" in m.group(1)}
def run(copy, patch, *flags):
    return subprocess.run(["patch", "-p1", "-F0", "--batch", "--no-backup-if-mismatch", *flags, "-d", copy], stdin=open(patch, "rb"), capture_output=True, text=True, errors="replace")
RAW = os.path.join(HERE, "wave5-raw.patch"); DISPLACED = os.path.join(HERE, "pdf-displaced-states.patch"); RAW_SHARED = os.path.join(T, "WAVE-4", "large-edits", "raw-route-shared.patch")
SHARED_FIX = os.path.join(T, "WAVE-4", "large-edits", "shared-media-publication-without-original-message.patch")
NOTE_LINES = os.path.join(HERE, "note-set-lines.json"); NOTE_SET = os.environ.get("NOTE_SET", "/private/tmp/claude-501/s/656587199753/scratchpad/round2/set")
def live_lines(target):
    path = os.path.join(ROOT, target)
    return {l.strip() for l in open(path, encoding="utf8").read().split("\n")} if os.path.isfile(path) else set()
def added_by(patch):
    target = None; added = {}
    for line in open(patch, encoding="utf8").read().split("\n"):
        if line.startswith("+++ "): target = re.sub(r"^b/", "", line[4:].split("\t")[0].strip().strip('"'))
        elif target and line.startswith("+") and len(line[1:].strip()) >= 4: added.setdefault(target, []).append(line[1:].strip())
    return added
def missing_shared():
    """The shared Rust wave 5 cannot work without and that the live tree lacks: every line the note session's set adds and every line raw-route-shared adds (which carries the picked bytes); empty when all are there."""
    reasons = []
    for label, path, lines in (("the note session's set", NOTE_LINES, lambda: json.load(open(NOTE_LINES, encoding="utf8"))["needed"]), ("raw-route-shared", RAW_SHARED, lambda: added_by(RAW_SHARED)), ("the shared media-publication fix", SHARED_FIX, lambda: added_by(SHARED_FIX))):
        if not os.path.isfile(path): reasons.append(label + " cannot be checked: " + os.path.basename(path) + " is missing"); continue
        absent = [(target, line) for target, added in lines().items() for line in added if line not in live_lines(target)]
        if absent: reasons.append(f"{label} is not in the live tree ({len(absent)} lines missing, first in {absent[0][0]})")
    return reasons
def main(verb):
    if verb == "revert":
        for n, (old, new) in json.load(open(os.path.join(KEEP, "record.json"))).items():
            p = os.path.join(ROOT, n)
            if digest(p) not in (new, old): print("kept, edited since:", n); continue
            if digest(p) != old: shutil.copy2(os.path.join(KEEP, "files", n), p) if old else os.remove(p)
        os.rename(KEEP, KEEP + "-reverted-" + str(os.getpid()))
        return
    if verb not in ("check", "apply"): sys.exit("usage: land-wave5.py check | apply | revert")
    with tempfile.TemporaryDirectory() as copy:
        staged = json.load(open(NOTE_LINES, encoding="utf8"))["files"]
        parts = [PATCH] + [p for p in (RAW, DISPLACED) if os.path.isfile(p)]
        paths = sorted(set(staged).union(names(WAVE4), *(names(p) for p in parts + [RAW_SHARED]))); before = {n: digest(os.path.join(ROOT, n)) for n in paths}
        for n in paths:
            if before[n]: os.makedirs(os.path.dirname(os.path.join(copy, n)), exist_ok=True); shutil.copy2(os.path.join(ROOT, n), os.path.join(copy, n))
        landed = subprocess.run([sys.executable, os.path.join(HERE, "wave4-landed.py"), copy]).returncode == 0
        if not landed:
            r = run(copy, WAVE4, "--forward")
            if r.returncode: sys.exit("REFUSED: wave4.patch does not apply\n" + r.stdout[-2000:])
        reasons = missing_shared()
        def step(patch):
            r = run(copy, patch, "--forward")
            if r.returncode or "fuzz" in r.stdout: sys.exit("REFUSED " + os.path.basename(patch) + "\n" + "\n".join(l for l in r.stdout.splitlines() if "patching" not in l)[-3000:])
        if reasons and not all(line in live_lines(t) for t, added in json.load(open(NOTE_LINES, encoding="utf8"))["needed"].items() for line in added):
            if not os.path.isdir(NOTE_SET): sys.exit("REFUSED: the note session's set is neither landed nor readable")
            for n in staged: os.makedirs(os.path.dirname(os.path.join(copy, n)), exist_ok=True); shutil.copyfile(os.path.join(NOTE_SET, n), os.path.join(copy, n))
        step(PATCH)
        if os.path.isfile(RAW):
            if run(copy, RAW_SHARED, "-R", "--forward", "--dry-run").returncode != 0: step(RAW_SHARED)
            step(RAW)
        if os.path.isfile(DISPLACED): step(DISPLACED)
        own = set().union(*(names(p) for p in parts))
        changed = [n for n in sorted(own) if before[n] != digest(os.path.join(copy, n))]
        print(", ".join(os.path.basename(p) for p in parts), "apply,", len(changed), "files;", "wave 4 is landed" if landed else "wave 4 is NOT landed yet")
        print("release condition:", "the shared Rust is in the live tree" if not reasons else "apply would be REFUSED - " + "; ".join(reasons))
        if verb != "apply": return
        if not landed: sys.exit("REFUSED: land wave 4 first")
        if reasons: sys.exit("REFUSED: " + "; ".join(reasons))
        if os.path.exists(os.path.join(T, "🗑️generated", "BUILD-HOLD")): sys.exit("REFUSED: BUILD-HOLD")
        if os.path.exists(KEEP): sys.exit("REFUSED: backup of an earlier landing exists")
        if any(digest(os.path.join(ROOT, n)) != before[n] for n in before): sys.exit("REFUSED: live files changed")
        for n in changed:
            if before[n]: os.makedirs(os.path.dirname(os.path.join(KEEP, "files", n)), exist_ok=True); shutil.copy2(os.path.join(ROOT, n), os.path.join(KEEP, "files", n))
        os.makedirs(KEEP, exist_ok=True)
        json.dump({n: [before[n], digest(os.path.join(copy, n))] for n in changed}, open(os.path.join(KEEP, "record.json"), "w"), ensure_ascii=False)
        for n in changed:
            p = os.path.join(ROOT, n)
            if os.path.isfile(os.path.join(copy, n)): os.makedirs(os.path.dirname(p), exist_ok=True); shutil.copy2(os.path.join(copy, n), p)
            else: os.remove(p)
        print("LANDED")
main(sys.argv[1] if len(sys.argv) > 1 else "check")
