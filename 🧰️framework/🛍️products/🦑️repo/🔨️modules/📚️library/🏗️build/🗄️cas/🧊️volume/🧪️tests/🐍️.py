import json,sys

def plan(f):
    if f["platform"]!="darwin":return ["native",[],None]
    if f["image"]=="other":return ["refused",[],"unsafe-image"]
    if f["root"]=="other":return ["refused",[],"unsafe-root"]
    if f["root"]=="mounted":
        return ["ready",[],None] if f["image"]=="file" else ["refused",[],"foreign-mount"]
    if f["root"]=="populated" and not f["reset"]:return ["refused",[],"legacy-store"]
    steps=(["create-image"] if f["image"]=="absent" else [])+["attach"]
    return ["change",(["remove-root"] if f["root"]=="populated" else [])+steps,None]

print(json.dumps({"plans":[plan(f) for f in json.load(open(sys.argv[1]))["facts"]]}))
