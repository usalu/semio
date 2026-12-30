'''🔗 Check paid hyperlink enumeration with independent XML fixtures.'''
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
fixture=json.loads((selection/"🧪️tests/hyperlink-entries.json").read_text())
source=(selection/"hyperlink-entries.rs").read_text()
source="\n".join(line for line in source.splitlines() if not line.startswith(("use semio_s_artifact_stdio_xlsx_base_vocabulary", "use semio_s_artifact_stdio_xml", "//!")))
q=lambda value:json.dumps(value,ensure_ascii=False)
checks=[]
for case in fixture["cases"]:
    root=etree.Element("{%s}worksheet"%case["namespace"],nsmap={None:case["namespace"]})
    groups=[]
    for group in case["groups"]:
        elem=etree.SubElement(root,"{%s}hyperlinks"%case["namespace"])
        for ref in group: etree.SubElement(elem,"{%s}hyperlink"%case["namespace"],ref=ref)
        children=",".join(f'xml("hyperlink",&[("ref",{q(ref)})],vec![])' for ref in group)
        groups.append(f'xml("hyperlinks",&[],vec![{children}])')
    found=root.findall("{%s}hyperlinks"%case["namespace"])
    actual=[] if not found else [link.get("ref") for link in found[0]]
    assert actual==case["expected"] and (len(found)>1)==case["ambiguous"]
    expected=",".join(q(ref) for ref in actual)
    checks.append(f'check(xml("worksheet",&[("xmlns",{q(case["namespace"])})],vec![{",".join(groups)}]),vec![{expected}],{str(case["ambiguous"]).lower()});')
test=r'''
fn check(root:XmlNode,expected:Vec<&str>,ambiguous:bool){
 let mut cursor=HyperlinkEntriesCursor::default(); let mut found=Vec::new(); let mut terminal=None;
 for _ in 0..100000 {let (used,status)=cursor.advance(&root,1).unwrap();assert!(used<=1);match status {
  HyperlinkEntryStatus::Progress=>{}, HyperlinkEntryStatus::Entry=>{if found.is_empty(){cursor.remember(&root).unwrap();assert!(cursor.remember(&root).is_err());}let(_,_,node)=cursor.entry(&root).unwrap().unwrap();let XmlNode::Element{attrs,..}=node else{panic!()}; found.push(attrs.iter().find(|x|x.name=="ref").unwrap().value.as_str());cursor.acknowledge(&root).unwrap();},
  HyperlinkEntryStatus::Complete|HyperlinkEntryStatus::Ambiguous=>{terminal=Some(status);break;}
 }}
 assert_eq!(found,expected); if !ambiguous {assert_eq!(cursor.remembered(&root).unwrap().is_some(),!expected.is_empty());} assert_eq!(terminal,Some(if ambiguous{HyperlinkEntryStatus::Ambiguous}else{HyperlinkEntryStatus::Complete}));
 let other=xml("worksheet",&[("xmlns",SML_NS)],vec![]);assert!(cursor.advance(&other,1).is_err());
}
'''
rust="\n".join([scope["pre"],scope["names"],source,test,"fn main(){",*checks,"}"])
out=here/"🗑️generated";out.mkdir(exist_ok=True)
generated=out/"hyperlink-entries.rs";generated.write_text(rust)
rustc=subprocess.check_output(["rustup","which","rustc"],text=True).strip()
subprocess.run([rustc,"--edition=2024","-Awarnings","-o",out/"hyperlink-entries",generated],check=True)
subprocess.run([out/"hyperlink-entries"],check=True)
print(f"{len(checks)} actual-source hyperlink enumeration and lxml cases passed")
