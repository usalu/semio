"""🧪 Check the real isolated STEP circle trim against the neutral fixture."""
import json,subprocess
from pathlib import Path
ticket=Path(__file__).parent
fixture=json.loads((ticket/"🔣️step-edge-sense.json").read_text())
source=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/🧱️base/🚪️io/📐️geometry/🧪️tests/⭕️circle-range.rs").resolve()
out=ticket/"🗑️generated";out.mkdir(exist_ok=True)
arr=lambda a: "["+",".join(repr(float(n)) for n in a)+"]"
checks=[]
for case in fixture["cases"]:
 checks.append(f"let (a,b)=circle_edge_range({arr(fixture['start'])},{arr(fixture['end'])},2.0,1e-9,{str(case['sameSense']).lower()}).unwrap(); let t=(a+b)/2.0; let p=[2.0*t.cos(),2.0*t.sin(),0.0]; let expected={arr(case['midpoint'])}; for i in 0..3 {{assert!((p[i]-expected[i]).abs()<1e-12)}}")
code=f'#[path = {json.dumps(str(source),ensure_ascii=False)}] mod circle; use circle::circle_edge_range; fn main() {{'+''.join(checks)+'assert!(circle_edge_range([2.0,0.0,0.0],[2.0,0.0,0.0],2.0,1e-9,true).is_none()); assert!(circle_edge_range([2.0,0.0,1.0],[0.0,2.0,0.0],2.0,1e-9,true).is_none()); assert!(circle_edge_range([f64::NAN,0.0,0.0],[0.0,2.0,0.0],2.0,1e-9,true).is_none()); }'
entry=out/"step-circle-range-check.rs";entry.write_text(code)
binary=out/"step-circle-range-check"
subprocess.run(["repo","tools","exec","--light","rustc","--",str(entry),"-o",str(binary)],check=True)
subprocess.run(["repo","tools","exec","--light","python","--","-B","-c","import subprocess,sys; subprocess.run([sys.argv[1]],check=True)",str(binary)],check=True)
print("PASS real circle-range source against neutral fixture")
