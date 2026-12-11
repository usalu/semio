from pathlib import Path
import json, sqlite3, subprocess
root = next(p.parent for p in Path(__file__).resolve().parents if p.name == '.🧬semio')
base = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🧮️balance-model'
cases = json.loads((base / 'thermal-bridge-correction.json').read_text())
out = Path(__file__).parent / '🗑️generated'; out.mkdir(exist_ok=True)
def number(v): return repr(float(v))
lines=[]
for case in cases:
    bridges=','.join('BridgeCorrection{length_m:%s,actual_psi_w_mk:%s,reference_psi_w_mk:%s}' % (number(b['length']),number(b['actual']),'None' if b['reference'] is None else 'Some('+number(b['reference'])+')') for b in case['bridges'])
    lines.append('println!("{:?}", extended_bridge_surcharge(BridgeCategory::%s,%s,&[%s]));' % (case['base'],number(case['area']),bridges))
source = out/'bridge-correction.rs'
source.write_text('#[path = %s] mod correction; use correction::*; fn main(){%s}' % (json.dumps(str(base/'🌉️thermal-bridge-correction.rs'),ensure_ascii=False),'\n'.join(lines)))
subprocess.run(['/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc','--edition=2021',str(source),'-o',str(out/'bridge-correction')],check=True)
actual = subprocess.check_output([str(out/'bridge-correction')], text=True).splitlines()
sql=sqlite3.connect(':memory:')
for case,output in zip(cases,actual):
    area=case['area']; rows=case['bridges']
    if area <= 0 or any(b['length'] < 0 for b in rows): expected=None
    else:
        total=sum(sql.execute('select ? * case when ? is null then ? else max(? - ?, 0) end',(b['length'],b['reference'],b['actual'],b['actual'],b['reference'])).fetchone()[0] for b in rows)
        expected=sql.execute('select ? + ? / ?',(.05 if case['base']=='A' else .03,total,area)).fetchone()[0]
    result=None if output=='None' else float(output[5:-1])
    assert (result is None and expected is None and case['expected'] is None) or (result is not None and abs(result-expected)<1e-12 and abs(result-case['expected'])<1e-12), (case['id'],result,expected,case['expected'])
assert len(actual)==len(cases)
print(f'{len(cases)} Rust thermal bridge results agree with SQLite')
