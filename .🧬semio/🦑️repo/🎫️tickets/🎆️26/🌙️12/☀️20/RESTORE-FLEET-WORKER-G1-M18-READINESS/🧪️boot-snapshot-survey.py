from pathlib import Path
from concurrent.futures import ThreadPoolExecutor, as_completed
import hashlib, json, os, re, threading, uuid

root=Path("/Volumes/semio-store/v1/bootstrap/code")
relative="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs"
ticket=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M18-READINESS")
base=Path.home()/"Library/Application Support/semio/recovery"; backup=None; lock=threading.Lock(); saved=[]
def scan(name):
    global backup
    folder=root/name; path=folder/"files"/relative
    try:
        with path.open("rb") as f: head=f.read(8192)
        match=re.search(rb"^export const bootVersionV1=(\d+);",head,re.M)
        if not match: return (name,None,"missing-version")
        version=int(match.group(1))
        if version<57:return (name,version,None)
        data=path.read_bytes()
        if len(data)>1024*1024: return (name,version,"oversized")
        seal=json.loads((folder/"sealed.json").read_text()); rows=[x for x in seal.get("files",[]) if x.get("path")==relative]
        if seal.get("digest")!=name or len(rows)!=1 or rows[0].get("bytes")!=len(data) or rows[0].get("sha256")!=hashlib.sha256(data).hexdigest(): return (name,version,"seal-entry-mismatch")
        digest=hashlib.sha256(data).hexdigest()
        with lock:
            if backup is None: backup=base/("g1-m18-boot-snapshots-"+uuid.uuid4().hex[:12]); backup.mkdir(mode=0o700)
            target=backup/digest
            if not target.exists():
                fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
                with os.fdopen(fd,"wb") as f:f.write(data);f.flush();os.fsync(f.fileno())
            if hashlib.sha256(target.read_bytes()).hexdigest()!=digest: raise ValueError("backup mismatch")
            saved.append({"snapshot":name,"version":version,"sha256":digest,"bytes":len(data)})
            print("verified candidate",version,name[:12],digest[:12],flush=True)
        return (name,version,None)
    except FileNotFoundError:return (name,None,"missing")
    except Exception as e:return (name,None,type(e).__name__+": "+str(e)[:120])
names=[e.name for e in os.scandir(root) if re.fullmatch("[0-9a-f]{64}",e.name)]
print("Scanning",len(names),"snapshot names",flush=True); rows=[]
with ThreadPoolExecutor(max_workers=3) as pool:
    for i,future in enumerate(as_completed([pool.submit(scan,name) for name in names]),1):
        rows.append(future.result())
        if i%25==0:print("Scanned",i,"of",len(names),flush=True)
if backup is not None:
    with (backup/"manifest.json").open("x") as f:os.fchmod(f.fileno(),0o600);json.dump({"version":1,"records":saved},f);f.flush();os.fsync(f.fileno())
    for path in (backup,base):
        fd=os.open(path,os.O_RDONLY)
        try:os.fsync(fd)
        finally:os.close(fd)
counts={}
for _,version,error in rows: counts[str(version) if version is not None else error]=counts.get(str(version) if version is not None else error,0)+1
report=["# Boot Snapshot Survey","",f"Read-only survey of {len(names)} retained bootstrap names. Candidate files with version at least 57 were saved only after their bytes matched their own seal entry. This does not prove which payload any peer installed, does not verify each entire seal, and cannot prove absent versions do not exist.","",f"Counts: `{counts}`.",f"Backup: `{backup}`."]
for row in saved:report.append(f"- Version `{row['version']}`, snapshot `{row['snapshot']}`, file `{row['sha256']}` ({row['bytes']} bytes).")
for name,version,error in rows:
    if error not in (None,"missing","missing-version"):report.append(f"- `{name}`: `{error}`")
(ticket/"📝️boot-snapshot-survey.md").write_text("\n".join(report)+"\n")
print("Complete",counts,"candidates",len(saved),flush=True)
