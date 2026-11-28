import json,sys,re
for f in sys.argv[1:]:
    try:d=json.load(open(f))
    except Exception as e:print(f.split("/")[-1],"unreadable");continue
    if d.get("kind")!="ran":print(f.split("/")[-1],d.get("kind"),d.get("reason"));continue
    r=d["result"];fl=r["files"][0] if r.get("files") else {}
    print(f.split("/")[-1],d.get("origin"),r["status"],"pass",fl.get("pass"),"fail",fl.get("fail"))
    if r["status"]!="passed":
        t=re.sub(r"\[script\][^\n]*\n","",fl.get("tail",""))
        print(t[-int(__import__("os").environ.get("TAILN","2500")):])
