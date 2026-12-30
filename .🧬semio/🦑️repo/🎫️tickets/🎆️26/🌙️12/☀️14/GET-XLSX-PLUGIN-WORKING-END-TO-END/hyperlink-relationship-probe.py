'''🔗 Check the actual incremental relationship owner against the neutral XML oracle.'''
from pathlib import Path
import json
import subprocess
from lxml import etree

here=Path(__file__).parent
base=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/📘️workbook-selection")
fixture=json.loads((base/"🧪️tests/hyperlink-relationships.json").read_text())
source=(base/"hyperlink-relationship.rs").read_text()
source="\n".join(line for line in source.splitlines() if not line.startswith(("use semio_s_artifact_stdio_zip_opc", "//!")))
q=lambda value:json.dumps(value,ensure_ascii=False)
checks=[]
for case in fixture["cases"]:
    root=etree.Element("Relationships")
    for row in case["relations"]:
        etree.SubElement(root,"Relationship",Id=row["id"],Type=row["type"],TargetMode=row["mode"],Target=row["target"])
    hits=root.xpath("./Relationship[@Id=$id]",id=case["id"])
    actual="missing" if not hits else "ambiguous" if len(hits)>1 else "invalid" if hits[0].get("Type")!=case["type"] or hits[0].get("TargetMode")!=case.get("expectedMode","External") else "ready"
    assert actual==case["result"]
    rows=",".join(f'OpcRelationship{{id:{q(row["id"])}.into(),rel_type:{q(row["type"])}.into(),target_mode:OpcTargetMode::{row["mode"]},target:{q(row["target"])}.into()}}' for row in case["relations"])
    target="None" if actual!="ready" else f'Some({q(hits[0].get("Target"))})'
    checks.append(f'check(vec![{rows}],{q(case["id"])},{q(case["type"])},HyperlinkRelationshipResult::{actual.title()},{target},{str(case.get("expectedMode")=="Internal").lower()});')
pre=r'''
#[derive(Clone,PartialEq,Eq)] enum OpcTargetMode{Internal,External}
#[derive(Clone)] struct OpcRelationship{id:String,rel_type:String,target:String,target_mode:OpcTargetMode}
'''
tests=r'''
fn check(relations:Vec<OpcRelationship>,id:&str,kind:&str,expected:HyperlinkRelationshipResult,target:Option<&str>,internal:bool){
 let mut c=HyperlinkRelationshipCursor::default(); assert_eq!((if internal {c.advance_internal(&relations,id,kind,0)} else {c.advance(&relations,id,kind,0)}).unwrap(),(0,false));
 let mut done=false; for _ in 0..8192 { let (used,finished)=(if internal {c.advance_internal(&relations,id,kind,1)} else {c.advance(&relations,id,kind,1)}).unwrap(); assert!(used<=1); if finished {done=true;break;} }
 assert!(done); assert_eq!(c.result(),Some(expected)); assert_eq!(c.target(&relations),target);
 let other=relations.clone(); assert!((if internal {c.advance_internal(&other,id,kind,1)} else {c.advance(&other,id,kind,1)}).is_err()); assert_eq!(c.target(&other),None);
}
'''
out=here/"🗑️generated"
out.mkdir(exist_ok=True)
generated=out/"hyperlink-relationship.rs"
generated.write_text("\n".join([pre,source,tests,"fn main(){",*checks,"}"]))
rustc=subprocess.check_output(["rustup","which","rustc"],text=True).strip()
subprocess.run([rustc,"--edition=2024","-Awarnings","-o",out/"hyperlink-relationship",generated],check=True)
subprocess.run([out/"hyperlink-relationship"],check=True)
print(f"{len(checks)} actual-source relationship and lxml cases passed")
