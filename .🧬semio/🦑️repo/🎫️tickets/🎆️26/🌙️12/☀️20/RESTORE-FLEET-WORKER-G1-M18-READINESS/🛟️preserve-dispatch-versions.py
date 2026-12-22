from pathlib import Path
import base64, hashlib, json, os, subprocess, uuid

path="🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs"
base=Path.home()/"Library/Application Support/semio/recovery"
backup=base/("g1-m18-dispatch-versions-"+uuid.uuid4().hex[:12]); backup.mkdir(mode=0o700)
records=[]; errors=[]
def keep(origin,data,expected=None):
    sha=hashlib.sha256(data).hexdigest()
    if expected is not None and sha!=expected: raise ValueError("peer digest mismatch")
    file=backup/sha
    if not file.exists():
        fd=os.open(file,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
        with os.fdopen(fd,"wb") as out: out.write(data); out.flush(); os.fsync(out.fileno())
    if hashlib.sha256(file.read_bytes()).hexdigest()!=sha: raise ValueError("backup mismatch")
    records.append({"origin":origin,"path":path,"sha256":sha,"bytes":len(data)})
    print(origin,sha,len(data),flush=True)
local=Path(path); before=local.stat(); data=local.read_bytes(); after=local.stat()
if (before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns)!=(after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns): raise SystemExit("local file changed during capture")
keep("g1-m18",data)
for origin in ("g1-m01","g1-m14","g1-m12"):
    try:
        cmd=["/usr/local/bin/repo","fleet","mesh","call",origin,"read","--input="+json.dumps({"paths":[path]},ensure_ascii=False),"--json"]
        p=subprocess.run(cmd,capture_output=True,text=True,timeout=45,env=os.environ)
        if p.returncode: raise RuntimeError("gate exit "+str(p.returncode))
        value=json.loads(p.stdout[p.stdout.find("{"):]); rows=value["result"]["rows"]
        if not value.get("ok") or len(rows)!=1 or rows[0].get("error"): raise ValueError("peer read refused")
        row=rows[0]; data=base64.b64decode(row["base64"],validate=True)
        if len(data)!=row["bytes"]: raise ValueError("peer size mismatch")
        keep(origin,data,row["sha256"])
    except Exception as error:
        errors.append({"origin":origin,"error":type(error).__name__+": "+str(error)})
        print(origin,"unavailable",type(error).__name__,flush=True)
with (backup/"manifest.json").open("x") as out:
    os.fchmod(out.fileno(),0o600); json.dump({"version":1,"records":records,"errors":errors},out,ensure_ascii=False); out.flush(); os.fsync(out.fileno())
for directory in (backup,base):
    fd=os.open(directory,os.O_RDONLY)
    try: os.fsync(fd)
    finally: os.close(fd)
report=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M18-READINESS")/("📝️dispatch-peer-"+backup.name[-12:]+".md")
report.write_text("# Dispatcher Versions\n\nRead-only peer and stable local captures were verified and saved to `"+str(backup)+"`. These are point-in-time versions on the same physical device, not convergence proof. No peer path was changed.\n\n"+"\n".join("- `"+r["origin"]+"`: `"+r["sha256"]+"` ("+str(r["bytes"])+" bytes)" for r in records)+"\n\n"+"\n".join("- `"+r["origin"]+"`: "+r["error"] for r in errors)+"\n")
print("backup",backup,flush=True)
