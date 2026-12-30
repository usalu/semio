'''🔤 Verify paid exact text comparisons against neutral cases.'''
from pathlib import Path
import json
import subprocess
here=Path(__file__).parent
base=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/📘️workbook-selection")
fixture=json.loads((base/"🧪️tests/exact-text.json").read_text())
source=(base/"exact-text.rs").read_text()
q=lambda value:json.dumps(value,ensure_ascii=False)
checks=[]
for case in fixture["cases"]:
    assert (case["left"]==case["right"])==case["equal"]
    checks.append(f'check({q(case["left"])},{q(case["right"])},{str(case["equal"]).lower()});')
test=r'''
fn check(left:&str,right:&str,expected:bool){
 let mut cursor=ExactTextCursor::default();let mut done=false;
 for _ in 0..8192{let(used,finished)=cursor.advance(left,right,1).unwrap();assert!(used<=1);if finished{done=true;break;}}
 assert!(done);assert_eq!(cursor.result(),Some(expected));
}
'''
out=here/"🗑️generated";out.mkdir(exist_ok=True)
generated=out/"exact-text.rs";generated.write_text("\n".join([source,test,"fn main(){",*checks,"}"]))
rustc=subprocess.check_output(["rustup","which","rustc"],text=True).strip()
subprocess.run([rustc,"--edition=2024","-Awarnings","-o",out/"exact-text",generated],check=True)
subprocess.run([out/"exact-text"],check=True)
print(f"{len(checks)} actual-source text cases passed")
