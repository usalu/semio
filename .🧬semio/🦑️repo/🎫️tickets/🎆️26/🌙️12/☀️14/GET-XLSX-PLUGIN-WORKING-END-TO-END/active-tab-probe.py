'''🧭 Check the paid active-tab cursor against XML Schema.'''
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
fixture=json.loads((selection/"🧪️tests/active-tab.json").read_text())
source=(selection/"active-tab.rs").read_text()
source="\n".join(line for line in source.splitlines() if not line.startswith(("use crate::","use semio_s_artifact_stdio_xlsx_base_vocabulary", "use semio_s_artifact_stdio_xml", "//!")))
root=scope["root"]
sheets=root[root.index("/// 📚️ Resumable selection"):root.index("/// 🏷️ Resumable selection")]
q=lambda value:json.dumps(value,ensure_ascii=False)
xsd=etree.XMLSchema(etree.fromstring(b'<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"><xs:element name="v" type="xs:unsignedInt"/></xs:schema>'))
checks=[]
for case in fixture["cases"]:
    first=case["views"][0] if case["views"] else None
    actual=None
    if first is not None:
        elem=etree.Element("v");elem.text=first
        if xsd.validate(elem): actual=int(first)
    assert actual==case["result"],case
    views=[]
    for value in case["views"]:
        attrs="" if value is None else f'("activeTab",{q(value)})'
        views.append(f'xml("workbookView",&[{attrs}],vec![])')
    groups="" if not views else f'xml("bookViews",&[],vec![{",".join(views)}])'
    expected="ActiveTabResult::Fallback" if actual is None else f"ActiveTabResult::Value({actual})"
    checks.append(f'check(xml("workbook",&[("xmlns",SML_NS)],vec![{groups}]),{expected});')
test=r'''
fn check(root:XmlNode,expected:ActiveTabResult){
 let mut cursor=ActiveTabCursor::default();let mut done=false;
 for _ in 0..100000 {let (used,finished)=cursor.advance(&root,SML_NS,1).unwrap();assert!(used<=1);if finished{done=true;break;}}
 assert!(done);assert_eq!(cursor.result(),Some(expected));
 let other=xml("workbook",&[("xmlns",SML_NS)],vec![]);assert!(cursor.advance(&other,SML_NS,1).is_err());
}
'''
rust="\n".join([scope["pre"],scope["names"],scope["attribute"],sheets,source,test,"fn main(){",*checks,"}"])
out=here/"🗑️generated";out.mkdir(exist_ok=True)
generated=out/"active-tab.rs";generated.write_text(rust)
rustc=subprocess.check_output(["rustup","which","rustc"],text=True).strip()
subprocess.run([rustc,"--edition=2024","-Awarnings","-o",out/"active-tab",generated],check=True)
subprocess.run([out/"active-tab"],check=True)
print(f"{len(checks)} actual-source active tab and XML Schema cases passed")
