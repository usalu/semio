import json,re,sys
"""Independent model of the stuck-operation scan (stdin: {policy, cases}; stdout: findings per case)."""
def duration(units,ms):
    total=max(0,ms//1000);h=total//3600;m=total%3600//60;s=total%60
    if h>0:return f"{h} {units['h']} {m:02d} {units['m']} {s:02d} {units['s']}"
    if m>0:return f"{m} {units['m']} {s:02d} {units['s']}"
    return f"{s} {units['s']}"
def fill(t,v):return re.sub(r"\{(\w+)\}",lambda g:str(v.get(g.group(1),"?")),t)
def scan(policy,case):
    out=[];now=case["now"];alive=set(case["alive"])
    for r in case["records"]:
        st=r["stage"]
        if r["endedAtMilliseconds"] is not None or st is None:continue
        inn=max(0,now-st["enteredAtMilliseconds"]);quiet=max(0,now-r["beatAtMilliseconds"]);over=max(0,inn-st["budgetMilliseconds"])
        state=None
        if quiet>=policy["orphan"] and r["pid"] not in alive:state="orphaned"
        elif inn>st["budgetMilliseconds"]:state="stuck" if quiet>=policy["quiet"] else "slow"
        if state is None:continue
        msg={}
        for lang in("en","de"):
            u={"h":policy["texts"]["unitHour"][lang],"m":policy["texts"]["unitMinute"][lang],"s":policy["texts"]["unitSecond"][lang]}
            v={"operation":r["id"],"kind":r["kind"],"agent":r["agent"],"pid":r["pid"],"stage":st["id"],"inStage":duration(u,inn),"budget":duration(u,st["budgetMilliseconds"]),"quiet":duration(u,quiet)}
            m=fill(policy["texts"][state][lang],v)
            if not st["declared"]:m+=" ("+fill(policy["texts"]["undeclared"][lang],v)+")"
            msg[lang]=m
        out.append({"operation":r["id"],"state":state,"inStageMilliseconds":inn,"overMilliseconds":over,"quietMilliseconds":quiet,"message":msg})
    rank={"orphaned":0,"stuck":1,"slow":2}
    out.sort(key=lambda f:(rank[f["state"]],-f["overMilliseconds"],f["operation"]))
    return out
d=json.load(sys.stdin)
print(json.dumps([scan(d["policy"],c) for c in d["cases"]],ensure_ascii=False))
