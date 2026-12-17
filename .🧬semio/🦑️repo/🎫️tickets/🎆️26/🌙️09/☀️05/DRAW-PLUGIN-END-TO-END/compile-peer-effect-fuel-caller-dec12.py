"""🔬 Rebuild fixture dependencies against the staged StepContext identity."""
from pathlib import Path
import os,re,subprocess,sys
root=Path.cwd();ticket=Path(sys.argv[1]).resolve();out=ticket/('🗑️generated/peer-context-baseline' if os.environ.get('CONTEXT_BASELINE')=='1' else '🗑️generated/peer-context-candidate');base=root/'.cache/b/r/m/u/l/p43afb/debug/build'
rust=['repo','tools','exec','--light','rustc','--'];rsp=(ticket/'🗑️generated/draw-worker-real.rsp').read_text().splitlines();search=[token for i,v in enumerate(rsp[:-1]) if v=='-L' for token in ('-L',rsp[i+1])]+['-L','dependency='+str(out)]
overrides={'semio_framework_job_context_step':out/'libsemio_framework_job_context_step.rlib'}
crates=[('semio_framework_job_context','🧰️framework/🔨️modules/🧵️job/⏱️context/📦️packages/🦀️rust/Cargo.toml','🧰️framework/🔨️modules/🧵️job/⏱️context/🪟️facade/🦀️.rs'),('semio_framework_job_native_turn','🧰️framework/🔨️modules/🧵️job/🛬️receiving/🎟️native-turn/📦️packages/🦀️rust/Cargo.toml','🧰️framework/🔨️modules/🧵️job/🛬️receiving/🎟️native-turn/🦀️.rs'),('semio_framework_job_testing_caller','🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️testing/🎟️caller/📦️packages/🦀️rust/Cargo.toml','🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️testing/🎟️caller/🦀️.rs')]
for crate,m,s in crates:
 if os.environ.get('REUSE_FACADE')=='1' and crate in ('semio_framework_job_context','semio_framework_job_native_turn'):
  path=out/('lib'+crate+'.rlib');assert path.exists();overrides[crate]=path;continue
 manifest=root/m;src=root/s;deps=re.findall(r'^([a-zA-Z0-9_-]+)\s*=',manifest.read_text().split('[dependencies]',1)[1].split('\n[',1)[0],re.M);found=[]
 for artifact in (base/crate.replace('_','-')).glob('*/out/*.rmeta'):
  symbols=subprocess.run(rust+['-Zls=all',str(artifact)],capture_output=True,text=True,check=True).stdout
  names={key:base/key.replace('_','-')/identifier/'out'/f'lib{key}-{identifier}.rmeta' for key,identifier in re.findall(r'^\d+ (\w+)-([0-9a-f]+) hash ',symbols,re.M)}
  names['serde_json']=base/'serde_json/f02f1cc8e28e2438/out/libserde_json-f02f1cc8e28e2438.rmeta'
  resolved={}
  for dep in deps:
   key=dep.replace('-','_');path=overrides.get(key,names.get(key));
   if path is None:
    print('missing',crate,key,flush=True);break
   if not path.exists():path=next((x for x in (path.with_suffix('.dylib'),path.with_suffix('.so'),path.with_suffix('.dll')) if x.exists()),None)
   if path is None:
    print('missing artifact',crate,key,flush=True);break
   resolved[key]=path
  else:found.append((artifact,resolved))
 if not found:raise RuntimeError('no metadata covers dependencies of '+crate)
 artifact,resolved=found[0];args=list(search)
 for key,path in resolved.items():
  args+=['--extern',f'{key}={path}'];rlib=path.with_suffix('.rlib')
  if path.suffix=='.rmeta' and rlib.exists():args+=['--extern',f'{key}={rlib}']
 response=out/(crate+'.rsp');response.write_text('\n'.join(args)+'\n');code=src.read_text();
 if crate=='semio_framework_job_testing_caller':
  anchor='impl OriginalJobFixtureCaller{'
  assert code.count(anchor)==1
  code=code.replace(anchor,anchor+'\n pub fn fixture_succeed_return_stock(&self,grant:RetainedCloneGrant,fuel:u64)->Result<(),ValueError>{self.parent.as_ref().expect("fixture parent").succeed_return_stock(grant,fuel)}',1)
 code=re.sub(r'#\[path\s*=\s*"([^"]+)"\]',lambda m:'#[path = "'+str(src.parent/m.group(1))+'"]',code)
 dest=out/('lib'+crate+'.rlib');cmd=rust+['--edition=2021','--crate-name',crate,'--crate-type=lib','-A','warnings','--emit=link','-C','debuginfo=0','--cfg','feature="testkit"','-o',str(dest),'-','@'+str(response)]
 print('compile',crate,'from',artifact,flush=True);subprocess.run(cmd,input=code,text=True,check=True,env={**os.environ,'TMPDIR':str(out)});overrides[crate]=dest
print('coherent fixture dependency candidates built')
