import json,sys

def plan(f):
    if f["platform"]!="darwin":return ["native",[],None]
    if f["image"]=="other":return ["refused",[],"unsafe-image"]
    if f["root"]=="other":return ["refused",[],"unsafe-root"]
    move=f["image"]=="absent" and f["legacy"]=="file" and not f["reset"]
    if f["root"]=="mounted":
        if f["image"]=="bundle":return ["ready",[],None]
        return ["change",["stage-image","migrate"],None] if move else ["refused",[],"foreign-mount"]
    clear=["quarantine-root"] if f["root"]=="populated" else ["remove-root"] if f["root"]=="empty" else []
    if move:return ["change",clear+["attach-legacy","stage-image","migrate"],None]
    return ["change",clear+(["create-image"] if f["image"]=="absent" else [])+["attach"],None]

print(json.dumps({"plans":[plan(f) for f in json.load(open(sys.argv[1]))["facts"]]}))
