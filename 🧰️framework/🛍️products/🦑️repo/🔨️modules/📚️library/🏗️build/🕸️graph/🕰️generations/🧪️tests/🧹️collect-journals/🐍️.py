import json,sys
def plan(policy,now,case):
    groups=case["groups"];keep=case.get("keepKey");vol=case.get("volume")
    newest=None
    if keep is None and groups:
        newest=groups[0]
        for g in groups:
            if g["newestMs"]>newest["newestMs"]:newest=g
    idle=[g for g in groups if g["key"]!=keep and not (g is newest and g["key"]+".json" in g["files"])]
    age=lambda g:now-g["newestMs"]
    used=None;pressed=False;need=0
    if vol and vol["totalBytes"]>0:
        spent=vol["totalBytes"]-vol["freeBytes"];used=int(spent*10000/vol["totalBytes"]+0.5)
        pressed=used>=policy["highBasisPoints"];need=spent-vol["totalBytes"]*policy["lowBasisPoints"]//10000
    chosen=[g for g in idle if age(g)>policy["retainMilliseconds"]]
    freed=sum(g["bytes"] for g in chosen);aged=len(chosen)
    if pressed:
        pool=sorted([g for g in idle if policy["pressureRetainMilliseconds"]<age(g)<=policy["retainMilliseconds"]],key=lambda g:(-age(g),g["key"]))
        for g in pool:
            if freed>=need:break
            chosen.append(g);freed+=g["bytes"]
    chosen.sort(key=lambda g:(-age(g),g["key"]))
    return {"dead":[g["key"] for g in chosen],"reason":"pressure" if len(chosen)>aged else "age","usedBasisPoints":used}
if __name__=="__main__":
    data=json.load(sys.stdin)
    print(json.dumps({c["id"]:plan(data["policy"],data["nowMs"],c) for c in data["cases"]}))
