from pathlib import Path
import json,subprocess,tempfile
root=Path(__file__).parent
source=(root/'png-zip-original-queue.rs').read_text()
a=source.index('fn donor_eligible(');b=source.index('\nimpl ZipOriginalQueue',a)
laws=source[a:b]
cases=json.loads((root/'png-zip-original-frontier-cases.json').read_text())
def rb(value):return 'true' if value else 'false'
lines=['fn main(){']
for i,r in enumerate(cases['donors']):
 lines.append(f'assert_eq!(donor_eligible({r["length"]},{r["capacity"]},4096,{r["queued"]},{r["maximum"]},{r["produced"]},{rb(r["complete"])}),{rb(r["accept"])},"donor {i}");')
for i,r in enumerate(cases['seals']):
 lines.append(f'assert_eq!(seal_eligible({r["queued"]},{r["produced"]},{rb(r["complete"])},{rb(r["pending"])}),{rb(r["accept"])},"seal {i}");')
lines.extend(['assert!(!donor_eligible(4096,4096,4096,usize::MAX,usize::MAX,usize::MAX,true));','}'])
with tempfile.TemporaryDirectory(prefix='queue-frontier-',dir=root/'🗑️generated') as d:
 p=Path(d);src=p/'frontier.rs';src.write_text(laws+'\n'+'\n'.join(lines))
 cmd=['rustup','run','nightly-2026-07-20','rustc','--edition=2021','-Awarnings',str(src)]
 subprocess.run(cmd+['-o',str(p/'frontier')],check=True)
 subprocess.run([str(p/'frontier')],check=True)
 subprocess.run(cmd+['--target','wasm32-wasip2','--crate-type=lib','--emit=metadata','-o',str(p/'frontier.rmeta')],check=True)
print(f'actual pure frontier predicates passed {len(cases["donors"])} donor and {len(cases["seals"])} seal vectors plus overflow; no framework receipt simulated')
