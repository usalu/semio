"""🕰️ Lays the texts from before the landing of a stage into a folder shaped like a stage, for a baseline of stage-types-7.sh. Answers `landed` when every file of the stage is live as staged, else `open`. usage: types7-before.py <stage> <out>"""
import hashlib, json, os, shutil, sys
stage, out = sys.argv[1:3]; live = os.path.expanduser("~/Documents/semio/"); bases = json.load(open(stage + "/stage.json"))["bases"]; tree = stage + "/tree"
files = [os.path.relpath(os.path.join(d, f), tree) for d, _, fs in os.walk(tree) for f in fs if not f.startswith("._")]
digest = lambda p: hashlib.sha256(open(p, "rb").read()).hexdigest() if os.path.exists(p) else None
if any(digest(live + f) != digest(tree + "/" + f) for f in files): print("open"); sys.exit(0)
shutil.rmtree(out, ignore_errors=True); os.makedirs(out + "/tree")
with open(out + "/new.txt", "w") as new:
    for f in files:
        if bases.get(f) is None: new.write(f + "\n"); continue
        os.makedirs(os.path.dirname(out + "/tree/" + f), exist_ok=True); shutil.copyfile(stage + "/base/" + bases[f], out + "/tree/" + f)
        if digest(out + "/tree/" + f) != bases[f]: sys.exit("a text from before is damaged: " + f)
print("landed")
