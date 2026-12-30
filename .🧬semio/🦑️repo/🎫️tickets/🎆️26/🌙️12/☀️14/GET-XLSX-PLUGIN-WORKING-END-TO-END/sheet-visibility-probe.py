'''👁️ Check paid sheet visibility against a neutral XML fixture.'''
from pathlib import Path
import json
import subprocess
from lxml import etree

here=Path(__file__).parent
script=here/"workbook-discovery-native.py"
scope={"__file__":str(script)}
exec(script.read_text().split("\ntests=r",1)[0], scope)
base=scope["base"]
selection=base/"🧬️schema/📘️workbook-selection"
fixture=json.loads((selection/"🧪️tests/sheet-visibility.json").read_text())
source=(selection/"sheet-visibility.rs").read_text().split("\n#[cfg(test)]",1)[0]
source="\n".join(line for line in source.splitlines() if not line.startswith(("use crate::", "use semio_s_artifact_stdio_xml", "//!")))
q=lambda value:json.dumps(value,ensure_ascii=False)
checks=[]
for case in fixture["cases"]:
    node=etree.Element("sheet")
    if case["state"] is not None: node.set("state",case["state"])
    state=node.get("state")
    actual="visible" if state is None or state=="visible" else "hidden" if state in ("hidden","veryHidden") else "invalid"
    assert actual==case["result"]
    attrs="" if state is None else f'("state",{q(state)})'
    checks.append(f'check(&[{attrs}],SheetVisibility::{actual.title()});')
test=r'''
fn check(attrs:&[(&str,&str)], expected:SheetVisibility) {
 let root=xml("workbook",&[],vec![]); let sheets=xml("sheets",&[],vec![]); let sheet=xml("sheet",attrs,vec![]);
 let mut cursor=SheetVisibilityCursor::default(); let mut done=false;
 for _ in 0..4096 { let (used,finished)=cursor.advance(&[&root,&sheets,&sheet],1).unwrap(); assert!(used<=1); if finished {done=true;break;} }
 assert!(done); assert_eq!(cursor.result(),Some(expected));
 let other=xml("sheet",attrs,vec![]); assert!(cursor.advance(&[&root,&sheets,&other],1).is_err());
}
'''
checks.append('check(&[("state","hidden"),("state","hidden")],SheetVisibility::Invalid);')
rust="\n".join([scope["pre"],scope["names"],scope["attribute"],source,test,"fn main(){",*checks,"}"])
out=here/"🗑️generated"
out.mkdir(exist_ok=True)
generated=out/"sheet-visibility.rs"
generated.write_text(rust)
rustc=subprocess.check_output(["rustup","which","rustc"],text=True).strip()
subprocess.run([rustc,"--edition=2024","-Awarnings","-o",out/"sheet-visibility",generated],check=True)
subprocess.run([out/"sheet-visibility"],check=True)
print(f"{len(checks)} actual-source visibility and lxml cases passed")
