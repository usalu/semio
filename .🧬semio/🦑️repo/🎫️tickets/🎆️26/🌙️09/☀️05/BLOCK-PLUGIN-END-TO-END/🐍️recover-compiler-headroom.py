from pathlib import Path
import hashlib,json,os,shutil,stat,subprocess,sys
source=Path.home()/'.l/3f08/x/p-16c1dec9/m/published/6d3390d7b4aeb20c3436/prototype'
target=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END")/'🗑️generated/cache-recovery/prototype-semio-os-mcp'
names=['.semio-artifact.json','semio-os-mcp','semio-os-mcp.sources.json']
owner='🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🦀️rust/Cargo.toml'
def identity(p):
 s=p.lstat()
 assert stat.S_ISREG(s.st_mode) and s.st_nlink==1 and s.st_mtime<1798243200,(p,s)
 return (s.st_dev,s.st_ino,s.st_size,s.st_ctime_ns,s.st_mtime_ns)
def validate():
 os.kill(62825,0)
 assert source.resolve()==source and stat.S_ISDIR(source.lstat().st_mode)
 assert source.stat().st_dev!=target.parent.stat().st_dev
 assert sorted(p.name for p in source.iterdir())==names
 assert json.loads((source/names[0]).read_text())['owner']==owner
 assert (source/names[1]).stat().st_size==452038912
 for args in (['+d',str(source)],[str(source/names[1])]):
  result=subprocess.run(['/usr/sbin/lsof','-Fn',*args],capture_output=True,check=False)
  assert result.returncode==1 and not result.stdout,(result.returncode,result.stdout,result.stderr)
 return {n:identity(source/n) for n in names}
def digest(p):
 with p.open('rb') as f: return hashlib.file_digest(f,'sha256').hexdigest()
target.parent.mkdir(parents=True,exist_ok=True)
before=validate()
if sys.argv[1]=='archive':
 stage=target.with_name(target.name+'.stage')
 stage.mkdir()
 for n in names:
  shutil.copy2(source/n,stage/n)
  assert digest(source/n)==digest(stage/n),n
 assert validate()==before
 stage.rename(target)
 print('Verified archive:',target,flush=True)
elif sys.argv[1]=='retire':
 assert sorted(p.name for p in target.iterdir())==names
 for n in names: assert digest(source/n)==digest(target/n),n
 assert validate()==before
 free=shutil.disk_usage(source).free
 if free>=4*1024**3:
  print('Compiler volume already has enough headroom:',free,flush=True)
  sys.exit()
 detached=source.with_name('.prototype-block-headroom-'+str(os.getpid()))
 source.rename(detached)
 shutil.rmtree(detached)
 print('Compiler volume free before and after:',free,shutil.disk_usage(source.parent).free,flush=True)
else:
 raise ValueError(sys.argv[1])
