from pathlib import Path
import hashlib,shutil,stat,subprocess
root=Path.home()/'.l/3f08/x/p-16c1dec9/m'
source=root/'b/p/semio-cargo-provenance'
archive=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END")/'🗑️generated/cache-recovery/prototype-compiler-reports'
assert source.resolve()==source and source.stat().st_dev!=archive.stat().st_dev
def identity(path):
 s=path.lstat()
 assert stat.S_ISREG(s.st_mode) and s.st_nlink==1 and s.st_mtime<1797955200
 return (s.st_dev,s.st_ino,s.st_size,s.st_ctime_ns,s.st_mtime_ns)
def digest(path):
 with path.open('rb') as f: return hashlib.file_digest(f,'sha256').hexdigest()
def unused():
 r=subprocess.run(['/usr/sbin/lsof','-Fn','+d',str(source)],capture_output=True,check=False)
 assert r.returncode==1 and not r.stdout,(r.returncode,r.stdout,r.stderr)
unused()
verified={}
for snapshot in sorted(archive.iterdir()):
 p=source/snapshot.name
 row=identity(p)
 assert row[2]==snapshot.stat().st_size and digest(p)==digest(snapshot) and identity(p)==row,p
 verified[p]=row
assert len(verified)==57
unused()
for p,row in verified.items(): assert identity(p)==row
before=shutil.disk_usage(root).free
for p,row in verified.items():
 assert identity(p)==row,p
 detached=p.with_name('.block-headroom-'+p.name)
 assert not detached.exists(),detached
 p.rename(detached)
 detached.unlink()
print(f'{len(verified)} archived report cache copies retired; compiler bytes free {before} → {shutil.disk_usage(root).free}',flush=True)
