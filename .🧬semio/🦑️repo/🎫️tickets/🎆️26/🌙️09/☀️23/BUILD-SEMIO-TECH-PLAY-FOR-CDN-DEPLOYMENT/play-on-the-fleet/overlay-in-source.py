"""🩹️ Lays the texts of unlanded stages over a laid source folder, after finish-source.py: only when live still holds the base each stage was written on (else it names the file and writes nothing), deletions included. Writes which stage and sum lies in the folder to <folder>.overlay.json. Usage: python3 -I overlay-in-source.py <laid folder> <stage>... [--check]"""
import hashlib, json, os, shutil, sys

LIVE, HOME = "/Users/ueli/Documents/semio/", os.path.expanduser("~/.local/share/semio/")
folder, stages = os.path.abspath(sys.argv[1]), [word for word in sys.argv[2:] if not word.startswith("--")]
if (os.path.realpath(folder) + "/").startswith(LIVE):
    raise SystemExit("this is the checkout")
sha = lambda path: hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.isfile(path) else None
plan, wrong, owner = [], [], {}
for stage in stages:
    held = json.load(open(HOME + stage + "/stage.json", encoding="utf8"))
    for path, base in held["bases"].items():
        text = HOME + stage + "/tree/" + path
        now, new = sha(LIVE + path), sha(text)
        gone = path in (held.get("deletes") or [])
        if now not in (base, new):
            wrong.append(f"{stage}: live moved: {path}")
        if new is None and not gone:
            wrong.append(f"{stage}: no text: {path}")
        if path in owner:
            wrong.append(f"{path} stands in {owner[path]} and {stage}")
        owner[path] = stage
        plan.append((stage, path, text, gone, now == new, os.path.isfile(os.path.join(folder, path))))
for stage, path, _, gone, landed, there in plan:
    print(f"{stage[:24]} | {'deleted' if gone else 'landed already' if landed else 'over live'} | {'in the folder' if there else 'NEW in the folder'} | …{path[-90:]}")
if wrong:
    raise SystemExit("nothing written:\n  " + "\n  ".join(wrong))
if "--check" not in sys.argv:
    for _, path, text, gone, _, _ in plan:
        target = os.path.join(folder, path)
        if gone:
            if os.path.lexists(target):
                os.remove(target)
            continue
        os.makedirs(os.path.dirname(target), exist_ok=True)
        shutil.copyfile(text, target + ".new")
        os.replace(target + ".new", target)
    json.dump({path: {"stage": stage, "sha256": sha(text)} for stage, path, text, _, _, _ in plan}, open(folder + ".overlay.json", "w", encoding="utf8"), ensure_ascii=False, indent=1)
    print("written:", len(plan))
