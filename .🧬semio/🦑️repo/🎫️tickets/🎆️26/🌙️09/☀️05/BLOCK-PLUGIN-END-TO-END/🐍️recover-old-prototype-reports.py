from pathlib import Path
import hashlib,json,os,re,shutil,stat,subprocess
root=Path.home()/'.l/3f08/x/p-16c1dec9/m'
source=root/'cargo/prototype/captures'
archive=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END")/'🗑️generated/cache-recovery/prototype-compiler-reports'
stage=archive.with_name(archive.name+'.stage')
cutoff=1797955200
assert source.resolve()==source and source.stat().st_dev!=archive.parent.stat().st_dev
def identity(path):
 s=path.lstat()
 assert stat.S_ISREG(s.st_mode) and s.st_nlink==1 and s.st_mtime<cutoff and s.st_size<10*1024**2
 return (s.st_dev,s.st_ino,s.st_size,s.st_ctime_ns,s.st_mtime_ns)
def digest(path):
 with path.open('rb') as f: return hashlib.file_digest(f,'sha256').hexdigest()
def unused():
 r=subprocess.run(['/usr/sbin/lsof','-Fn','+d',str(source)],capture_output=True,check=False)
 assert r.returncode==1 and not r.stdout,(r.returncode,r.stdout,r.stderr)
files=[p for p in sorted(source.iterdir()) if re.fullmatch(r'cargo-unit-provenance-cargo-artifacts-[A-Za-z0-9]+[.]json',p.name) and p.lstat().st_mtime<cutoff]
assert 40<=len(files)<=70
unused()
rows={}
stage.mkdir()
for p in files:
 rows[p]=identity(p)
 data=json.loads(p.read_bytes())
 assert isinstance(data.get('schema'),str) and isinstance(data.get('manifest'),str) and isinstance(data.get('units'),list) and isinstance(data.get('builtAtMs'),int),p
 dst=stage/p.name
 shutil.copy2(p,dst)
 assert digest(p)==digest(dst) and identity(p)==rows[p],p
unused()
for p in files: assert identity(p)==rows[p],p
stage.rename(archive)
before=shutil.disk_usage(root).free
for p in files:
 assert identity(p)==rows[p],p
 detached=p.with_name('.block-headroom-'+p.name)
 assert not detached.exists(),detached
 p.rename(detached)
 detached.unlink()
print(f'{len(files)} archived closed prototype reports; compiler bytes free {before} → {shutil.disk_usage(root).free}',flush=True)
