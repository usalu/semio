"""🧱️ Creates or extends a landing stage: `python3 -I <this> <stage-name> <title> <path>...` from the repository root copies each live file to base/ and tree/ and records its base digest; a missing live file is recorded as new."""
import hashlib, json, os, shutil, sys
name, title, paths = sys.argv[1], sys.argv[2], sys.argv[3:]
folder = os.path.expanduser(f"~/.local/share/semio/{name}-stage")
manifest = os.path.join(folder, "stage.json")
stage = json.load(open(manifest)) if os.path.exists(manifest) else {"version": 1, "id": f"{name}-stage", "lane": "agent", "title": title, "bases": {}, "deletes": []}
for path in paths:
    if path in stage["bases"]:
        continue
    for part in ("base", "tree"):
        os.makedirs(os.path.join(folder, part, os.path.dirname(path)), exist_ok=True)
    if os.path.exists(path):
        stage["bases"][path] = hashlib.sha256(open(path, "rb").read()).hexdigest()
        shutil.copyfile(path, os.path.join(folder, "base", path))
        shutil.copyfile(path, os.path.join(folder, "tree", path))
    else:
        stage["bases"][path] = None
json.dump(stage, open(manifest, "w"), indent=1, ensure_ascii=False)
print(folder)
