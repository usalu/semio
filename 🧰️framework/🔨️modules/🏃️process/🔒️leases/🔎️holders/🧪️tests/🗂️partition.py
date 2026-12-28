import json,sys

def under(path,root):
    return path==root or path.startswith(root+"/")

BOOKS={"lane.json","product.json","lane.size","lane.builds","lane.ledger",".cargo-store.json","recipe.json",".cargo-lock",".cargo-artifact-lock",".cargo-build-lock","lane.forecast-inodes","fill.jsonl"}
SYSTEM={".DS_Store",".fseventsd",".metadata_never_index",".Spotlight-V100",".Trashes"}

def fresh(tree,quiet):
    since=tree["sinceMinutes"]
    for file in tree["files"]:
        parts=file["path"].split("/");age=max(0,file["ageMinutes"])
        counts=age*60000<quiet if since is None else age<since
        if parts[-1] not in BOOKS and not SYSTEM.intersection(parts) and counts:return file["path"]
    return None

def decide(case,timeout):
    paths=case["paths"]
    if not paths or not all(path.startswith("/") for path in paths) or case["platform"]=="win32" or case["fault"]:
        return "unknown",[]
    by=set()
    for row in case["rows"]:
        if row["pid"] in case["self"]:continue
        if any(under(row["path"],path) for path in paths):by.add("working-directory" if row["fd"]=="cwd" else "open-file")
        elif any(under(row["path"],path+".lock") for path in paths):by.add("lock")
    for path in paths:
        owner=case["locks"].get(path+".lock")
        if owner=="unreadable":return "unknown",[]
        if owner is not None and owner in case["alive"] and owner not in case["self"]:by.add("lock")
    if any("/.cache/" in path for path in paths):
        leases=case["leases"]
        if leases is None:return "unknown",[]
        if any(under(resource[len("native-fixed-image:"):],path) for resource in leases["held"] for path in paths):by.add("lease")
    if by:return "in-use",sorted(by)
    if case["write"]=="cut":return "unknown",[]
    if case["write"]!="quiet":return "in-use",["recent-write"]
    return ("unknown" if case["tookMs"]>timeout else "free"),[]

fixture=json.load(open(sys.argv[1],encoding="utf8"))
print(json.dumps({"cases":[dict(zip(("state","by"),decide(case,fixture["timeoutMs"]))) for case in fixture["cases"]],"trees":[fresh(tree,fixture["quietMs"]) for tree in fixture["trees"]]}))
