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
 if len(ids)!=1:
  all_ids={x.parts[-3] for x in lane.glob('*/out/lib'+name+'-*')}
  if len(all_ids)!=1: raise RuntimeError(f'ambiguous or missing {name}: closure={ids}, all={all_ids}')
  ids=all_ids
 x=next(iter(ids));matches=list((lane/x/'out').glob('lib'+name+'-'+x+'.rlib'))+list((lane/x/'out').glob('lib'+name+'-'+x+'.dylib'))
 if len(matches)!=1:raise RuntimeError(f'no link artifact for {name}: {matches}')
 return matches[0].resolve()

import tomllib
packages={}
for base,dirs,files in os.walk(root):
 dirs[:]=[d for d in dirs if not d.startswith('.') and d not in ('node_modules','target','🗑️generated')]
 if 'Cargo.toml' not in files:continue
 f=Path(base)/'Cargo.toml'
 try:j=tomllib.loads(f.read_text()); n=j.get('package',{}).get('name')
 except Exception:continue
 if n:packages[n]=(f,j)
seen_names=set(); order=[]; unresolved=[]
def visit(name):
 if name in seen_names:return
 seen_names.add(name)
 crate=(packages.get(name,(None,{}))[1].get('lib',{}).get('name') or name.replace('-','_')).replace('-','_')
 existing=list(lane.glob('*/out/lib'+crate+'-*.rlib'))+list(lane.glob('*/out/lib'+crate+'-*.dylib'))
 if (out/('lib'+crate+'.rlib')).exists() or (out/('lib'+crate+'.dylib')).exists() or crate in chosen or len(existing)==1:return
 if name not in packages:unresolved.append(name);return
 f,j=packages[name]
 for dep,settings in j.get('dependencies',{}).items():
  if isinstance(settings,dict) and settings.get('optional'):continue
  actual=settings.get('package',dep) if isinstance(settings,dict) else dep
  visit(actual)
 order.append(name)
for n in ['semio-plugin']:visit(n)
(out/'build-order.json').write_text(json.dumps([(n,str(packages[n][0])) for n in order]))
(out/'manifests.json').write_text(json.dumps({n:str(f) for n,(f,j) in packages.items()}))
print('missing local crates',len(order));print('\n'.join(order)); print('unresolved',unresolved)
