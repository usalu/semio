import json,sys,subprocess
for o in sys.argv[1:]:
    p=subprocess.run(["repo","fleet","mesh","call",o,"status","--json"],capture_output=True)
    t=[l for l in p.stdout.decode("utf8","replace").splitlines() if l.startswith("{")]
    if not t: print(o,"NO ANSWER",p.stderr.decode("utf8","replace")[-200:]); continue
    d=json.loads(t[0]);r=d.get("result")
    if not r: print(o,"ERR",str(d)[:300]); continue
    b=r["boot"];f=b["facts"] or {}
    g=lambda k:(f.get(k) or {}).get("ageMs")
    print(o,"pid",r["replicaPid"],"phase",b["state"]["phase"],b["state"].get("lastOutcome"),"| health",g("health"),"status",g("status"),"ckpt",g("checkpoint"),"ready",bool(f.get("ready")),"daemon",(b.get("daemon") or {}).get("pid"),"| shim",(b.get("shim") or {}).get("text","")[20:200].replace("/Users/ueli/",""))
