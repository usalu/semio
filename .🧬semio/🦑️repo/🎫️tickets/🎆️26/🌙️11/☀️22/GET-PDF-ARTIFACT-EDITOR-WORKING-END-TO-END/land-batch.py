"""🛬️ Lands the second-build batch in one step: land-batch.py check | apply | revert. Refuses while BUILD-HOLD exists, when a patch fails or when a live file changed meanwhile; apply keeps a backup that revert restores."""
import hashlib, json, os, re, shutil, subprocess, sys, tempfile
T = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.abspath(os.path.join(T, *[".."] * 7)); KEEP = os.path.join(T, "🗑️generated", "batch-backup")
FEATURES = sorted((n for n in os.listdir(os.path.join(T, "FEATURE-PATCHES")) if n[0].isdigit()), key=lambda n: int(n.split("-")[0]))
STEPS = [f"IMAGE-DROP-PASTE/{n}.patch" for n in ("command-reply-fault", "media-intake-react", "media-intake-pdf")] + [f"LANDING-ALL/{n}.landing.patch" for n in ("wgpu-original-media-browser", "wgpu-media-drop")] + ["IMAGE-DROP-PASTE/wgpu-browser-progress.patch", "LANDING-ALL/wgpu-native-media.landing.patch", "IMAGE-SIZE-LIMIT/image-limits-guest.patch", "LANDING-ALL/image-limits-hosts.landing.patch", "hardening.patch", "reference-translation.patch"] + [f"FEATURE-PATCHES/{n}" for n in FEATURES if n.endswith(".patch")] + ["PAGE-TOOLS-PATCH/page-tools.patch", "PAGE-TOOLS-PATCH/page-spread.patch", "TEXT-SELECTION-PATCH/text-selection.patch", "SIGNATURES-PATCH/signatures.patch", "tree-label-column.patch", "toolbar-layout.patch", "tree-roving-fold.patch", "strip-drag-after-save.patch", "refused-address-stays-alive.patch", "batch-wiring.patch"]
digest = lambda p: hashlib.sha256(open(p, "rb").read()).hexdigest() if os.path.isfile(p) else None
def names(patch):
    found = (re.match(r"^(?:---|\+\+\+) (?:[ab]/)?(.+?)(?:\t.*)?$", l) for l in open(patch, encoding="utf8", errors="replace").read().splitlines())
    return {m.group(1).strip('"') for m in found if m and m.group(1) != "/dev/null"}
def build(copy):
    paths = sorted(set().union(*(names(os.path.join(T, s)) for s in STEPS))); before = {n: digest(os.path.join(ROOT, n)) for n in paths}
    for n in paths:
        if before[n]: os.makedirs(os.path.dirname(os.path.join(copy, n)), exist_ok=True); shutil.copy2(os.path.join(ROOT, n), os.path.join(copy, n))
    for s in STEPS:
        r = subprocess.run(["patch", "-p1", "--batch", "--no-backup-if-mismatch", "-d", copy], stdin=open(os.path.join(T, s), "rb"), capture_output=True, text=True, errors="replace")
        if r.returncode or "fuzz" in r.stdout: sys.exit(f"REFUSED {s}\n{r.stdout[-1500:]}")
    return before
def main(verb):
    if verb == "revert":
        for n, (old, new) in json.load(open(os.path.join(KEEP, "record.json"))).items():
            p = os.path.join(ROOT, n)
            if digest(p) != new: print("kept, edited since:", n); continue
            shutil.copy2(os.path.join(KEEP, "files", n), p) if old else os.remove(p)
        return
    with tempfile.TemporaryDirectory() as copy:
        before = build(copy); after = {n: digest(os.path.join(copy, n)) for n in before}; print(len(STEPS), "patches,", sum(before[n] != after[n] for n in before), "files")
        if verb != "apply": return
        if os.path.exists(os.path.join(T, "🗑️generated", "BUILD-HOLD")): sys.exit("REFUSED: BUILD-HOLD")
        if os.path.exists(KEEP): sys.exit("REFUSED: backup of an earlier batch exists")
        if any(digest(os.path.join(ROOT, n)) != before[n] for n in before): sys.exit("REFUSED: live files changed")
        for n in before:
            if before[n]: os.makedirs(os.path.dirname(os.path.join(KEEP, "files", n)), exist_ok=True); shutil.copy2(os.path.join(ROOT, n), os.path.join(KEEP, "files", n))
        json.dump({n: [before[n], after[n]] for n in before if before[n] != after[n]}, open(os.path.join(KEEP, "record.json"), "w"), ensure_ascii=False)
        for n in before:
            p = os.path.join(ROOT, n)
            if before[n] == after[n]: continue
            if after[n]: os.makedirs(os.path.dirname(p), exist_ok=True); shutil.copy2(os.path.join(copy, n), p)
            else: os.remove(p)
        print("LANDED")
main(sys.argv[1] if len(sys.argv) > 1 else "check")
