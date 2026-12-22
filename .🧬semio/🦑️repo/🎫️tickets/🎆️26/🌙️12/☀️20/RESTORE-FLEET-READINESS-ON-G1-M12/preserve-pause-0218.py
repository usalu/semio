from pathlib import Path
import hashlib, io, json, os, stat, subprocess, tarfile
root=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-READINESS-ON-G1-M12")
out=root/"🗑️generated"
cutoff=1797819520.137
names=set()
for args in (("ls-files","-z"),("ls-files","--others","--exclude-standard","-z")):
 result=subprocess.run(["repo","tools","exec","--light","git","--",*args],capture_output=True,check=True).stdout
 result=result[(result.index(b"\n")+1 if result.startswith(b"Run ") else 0):result.rfind(b"\0")+1]
 names.update(os.fsdecode(value) for value in result.split(b"\0") if value)
rows=[]
for name in sorted(names):
 if name.startswith(str(root)+"/"):continue
 try:
  st=os.lstat(name)
  if stat.S_ISREG(st.st_mode) and st.st_mtime>=cutoff:rows.append((name,st.st_size,st.st_mtime_ns))
 except OSError:pass
archive=out/"pause-0218-worktree.tar.gz";manifest=out/"pause-0218-worktree.json";captured=[];errors=[]
with tarfile.open(archive,"x:gz") as tar:
 for name,size,mtime in rows:
  try:
   with open(name,"rb") as f:
    before=os.fstat(f.fileno());data=f.read();after=os.fstat(f.fileno())
   info=tarfile.TarInfo(name);info.size=len(data);info.mtime=int(after.st_mtime);info.mode=stat.S_IMODE(after.st_mode);tar.addfile(info,io.BytesIO(data))
   captured.append({"path":name,"size":len(data),"sha256":hashlib.sha256(data).hexdigest(),"stable":before.st_size==after.st_size==len(data) and before.st_mtime_ns==after.st_mtime_ns and before.st_ino==after.st_ino})
  except OSError as error:errors.append({"path":name,"error":str(error)})
with manifest.open("x") as f:json.dump({"cutoff":cutoff,"captured":captured,"errors":errors},f,ensure_ascii=False)
print(json.dumps({"candidates":len(rows),"captured":len(captured),"unstable":sum(not row["stable"] for row in captured),"errors":len(errors),"archiveSha256":hashlib.sha256(archive.read_bytes()).hexdigest()}))
