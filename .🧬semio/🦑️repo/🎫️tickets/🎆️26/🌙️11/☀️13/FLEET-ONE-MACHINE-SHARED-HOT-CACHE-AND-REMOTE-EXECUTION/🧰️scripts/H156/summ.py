import sys,json,re
for l in open(sys.argv[1]):
    r=json.loads(l); print(r["file"].split("tests/")[1],r["kind"],r.get("origin"),"pass",r.get("pass"),"fail",r.get("fail"),r.get("seconds"),r.get("reason"),str(r.get("detail") or "")[:150])
    for m in re.findall(r"\(fail\)[^\n]*",r.get("tail") or ""): print("  ",m)
    if len(sys.argv)>2: print((r.get("tail") or "")[-int(sys.argv[2]):])
