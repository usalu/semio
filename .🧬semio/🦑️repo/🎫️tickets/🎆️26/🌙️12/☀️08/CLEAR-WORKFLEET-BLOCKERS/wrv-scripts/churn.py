import json,subprocess,os,sys,time
MJ=os.path.expanduser("~/Library/Application Support/semio/fleet/mesh/mesh.mjs")
S="/Users/Shared/semio-store/v1/origins/"
M=["g1-m03","g1-m06","g1-m08","g1-m12","g1-m13","g1-m14","g1-m15","g1-m17","g1-m20"]
out=sys.argv[1];minutes=int(sys.argv[2]);rows=[]
def sample():
    now=int(time.time())
    for m in M+["g1-server"]:
        row={"t":now,"m":m}
        try:
            a=json.load(open(S+m+"/attest.json"));row["digest"]=a.get("daemonDigest","")[:12];row["wall"]=a.get("wallMs");row["incoming"]=(a.get("queue") or {}).get("incoming");row["sync"]=a.get("sync")
        except Exception as e: row["attest"]=str(e)[:40]
        if m!="g1-server":
            r=subprocess.run(["node",MJ,"call",m,"status"],capture_output=True,text=True,timeout=120)
            try:
                d=json.loads(r.stdout.strip().splitlines()[-1])["result"]
                row["replicaPid"]=d["replicaPid"];b=d["boot"] or {};row["daemonPid"]=(b.get("daemon") or {}).get("pid");row["attempts"]=(b.get("state") or {}).get("attempts");row["boot"]=d["bootVersion"]
            except Exception: row["status"]="err"
        rows.append(row)
end=time.time()+minutes*60
while time.time()<end:
    sample();json.dump(rows,open(out,"w"));time.sleep(max(0,60-9))
