'''🔗 Check the real paid reference cursor with a one-unit grant and XML oracle.'''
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
fixture=json.loads((selection/"🧪️tests/hyperlink-ref.json").read_text())
source=(selection/"exact-attribute.rs").read_text().split("\n#[cfg(test)]",1)[0]
source="\n".join(line for line in source.splitlines() if not line.startswith(("use crate::", "use semio_s_artifact_stdio_xml", "//!")))
q=lambda value:json.dumps(value,ensure_ascii=False)
checks=[]
for case in fixture["cases"]:
    node=etree.Element("hyperlink")
    if case["reference"] is not None: node.set("ref",case["reference"])
    assert (node.get("ref")==case["expected"])==case["matches"]
    attrs="" if case["reference"] is None else f'("ref",{q(case["reference"])})'
    checks.append(f'check(&[{attrs}],{q(case["expected"])},{str(case["matches"]).lower()});')
test=r'''
fn check(attrs:&[(&str,&str)], expected:&str, equal:bool) {
 let node=xml("hyperlink",attrs,vec![]); let mut cursor=ExactAttributeCursor::default();
 let mut done=false;
 for _ in 0..4096 { let (used,finished)=cursor.advance(&[&node],expected,1).unwrap(); assert!(used<=1); if finished {done=true;break;} }
 assert!(done); assert_eq!(cursor.result()==Some(ExactAttributeResult::Equal),equal);
 let other=xml("hyperlink",attrs,vec![]); assert!(cursor.advance(&[&other],expected,1).is_err());
}
'''
checks.append('let node=xml("hyperlink",&[("ref","A1"),("ref","A1")],vec![]); let mut c=ExactAttributeCursor::default(); for _ in 0..1024 { if c.advance(&[&node],"A1",1).unwrap().1 {break;} } assert_eq!(c.result(),Some(ExactAttributeResult::Ambiguous));')
checks.append('let node=xml("sheet",&[("name","Tabelle Köln")],vec![]); let mut c=ExactAttributeCursor::sheet_name(); for _ in 0..1024 { if c.advance(&[&node],"Tabelle Köln",1).unwrap().1 {break;} } assert_eq!(c.result(),Some(ExactAttributeResult::Equal));')
checks.append('let node=xml("sheet",&[("name","A"),("name","A")],vec![]); let mut c=ExactAttributeCursor::sheet_name(); for _ in 0..1024 { if c.advance(&[&node],"A",1).unwrap().1 {break;} } assert_eq!(c.result(),Some(ExactAttributeResult::Ambiguous));')
rust="\n".join([scope["pre"],scope["names"],scope["attribute"],source,test,"fn main(){",*checks,"}"])
out=here/"🗑️generated"
out.mkdir(exist_ok=True)
generated=out/"hyperlink-ref-cursor.rs"
generated.write_text(rust)
rustc=subprocess.check_output(["rustup","which","rustc"],text=True).strip()
subprocess.run([rustc,"--edition=2024","-Awarnings","-o",out/"hyperlink-ref-cursor",generated],check=True)
subprocess.run([out/"hyperlink-ref-cursor"],check=True)
print(f"{len(checks)} actual-source cursor and lxml cases passed")
