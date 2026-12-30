import json,subprocess
from pathlib import Path
here=Path(__file__).parent
base=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema")
vocab=(base/"🗣️vocabulary/🦀️.rs").read_text()
helpers=vocab[vocab.index("pub fn namespace_scope("):vocab.index("/// 🔗️ The namespaces a workbook part binds")].replace("semio_s_artifact_stdio_xml::schema::snapshot::XmlNode","XmlNode")
number=(base/"💡️inferences/🔢️number-format/🦀️.rs").read_text()
helpers+=number[number.index("fn attribute<"):number.index("fn built_in(")]
helpers+=number[number.index("fn document_scope("):number.index("fn style_document")]
protection=(base/"💡️inferences/🔢️number-format/cell-protection.rs").read_text()
protection=protection[protection.index("fn unlocked_styles("):]
fixtures=json.loads((base/"💡️inferences/🔢️number-format/protection-fixtures.json").read_text())
q=lambda x:json.dumps(x,ensure_ascii=False)
def xf(obj):
 attrs=",".join("("+q(k)+","+q(str(v))+")" for k,v in obj.items() if k!="locked")
 child="vec![]" if "locked" not in obj else "vec![xml(\"protection\",&[(\"locked\","+q(obj["locked"])+")],vec![])]"
 return "xml(\"xf\",&["+attrs+"],"+child+")"
checks=[]
for case in fixtures:
 for ns in ["http://schemas.openxmlformats.org/spreadsheetml/2006/main","http://purl.oclc.org/ooxml/spreadsheetml/main"]:
  groups=",".join("xml("+q(group)+",&[],vec!["+",".join(xf(v) for v in case[key])+"])" for group,key in [("cellStyleXfs","base"),("cellXfs","cells")])
  root="xml(\"styleSheet\",&[(\"xmlns\","+q(ns)+")],vec!["+groups+"])"
  if case["unlocked"] is None: checks.append("assert!(unlocked_styles(&"+root+").is_err(),"+q(case["id"])+");")
  else: checks.append("assert_eq!(unlocked_styles(&"+root+").unwrap(),BTreeSet::from(["+",".join(str(i)+"usize" for i in case["unlocked"])+"]),"+q(case["id"])+");")
preamble=r"""
use std::collections::BTreeSet;
#[derive(Clone,Debug)] struct XmlAttr{name:String,value:String}
#[derive(Clone,Debug)] enum XmlNode{Element{name:String,attrs:Vec<XmlAttr>,children:Vec<XmlNode>},Text}
fn xml(name:&str,attrs:&[(&str,&str)],children:Vec<XmlNode>)->XmlNode{XmlNode::Element{name:name.into(),attrs:attrs.iter().map(|(n,v)|XmlAttr{name:(*n).into(),value:(*v).into()}).collect(),children}}
const SML_NS:&str="http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const SML_NS_STRICT:&str="http://purl.oclc.org/ooxml/spreadsheetml/main";
"""
rust="\n".join([preamble,helpers,protection,"#[test] fn fixture_vectors(){",*checks,"}"])
out=here/"🗑️generated/cell-protection-probe"
r=subprocess.run(["rustc","--edition","2021","--test","-","-o",str(out)],input=rust,text=True,capture_output=True)
if r.returncode:print(r.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(out)],text=True,capture_output=True);print(r.stdout);print(r.stderr);raise SystemExit(r.returncode)
