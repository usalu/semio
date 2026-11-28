import json,sys,re
sys.stdout.reconfigure(errors="replace")
full=len(sys.argv)>2
for l in open(sys.argv[1]):
    r=json.loads(l);print("##",r["file"][-70:],r["kind"],r.get("origin"),r.get("status"),"pass",r.get("pass"),"fail",r.get("fail"),r.get("reason") or "",r.get("detail") or "")
    t=r.get("tail") or ""
    pat=r"(?m)^[^\n]*(?:error:|Error:|\(fail\))[^\n]{0,260}"
    for m in list(dict.fromkeys(re.findall(pat,t)))[:(30 if full else 6)]: print("    ",m[:320])
