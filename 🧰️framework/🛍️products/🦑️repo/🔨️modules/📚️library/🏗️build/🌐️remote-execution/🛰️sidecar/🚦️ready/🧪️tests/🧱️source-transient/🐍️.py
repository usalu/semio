import json,re,sys
def transient(lines,root,patterns):
    plain=[re.sub(r"\x1b\[[0-9;]*m","",l) for l in lines]
    for p in patterns:
        if root=="" and "{root}" in p:continue
        e=re.compile(p.replace("{root}",re.escape(root)))
        if any(e.search(l) for l in plain):return True
    return False
def retry(failure,tree,debounce,floor,codes):
    code=failure.get("code")
    if (code!="source-transient" and code not in codes) or failure.get("tree") is None or tree is None or tree["stamp"]==failure["tree"]:return failure["nextAttemptMs"]
    at=failure.get("atMs",0);d=max(at,tree["changedMs"])+debounce
    return min(failure["nextAttemptMs"],d if code=="source-transient" else max(d,at+floor))
a=json.loads(sys.argv[2])
if sys.argv[1]=="classify":print(json.dumps([transient(r["lines"],r["root"],r["patterns"]) for r in a]))
else:print(json.dumps([retry(r["failure"],r["tree"],r["debounce"],r["floor"],r["codes"]) for r in a]))
