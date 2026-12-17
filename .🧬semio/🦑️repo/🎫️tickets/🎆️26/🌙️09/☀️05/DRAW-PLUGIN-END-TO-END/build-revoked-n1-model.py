from pathlib import Path
import json,subprocess,os,sys
root=Path.cwd(); ticket=Path(__file__).parent; lane=ticket/'🗑️generated/n1/debug/build/a'; out=ticket/'🗑️generated/n1-draw'; out.mkdir(parents=True,exist_ok=True)
index={}
for f in lane.glob('*/fingerprint/lib-*.json'):
 marker=f.with_suffix('')
 if marker.exists(): index[(f.name[4:-5],int.from_bytes(bytes.fromhex(marker.read_text()),'little'))]=f
stack=[next(lane.glob('7ee3be47f77c12e7/fingerprint/lib-*.json')),next(lane.glob('c049b2e76a5c6a68/fingerprint/lib-*.json'))]; chosen={};seen=set()
while stack:
 f=stack.pop()
 if f in seen:continue
 seen.add(f);chosen.setdefault(f.name[4:-5],set()).add(f.parts[-3])
 for _,name,_,fingerprint in json.loads(f.read_text())['deps']:
  x=index.get((name,fingerprint))
  if x:stack.append(x)
def artifact(name):
 ids=chosen.get(name,set())
 if name=='protocol': ids={'a2ce11688d5e6e29'}
 if name=='syn': ids={'9e35054ce2f75f80'}
 if name=='serde': ids={'a902e48b691d4d54'}
 if name=='serde_json': ids={'f02f1cc8e28e2438'}
 if len(ids)!=1:
  all_ids={x.parts[-3] for x in lane.glob('*/out/lib'+name+'-*')}
  if len(all_ids)!=1: raise RuntimeError(f'ambiguous or missing {name}: closure={ids}, all={all_ids}')
  ids=all_ids
 x=next(iter(ids));matches=list((lane/x/'out').glob('lib'+name+'-'+x+'.rlib'))+list((lane/x/'out').glob('lib'+name+'-'+x+'.dylib'))
 if len(matches)!=1:raise RuntimeError(f'no link artifact for {name}: {matches}')
 return matches[0].resolve()
import tomllib
manifest=Path(sys.argv[1]).resolve(); data=tomllib.loads(manifest.read_text()); name=data.get('lib',{}).get('name',data['package']['name'].replace('-','_')); is_macro=data.get('lib',{}).get('proc-macro',False); source=(manifest.parent/data['lib'].get('path','src/lib.rs')).resolve()
deps=[]
for alias,opts in data.get('dependencies',{}).items():
 if isinstance(opts,dict) and opts.get('optional'):continue
 actual=opts.get('package',alias) if isinstance(opts,dict) else alias
 depname={'semio-framework-pack':'pack','semio-framework-replication':'protocol'}.get(actual,actual.replace('-','_'))
 depalias=depname if alias==actual else alias.replace('-','_')
 deps.append((depalias,depname))
rustc=subprocess.check_output(['rustup','which','--toolchain','nightly-2026-07-20','rustc'],text=True).strip()
args=[rustc,'--crate-name',name,'--edition=2021','--crate-type='+('proc-macro' if is_macro else 'rlib'),str(source),'-Awarnings','--emit='+('link' if is_macro else 'link,metadata'),'--out-dir',str(out.resolve())]
if is_macro:args+=['--extern','proc_macro']
for alias,dep in deps:
 built=out/('lib'+dep+'.rlib'); dynamic=out/('lib'+dep+'.dylib'); a=built.resolve() if built.exists() else dynamic.resolve() if dynamic.exists() else artifact(dep); m=a.with_suffix('.rmeta')
 if m.exists(): args+=['--extern',alias+'='+str(m)]
 args+=['--extern',alias+'='+str(a)]
for d in lane.glob('*/out'):args+=['-L','dependency='+str(d.resolve())]
args+=['-L','dependency='+str(out.resolve())]
print('building',name,flush=True); print('deps',deps,flush=True)
sys.exit(subprocess.call(args,env={**os.environ,'CARGO_MANIFEST_DIR':str(manifest.parent)}))
