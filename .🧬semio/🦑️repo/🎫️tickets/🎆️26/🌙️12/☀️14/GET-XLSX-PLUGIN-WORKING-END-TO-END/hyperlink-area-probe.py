'''📐 Check the paid semantic rectangle cursor against independent libraries.'''
from pathlib import Path
import json
import subprocess
from lxml import etree
from openpyxl.utils.cell import range_boundaries

here=Path(__file__).parent
script=here/"workbook-discovery-native.py"
scope={"__file__":str(script)}
exec(script.read_text().split("\ntests=r",1)[0], scope)
base=scope["base"]
selection=base/"🧬️schema/📘️workbook-selection"
fixture=json.loads((selection/"🧪️tests/hyperlink-area.json").read_text())
source=(selection/"hyperlink-area.rs").read_text()
source="\n".join(line for line in source.splitlines() if not line.startswith(("use crate::","use semio_s_artifact_stdio_xml", "//!")))
q=lambda value:json.dumps(value,ensure_ascii=False)
checks=[]
for case in fixture["cases"]:
    node=etree.Element("hyperlink")
    ref=case["ref"]
    if ref is not None: node.set("ref",ref)
    actual="missing"
    if ref is not None:
        try:
            a,b,c,d=range_boundaries(node.get("ref"))
            valid=all(x is not None for x in (a,b,c,d)) and 1<=a<=c<=16384 and 1<=b<=d<=1048576
            bounds=[[b,a-1],[d,c-1]]
            actual=("equal" if bounds==case["area"] else "different") if valid else "invalid"
        except ValueError: actual="invalid"
    assert actual==case["result"],case
    attrs="" if ref is None else f'("ref",{q(ref)})'
    (a,b),(c,d)=case["area"]
    checks.append(f'check(&[{attrs}],(({a},{b}),({c},{d})),HyperlinkAreaResult::{actual.title()});')
test=r'''
fn check(attrs:&[(&str,&str)], area:((u32,u32),(u32,u32)), expected:HyperlinkAreaResult){
 let root=xml("worksheet",&[],vec![]); let group=xml("hyperlinks",&[],vec![]); let link=xml("hyperlink",attrs,vec![]);
 let mut cursor=HyperlinkAreaCursor::default(); let mut done=false;
 for _ in 0..8192 {let (used,finished)=cursor.advance(&[&root,&group,&link],area,1).unwrap();assert!(used<=1);if finished{done=true;break;}}
 assert!(done);assert_eq!(cursor.result(),Some(expected));
 let other=xml("hyperlink",attrs,vec![]);assert!(cursor.advance(&[&root,&group,&other],area,1).is_err());
}
'''
checks.append('check(&[("ref","A1"),("ref","A1")],((1,0),(1,0)),HyperlinkAreaResult::Ambiguous);')
rust="\n".join([scope["pre"],scope["names"],scope["attribute"],source,test,"fn main(){",*checks,"}"])
out=here/"🗑️generated";out.mkdir(exist_ok=True)
generated=out/"hyperlink-area.rs";generated.write_text(rust)
rustc=subprocess.check_output(["rustup","which","rustc"],text=True).strip()
subprocess.run([rustc,"--edition=2024","-Awarnings","-o",out/"hyperlink-area",generated],check=True)
subprocess.run([out/"hyperlink-area"],check=True)
print(f"{len(checks)} actual-source area and openpyxl/lxml cases passed")
