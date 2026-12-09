import hashlib, json, os, sys

def measure(root, members):
    files = []
    def walk(path):
        if os.path.islink(path) or not os.path.exists(path): return False
        if os.path.isfile(path):
            data = open(path, "rb").read()
            files.append({"path": os.path.relpath(path, root).replace(os.sep, "/"), "sha256": hashlib.sha256(data).hexdigest(), "bytes": len(data)})
            return True
        if not os.path.isdir(path): return False
        any_ = False
        for name in sorted(os.listdir(path)): any_ = walk(os.path.join(path, name)) or any_
        return any_
    for member in members:
        if not walk(os.path.join(root, member)): return None
    return sorted(files, key=lambda row: row["path"].encode())

def digest(base, roots):
    skip = {".git", "node_modules", "target", "dist", "🗑️generated"}
    h = hashlib.sha256()
    def walk(directory):
        for entry in sorted(os.listdir(directory), key=lambda n: n.encode()):
            if entry in skip: continue
            path = os.path.join(directory, entry)
            if os.path.isdir(path) and not os.path.islink(path): walk(path)
            else:
                data = open(path, "rb").read()
                h.update(("%s\0%d\0%s\n" % (os.path.relpath(path, base).replace(os.sep, "/"), os.lstat(path).st_size, hashlib.sha256(data).hexdigest())).encode())
    for root in roots:
        try: walk(root)
        except OSError: h.update(("%s\0missing\n" % os.path.relpath(root, base).replace(os.sep, "/")).encode())
    return h.hexdigest()

def specs(jobs, outputs):
    by = {j["id"]: j for j in jobs}
    ref = lambda r: r[4:] if r.startswith("job:") else r
    def gated_direct(job):
        out = set()
        def walk(row):
            for r in row["after"]:
                p = by.get(ref(r))
                if p is None: continue
                if p["id"] in outputs: out.add(p["id"])
                else: walk(p)
        walk(job)
        return sorted(out)
    def ungated_roots(job):
        seen = set()
        def walk(row):
            for r in row["after"]:
                p = by.get(ref(r))
                if p is not None and p["id"] not in seen:
                    seen.add(p["id"]); walk(p)
        walk(job)
        return [by[i]["cwd"] for i in seen if i not in outputs]
    rows = []
    for j in jobs:
        if j["id"] in outputs:
            rows.append({"id": j["id"], "after": gated_direct(j), "roots": sorted(set([j["cwd"]] + ungated_roots(j)))})
    return sorted(rows, key=lambda r: r["id"])

if __name__ == "__main__":
    if "--digest" in sys.argv:
        request = json.load(sys.stdin)
        print(json.dumps(digest(request["base"], request["roots"])))
    elif "--measure" in sys.argv:
        request = json.load(sys.stdin)
        print(json.dumps(measure(request["root"], request["members"])))
    elif "--stdin" in sys.argv:
        print(json.dumps([specs(x["jobs"], x["outputs"]) for x in json.load(sys.stdin)]))
    else:
        jobs = [{"id": "a", "cwd": "x", "after": []}, {"id": "b", "cwd": "y", "after": ["job:a"]}, {"id": "c", "cwd": "z", "after": ["b"]}]
        assert specs(jobs, ["c"]) == [{"id": "c", "after": [], "roots": ["x", "y", "z"]}]
        assert specs(jobs, ["a", "c"]) == [{"id": "a", "after": [], "roots": ["x"]}, {"id": "c", "after": ["a"], "roots": ["y", "z"]}]
        print("release-jobs oracle: 2 cases ok")
