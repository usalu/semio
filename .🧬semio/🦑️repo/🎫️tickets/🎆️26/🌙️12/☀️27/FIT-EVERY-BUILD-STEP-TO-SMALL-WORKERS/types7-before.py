"""🕰️ Lays the texts from before the landing of a stage into a folder shaped like a stage, for a baseline of stage-types-7.sh. Answers `landed` when every file of the stage is live as staged, else `open`. A text from before comes from the stage's `base/<sum>`, else from a folder `<stage>-rollback-…` beside it, always checked by its sum; when it is in neither, the missing files are named and the exit is 1: no fault of the type check. usage: types7-before.py <stage> <out>"""
import glob, hashlib, json, os, shutil, sys
stage, out = sys.argv[1:3]; live = os.path.expanduser("~/Documents/semio/"); bases = json.load(open(stage + "/stage.json"))["bases"]; tree = stage + "/tree"
files = [os.path.relpath(os.path.join(d, f), tree) for d, _, fs in os.walk(tree) for f in fs if not f.startswith("._")]
digest = lambda p: hashlib.sha256(open(p, "rb").read()).hexdigest() if os.path.exists(p) else None
if any(digest(live + f) != digest(tree + "/" + f) for f in files): print("open"); sys.exit(0)
def before(f):
    """🔎️ Where the text of one file from before the landing lies, by its sum."""
    return next((p for p in [stage + "/base/" + bases[f], *(r + "/" + f for r in sorted(glob.glob(glob.escape(stage.rstrip("/")) + "-rollback-*"), reverse=True))] if digest(p) == bases[f]), None)
gone = [f for f in files if bases.get(f) is not None and before(f) is None]
if gone: sys.exit(f"[types7] {os.path.basename(stage)} is live already, and the text from before its landing is missing for {len(gone)} of {len(files)} files, neither in base/ nor in a rollback folder: " + ", ".join(g[-80:] for g in gone[:4]) + ". Put them into base/ under their sum.")
shutil.rmtree(out, ignore_errors=True); os.makedirs(out + "/tree")
with open(out + "/new.txt", "w") as new:
    for f in files:
        if bases.get(f) is None: new.write(f + "\n"); continue
        os.makedirs(os.path.dirname(out + "/tree/" + f), exist_ok=True); shutil.copyfile(before(f), out + "/tree/" + f)
        if digest(out + "/tree/" + f) != bases[f]: sys.exit("a text from before is damaged: " + f)
print("landed")
