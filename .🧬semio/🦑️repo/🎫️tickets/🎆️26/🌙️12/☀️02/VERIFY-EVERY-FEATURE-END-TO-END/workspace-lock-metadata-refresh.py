from pathlib import Path
import os,subprocess,tomllib,hashlib
root=Path.cwd()
ticket=next(root.glob('.*semio/*repo/*tickets/*26/*12/*02/VERIFY-EVERY-FEATURE-END-TO-END'))
report=ticket/'workspace-lock-metadata-refresh.md'
manifest_paths=['Cargo.toml','🧰️framework/Cargo.toml','✏️s/Cargo.toml','✏️s/🔌️plugins/🗒️note/🏭️bridge/Cargo.toml','✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/Cargo.toml']
env=os.environ.copy();env['CARGO_HOME']='J:/t/codex-stage3d-cargo';env['CARGO_CACHE_AUTO_CLEAN_FREQUENCY']='never';env['CARGO_BUILD_RUSTC']='C:/Users/Ueli/.rustup/toolchains/nightly-2026-07-20-x86_64-pc-windows-msvc/bin/rustc.exe';env['RUSTC']=env['CARGO_BUILD_RUSTC']
def index(data):return {(x['name'],x['version'],x.get('source','')):x for x in tomllib.loads(data.decode('utf-8-sig'))['package']}
def run(path,locked):
 cmd=['repo','tools','exec','--light','cargo','--','--config','build.rustc-wrapper=""','metadata','--offline','--format-version','1','--manifest-path',str(path)]
 if locked:cmd.append('--locked')
 return subprocess.run(cmd,env=env,capture_output=True,encoding='utf-8',errors='replace')
report.write_text('# Workspace Lock Metadata Refresh\n\nWriter scan found only locked FEM Cargo owners, and repo claim who reported all five lock paths available. The metadata-only jobs use a separate retained Cargo home and run one at a time; no compiler jobs are started.\n',encoding='utf-8')
for name in manifest_paths:
 m=(root/name).resolve(); lock=m.with_name('Cargo.lock')
 print('Checking',name,flush=True)
 before=lock.read_bytes(); a=index(before); digest=lambda b:hashlib.sha256(b).hexdigest()
 pre=run(m,True)
 if lock.read_bytes()!=before:
  result='Lock changed during locked precheck; refusing to write.'
 elif pre.returncode==0:
  result='Already resolves locked and offline; no write. SHA-256 '+digest(before)
 elif 'lock file' not in pre.stderr or '--locked' not in pre.stderr:
  result='Precheck refused before lock repair: '+pre.stderr[-1000:]
 else:
  assert lock.read_bytes()==before
  update=run(m,False); after=lock.read_bytes()
  if update.returncode:
   result='Offline refresh failed; lock changed='+str(after!=before)+': '+update.stderr[-1000:]
  else:
   b=index(after); removed=sorted(a.keys()-b.keys());added=sorted(b.keys()-a.keys())
   changes=[]
   for k in sorted(a.keys()&b.keys()):
    old=set(a[k].get('dependencies',[]));new=set(b[k].get('dependencies',[]))
    if old!=new: changes.append((k[0],sorted(old-new),sorted(new-old)))
   check=run(m,True); stable=lock.read_bytes()==after
   result='Before SHA-256 '+digest(before)+'; after '+digest(after)+'.\n\nAdded packages: '+repr(added)+'\n\nRemoved packages: '+repr(removed)+'\n\nDependency changes (package, removed, added): '+repr(changes)+'\n\nLocked offline verification exit '+str(check.returncode)+'; lock unchanged '+str(stable)+'.'
   if check.returncode:result+='\n\n'+check.stderr[-1000:]
 print(result,flush=True)
 with report.open('a',encoding='utf-8') as f:f.write('\n## '+name+'\n\n'+result+'\n')
