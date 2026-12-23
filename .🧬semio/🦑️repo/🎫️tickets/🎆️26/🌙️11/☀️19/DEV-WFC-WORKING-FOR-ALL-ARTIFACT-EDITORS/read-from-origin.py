"""read.py <origin> <out>: fetches the paths on stdin into <out>, checked against their digests, and prints each diff"""
import base64,difflib,hashlib,json,os,subprocess,sys
o,out=sys.argv[1:3]; paths=[l.strip() for l in sys.stdin if l.strip()]
for i in range(0,len(paths),8):
    r=subprocess.run(["repo","fleet","mesh","call",o,"read","--input=-","--json"],input=json.dumps({"paths":paths[i:i+8]}),capture_output=True,text=True,timeout=90)
    for row in json.loads(r.stdout.strip().splitlines()[0])["result"]["rows"]:
        if "base64" not in row: print("NOT READABLE",row.get("path")); continue
        d=base64.b64decode(row["base64"]); assert hashlib.sha256(d).hexdigest()==row["sha256"]
        q=os.path.join(out,row["path"]); os.makedirs(os.path.dirname(q),exist_ok=True); open(q,"wb").write(d)
        old=open(row["path"],encoding="utf-8",errors="replace").read().splitlines() if os.path.exists(row["path"]) else []
        ch=[l for l in difflib.unified_diff(old,d.decode("utf-8","replace").splitlines(),lineterm="",n=0) if l[:1] in "+-" and l[:3] not in("+++","---")]
        print("#####",row["path"][-95:],"+%d -%d"%(sum(l[0]=="+" for l in ch),sum(l[0]=="-" for l in ch)))
        for l in ch[:int(os.environ.get("SHOW","12"))]: print("   ",l[:260])
