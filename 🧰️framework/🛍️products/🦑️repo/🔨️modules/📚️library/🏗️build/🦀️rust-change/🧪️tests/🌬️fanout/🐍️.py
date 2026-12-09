import json,sys
"""Independent recomputation of the Rust gate fan-out from the language-agnostic fixture: groups are slices of at most `groupCrates` crates of one workspace (touched crates apart from the dependents, workspaces in name order), and the decision follows from the crate count against the cap and the group count against workers x rounds. The TypeScript planner must give the same answers."""
document=json.load(open(sys.argv[1]))
base=document["policy"]
rules=base
def slices(counts,rules=base):
    out=[]
    for workspace in sorted(counts):
        left=counts[workspace]
        while left>0:
            out.append({"workspace":workspace,"size":min(left,rules["groupCrates"])});left-=rules["groupCrates"]
    return out
def decide(case):
    rules=dict(base);rules.update(case.get("policy",{}))
    groups=slices(case["touched"],rules)+slices(case["dependents"],rules)
    crates=sum(case["touched"].values())+sum(case["dependents"].values())
    bound=rules["workers"]*rules["rounds"]
    kind="inline" if crates<=rules["maximumCrates"] else "fanout" if len(groups)<=bound else "refused"
    return {"groups":groups,"kind":kind,"crates":crates,"maximumGroups":bound,"maximumCrates":bound*rules["groupCrates"]}
def bound(free):
    room=base["capMegabytes"] if free is None else min(base["capMegabytes"],free)
    return max(base["groupCrates"],room//base["crateMegabytes"])
def batches(row):
    limit=bound(row["free"]);keyed={}
    for at,group in enumerate(row["groups"]):
        keyed.setdefault((group["workspace"],group.get("family",""),group["phase"]),[]).append(at)
    runs=[]
    for key in sorted(keyed):
        current=[];size=0
        for at in keyed[key]:
            if current and size+row["groups"][at]["crates"]>limit:
                runs.append(current);current=[];size=0
            current.append(at);size+=row["groups"][at]["crates"]
        if current: runs.append(current)
    return {"bound":limit,"runs":runs}
print(json.dumps({"cases":{case["id"]:decide(case) for case in document["cases"]},"batches":{row["id"]:batches(row) for row in document["batches"]}}))
