"""🔬 Builds the staged context-step source against cached sibling artifacts."""
from pathlib import Path
import os,re,subprocess,sys
root=Path.cwd();ticket=Path(sys.argv[1]).resolve();out=ticket/('🗑️generated/context-step-baseline' if os.environ.get('CONTEXT_BASELINE')=='1' else '🗑️generated/context-step-probe');out.mkdir(parents=True,exist_ok=True)
base=root/'.cache/b/r/m/u/l/p43afb/debug/build'
rsp=(ticket/'🗑️generated/draw-worker-real.rsp').read_text().splitlines();search=[token for i,v in enumerate(rsp[:-1]) if v=='-L' for token in ('-L',rsp[i+1])]
rust=['repo','tools','exec','--light','rustc','--'];cache=list((base/'semio-framework-job-context-step').glob('*/out/*.rmeta'))
for artifact in cache:
 symbols=subprocess.run(rust+['-Zls=all',str(artifact)],capture_output=True,text=True,check=True).stdout
 names={key:base/key.replace('_','-')/identifier/'out'/f'lib{key}-{identifier}.rmeta' for key,identifier in re.findall(r'^\d+ (\w+)-([0-9a-f]+) hash ',symbols,re.M)}
 manifest=root/'🧰️framework/🔨️modules/🧵️job/⏱️context/🧱️step/📦️packages/🦀️rust/Cargo.toml'
 deps=re.findall(r'^([a-zA-Z0-9_-]+)\s*=',manifest.read_text().split('[dependencies]',1)[1].split('\n[',1)[0],re.M)
 missing=[name for name in deps if name.replace('-','_') not in names]
 if missing==['semio-framework-job-return-book']:
  deps.remove('semio-framework-job-return-book')
 if all(name.replace('-','_') in names and (names[name.replace('-','_')].exists() or names[name.replace('-','_')].with_suffix('.dylib').exists() or names[name.replace('-','_')].with_suffix('.so').exists() or names[name.replace('-','_')].with_suffix('.dll').exists()) for name in deps):break
else:raise RuntimeError('cached direct dependencies missing')
source=root/'🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs';body=source.read_text();before='let fuel=self.fuel_remaining;let maximum=fuel;let retirement=self.original_retirement;';assert body.count(before)==1
if os.environ.get('CONTEXT_BASELINE')!='1':body=body.replace(before,'let fuel=self.fuel_remaining();let maximum=fuel;let retirement=self.original_retirement;')
body=re.sub(r'#\[path\s*=\s*"([^"]+)"\]',lambda m:'#[path = "'+str(source.parent/m.group(1))+'"]',body)
component=out/'component.rs';component.write_text(body)
args=list(search)
for name in deps:
 key=name.replace('-','_');p=names[key];p=p if p.exists() else next(q for q in (p.with_suffix('.dylib'),p.with_suffix('.so'),p.with_suffix('.dll')) if q.exists());args+=['--extern',f'{key}={p}'];q=p.with_suffix('.rlib');
 if q.exists():args+=['--extern',f'{key}={q}']
(out/'deps.rsp').write_text('\n'.join(args)+'\n')
cmd=rust+['--edition=2021','--crate-name','semio_framework_job_context_step','--crate-type=lib','-A','warnings','--emit=link','-C','debuginfo=0','-o',str(out/'libsemio_framework_job_context_step.rlib'),'-','@'+str(out/'deps.rsp')]
if os.environ.get('STEP_TESTKIT') == '1':cmd += ['--cfg','feature="testkit"']
subprocess.run(cmd,input='#[path = "'+str(component)+'"] mod component; pub use component::*;',text=True,check=True,env={**os.environ,'TMPDIR':str(out)})
print('staged context-step crate compiled against',artifact)
