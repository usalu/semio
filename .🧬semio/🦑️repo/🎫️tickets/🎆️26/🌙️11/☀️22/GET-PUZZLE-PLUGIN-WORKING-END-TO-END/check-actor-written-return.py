"""🎟️ Run the written-return law with an exact previously linked native Job graph."""
from pathlib import Path
import json, os, subprocess, sys
ticket = Path(__file__).resolve().parent
g = ticket / '🗑️generated'
build=g/'n2'/'b'/'debug'/'build'
records={}
for p in build.glob('*/*/fingerprint/lib-*.json'):
 marker=p.with_suffix('')
 if marker.is_file():
  records[(p.name[len('lib-'):-len('.json')],marker.read_text().strip())]=p

def dependency(fingerprint,name):
 for _,alias,_,value in json.loads(fingerprint.read_text())['deps']:
  key=(alias,int(value).to_bytes(8,'little').hex())
  if alias==name: return records[key]
 raise SystemExit(f'Expected dependency {name} is missing')

def artifact(record):
 name=record.name[len('lib-'):-len('.json')]
 directory=record.parents[1]
 out=directory/'out'
 rust=out/f'lib{name}-{directory.name}.rlib'
 if rust.is_file(): return rust
 extension={'linux':'so','darwin':'dylib','win32':'dll'}[sys.platform]
 return next((p for p in out.glob(f'*{name}-{directory.name}.{extension}') if p.is_file()),None)

caller=next(p for (name,_),p in records.items() if name=='semio_framework_job_testing_caller' and artifact(p))
context=dependency(caller,'semio_framework_job_context')
value=dependency(context,'semio_framework_value')
direct = {'semio_framework_job_testing_caller':caller,'semio_framework_job_context':context,'semio_framework_value':value}
roots=set()
known=set()
def collect(record):
 if record in known: return
 known.add(record)
 path=artifact(record)
 if path is None: return
 roots.add(path.parent)
 if path.suffix!='.rlib': return
 for _,alias,_,value in json.loads(record.read_text())['deps']:
  child=records.get((alias,int(value).to_bytes(8,'little').hex()))
  if child: collect(child)
for record in direct.values():
 collect(record)
exe=g/('actor-written-return.exe' if os.name=='nt' else 'actor-written-return')
args=[str(ticket/'actor-written-return.rs'),'--test','--edition=2024','--crate-name','actor_written_return',
      '-C','debuginfo=0','--cap-lints=allow','-o',str(exe)]
for name, record in direct.items():
 path=artifact(record)
 if path is None: raise SystemExit(f'Exact artifact missing: {record}')
 metadata=path.with_suffix('.rmeta')
 if metadata.is_file(): args.extend(('--extern',f'{name}={metadata}'))
 args.extend(('--extern',f'{name}={path}'))
for root in sorted(roots): args.extend(('-L',f'dependency={root}'))
response=g/'actor-written-return.args'
response.write_text('\n'.join(args)+'\n')
print(f'Linking the production slot with {len(roots)} exact native dependency directories',flush=True)
subprocess.run(['repo','tools','exec','--light','rustc','--',f'@{response}'],check=True)
subprocess.run(['repo','capacity','run','--memory=128','--cpu=1','--',str(exe),
                'written_return_redeems_prepaid_witnesses_before_its_fresh_payment','--nocapture','--test-threads=1'],check=True)
