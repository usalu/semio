'''🪪 Check paid dialect-specific hyperlink IDs against neutral XML fixtures.'''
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
fixture=json.loads((selection/"🧪️tests/hyperlink-id.json").read_text())
source=(selection/"hyperlink-id.rs").read_text()
source="\n".join(line for line in source.splitlines() if not line.startswith(("use crate::","use semio_s_artifact_stdio_xlsx_base_vocabulary", "use semio_s_artifact_stdio_xml", "//!")))
q=lambda value:json.dumps(value,ensure_ascii=False)
trans="http://schemas.openxmlformats.org/officeDocument/2006/relationships"
strict="http://purl.oclc.org/ooxml/officeDocument/relationships"
checks=[]
for case in fixture["cases"]:
    chosen,other=(strict,trans) if case["strict"] else (trans,strict)
    attrs=case["attrs"]
    if case["name"]!="duplicate":
        node=etree.Element("hyperlink",nsmap={"r":chosen,"s":other})
        for name,value in attrs:
            if ":" in name:
                prefix,local=name.split(":"); node.set("{%s}%s"%(chosen if prefix=="r" else other,local),value)
            else: node.set(name,value)
        found=node.get("{%s}id"%chosen)
        invalid=node.get("{%s}id"%other) is not None or found==""
        actual="invalid" if invalid else "missing" if found is None else "ready"
        assert actual==case["result"]
    else: actual="invalid"
    rows=",".join(f'({q(k)},{q(v)})' for k,v in attrs)
    expected="None" if case["id"] is None else f'Some({q(case["id"])})'
    checks.append(f'check(&[{rows}],{str(case["strict"]).lower()},HyperlinkIdResult::{actual.title()},{expected});')
pre=f'const R_NS:&str={q(trans)}; const R_NS_STRICT:&str={q(strict)};'
test=r'''
fn check(attrs:&[(&str,&str)], strict:bool, expected:HyperlinkIdResult,id:Option<&str>){
 let (r,s)=if strict{(R_NS_STRICT,R_NS)}else{(R_NS,R_NS_STRICT)};
 let root=xml("worksheet",&[("xmlns:r",r),("xmlns:s",s)],vec![]);
 let group=xml("hyperlinks",&[],vec![]); let link=xml("hyperlink",attrs,vec![]);
 let mut cursor=HyperlinkIdCursor::default(); let mut done=false;
 for _ in 0..8192 {let (used,finished)=cursor.advance(&[&root,&group,&link],strict,1).unwrap();assert!(used<=1);if finished{done=true;break;}}
 assert!(done);assert_eq!(cursor.result(),Some(expected));assert_eq!(cursor.id(&[&root,&group,&link],strict),id);
 let other=xml("hyperlink",attrs,vec![]);assert!(cursor.advance(&[&root,&group,&other],strict,1).is_err());assert!(cursor.id(&[&root,&group,&other],strict).is_none());
}
'''
rust="\n".join([scope["pre"],pre,scope["names"],scope["attribute"],source,test,"fn main(){",*checks,"}"])
out=here/"🗑️generated";out.mkdir(exist_ok=True)
generated=out/"hyperlink-id.rs";generated.write_text(rust)
rustc=subprocess.check_output(["rustup","which","rustc"],text=True).strip()
subprocess.run([rustc,"--edition=2024","-Awarnings","-o",out/"hyperlink-id",generated],check=True)
subprocess.run([out/"hyperlink-id"],check=True)
print(f"{len(checks)} actual-source hyperlink ID and lxml cases passed")
