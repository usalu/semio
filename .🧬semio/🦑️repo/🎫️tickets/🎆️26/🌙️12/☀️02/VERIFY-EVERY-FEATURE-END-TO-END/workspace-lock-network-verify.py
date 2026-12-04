from pathlib import Path
import os,subprocess,tomllib,hashlib
root=Path.cwd()
ticket=next(root.glob('.*semio/*repo/*tickets/*26/*12/*02/VERIFY-EVERY-FEATURE-END-TO-END'))
report=ticket/'workspace-lock-metadata-refresh.md'
paths=['Cargo.toml','🧰️framework/Cargo.toml','✏️s/🔌️plugins/🗒️note/🏭️bridge/Cargo.toml']
env=os.environ.copy();env['CARGO_HOME']='J:/t/codex-stage3d-cargo';env['CARGO_CACHE_AUTO_CLEAN_FREQUENCY']='never';env['CARGO_BUILD_RUSTC']='C:/Users/Ueli/.rustup/toolchains/nightly-2026-07-20-x86_64-pc-windows-msvc/bin/rustc.exe';env['RUSTC']=env['CARGO_BUILD_RUSTC']
def index(data):return {(x['name'],x['version'],x.get('source','')):x for x in tomllib.loads(data.decode('utf-8-sig'))['package']}
def run(path,offline,locked):
 cmd=['repo','tools','exec','--light','cargo','--','--config','build.rustc-wrapper=""','metadata','--format-version','1','--manifest-path',str(path)]
 if offline:cmd.append('--offline')
 if locked:cmd.append('--locked')
 return subprocess.run(cmd,env=env,capture_output=True,encoding='utf-8',errors='replace')
for name in paths:
 m=(root/name).resolve();lock=m.with_name('Cargo.lock')
 print('Network metadata',name,flush=True)
 before=lock.read_bytes(); a=index(before); digest=lambda b:hashlib.sha256(b).hexdigest()
 online=run(m,False,True)
 if lock.read_bytes()!=before:
  result='Lock changed during locked network operation; refusing further writes.'
 elif online.returncode and 'lock file' in online.stderr and '--locked' in online.stderr:
  assert lock.read_bytes()==before
  online=run(m,False,False)
  result='Unlocked network resolution exit '+str(online.returncode)+'. '
 else:result='Locked network metadata exit '+str(online.returncode)+'. '
 after=lock.read_bytes();b=index(after)
 if online.returncode:
  result+='Error: '+online.stderr[-1400:]
 else:
  verify=run(m,True,True)
  changes=[]
  for k in sorted(a.keys()&b.keys()):
   old=set(a[k].get('dependencies',[]));new=set(b[k].get('dependencies',[]))
   if old!=new:changes.append((k[0],sorted(old-new),sorted(new-old)))
  result+='Before '+digest(before)+'; after '+digest(after)+'. Added '+repr(sorted(b.keys()-a.keys()))+'; removed '+repr(sorted(a.keys()-b.keys()))+'; edges '+repr(changes)+'. Locked offline exit '+str(verify.returncode)+'; lock unchanged '+str(lock.read_bytes()==after)+'.'
  if verify.returncode:result+=' '+verify.stderr[-1400:]
 print(result,flush=True)
 with report.open('a',encoding='utf-8') as f:f.write('\n## Network recheck '+name+'\n\n'+result+'\n')
