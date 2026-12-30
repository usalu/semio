import json, subprocess
from pathlib import Path
here = Path(__file__).parent
base = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary")
vocab = (base / "🦀️.rs").read_text()
helpers = vocab[vocab.index("pub fn namespace_scope("):vocab.index("/// 🔗️ The namespaces a workbook part binds")]
helpers = helpers.replace("semio_s_artifact_stdio_xml::schema::snapshot::XmlNode", "XmlNode")
source = (base / "workbook-protection.rs").read_text().split("\n", 4)[4]
q = lambda x: json.dumps(x, ensure_ascii=False)
cases = json.loads((here / "workbook-structure-protection.json").read_text())
checks = []
for case in cases:
 for workbook_ns in ("http://schemas.openxmlformats.org/spreadsheetml/2006/main", "http://purl.oclc.org/ooxml/spreadsheetml/main"):
  attrs = ",".join("(" + q(k) + "," + q(v) + ")" for k, v in case["attrs"].items())
  children = "vec![]" if case["ns"] is None else "vec![xml(\"workbookProtection\",&[(\"xmlns\"," + q(case["ns"]) + ")," + attrs + "],vec![])]"
  expected = case["locked"] and case["ns"] == workbook_ns
  checks.append("assert_eq!(workbook_structure_locked(&xml(\"workbook\",&[(\"xmlns\"," + q(workbook_ns) + ")]," + children + ")).unwrap()," + str(expected).lower() + "," + q(case["id"]) + ");")
preamble = r"""
#[derive(Clone,Debug)] struct XmlAttr{name:String,value:String}
#[derive(Clone,Debug)] enum XmlNode{Element{name:String,attrs:Vec<XmlAttr>,children:Vec<XmlNode>},Text}
fn xml(name:&str,attrs:&[(&str,&str)],children:Vec<XmlNode>)->XmlNode{XmlNode::Element{name:name.into(),attrs:attrs.iter().map(|(n,v)|XmlAttr{name:(*n).into(),value:(*v).into()}).collect(),children}}
const SML_NS:&str="http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const SML_NS_STRICT:&str="http://purl.oclc.org/ooxml/spreadsheetml/main";
"""
extras = r"""
let child=|value:&str|xml("workbookProtection",&[("lockStructure",value)],vec![]);
let workbook=|children|xml("workbook",&[("xmlns",SML_NS)],children);
assert!(workbook_structure_locked(&workbook(vec![child("yes")])).is_err());
assert!(workbook_structure_locked(&workbook(vec![child("true"),child("false")])).is_err());
assert!(workbook_structure_locked(&workbook(vec![child(" true\t")])).unwrap());
"""
rust = "\n".join([preamble,helpers,source,"#[test] fn fixtures(){",*checks,extras,"}"])
out=here/"🗑️generated/workbook-protection-probe"
r = subprocess.run(["rustc","--edition","2021","--test","-","-o",str(out)],input=rust,text=True,capture_output=True)
if r.returncode: print(r.stderr);raise SystemExit(r.returncode)
r = subprocess.run([str(out)],text=True,capture_output=True);print(r.stdout);print(r.stderr);raise SystemExit(r.returncode)
