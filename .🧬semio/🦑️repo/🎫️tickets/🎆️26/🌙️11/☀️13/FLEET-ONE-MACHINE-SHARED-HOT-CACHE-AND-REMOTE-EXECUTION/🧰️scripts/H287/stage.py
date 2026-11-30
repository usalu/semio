import sys, os, json, shutil, hashlib
ROOT = "/Users/ueli/Documents/semio"
def sha(p):
    return hashlib.sha256(open(p, "rb").read()).hexdigest()
def add(stage, rel, derive_from=None):
    tree = os.path.join(stage, "tree", rel)
    meta = os.path.join(stage, "stage.json")
    data = json.load(open(meta)) if os.path.exists(meta) else None
    if data is None:
        raise SystemExit("init first")
    if rel in data["bases"]:
        return
    src = derive_from or os.path.join(ROOT, rel)
    os.makedirs(os.path.dirname(tree), exist_ok=True)
    shutil.copyfile(src, tree)
    data["bases"][rel] = sha(src)
    os.makedirs(os.path.join(stage, "base"), exist_ok=True)
    shutil.copyfile(src, os.path.join(stage, "base", data["bases"][rel]))
    json.dump(data, open(meta, "w"), indent=1, ensure_ascii=False)
def init(stage, id_, lane, title, after):
    os.makedirs(stage, exist_ok=True)
    meta = os.path.join(stage, "stage.json")
    if not os.path.exists(meta):
        json.dump({"version": 1, "id": id_, "lane": lane, "title": title, "bases": {}, "deletes": [], "after": after}, open(meta, "w"), indent=1, ensure_ascii=False)
if __name__ == "__main__":
    c = sys.argv[1]
    if c == "init":
        init(sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5], sys.argv[6:])
    elif c == "add":
        for rel in sys.argv[3:]:
            add(sys.argv[2], rel)
