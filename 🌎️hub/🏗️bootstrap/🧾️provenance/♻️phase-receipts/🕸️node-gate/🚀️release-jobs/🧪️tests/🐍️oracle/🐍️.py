import json, sys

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
    if "--stdin" in sys.argv:
        print(json.dumps([specs(x["jobs"], x["outputs"]) for x in json.load(sys.stdin)]))
    else:
        jobs = [{"id": "a", "cwd": "x", "after": []}, {"id": "b", "cwd": "y", "after": ["job:a"]}, {"id": "c", "cwd": "z", "after": ["b"]}]
        assert specs(jobs, ["c"]) == [{"id": "c", "after": [], "roots": ["x", "y", "z"]}]
        assert specs(jobs, ["a", "c"]) == [{"id": "a", "after": [], "roots": ["x"]}, {"id": "c", "after": ["a"], "roots": ["y", "z"]}]
        print("release-jobs oracle: 2 cases ok")
