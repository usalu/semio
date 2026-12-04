"""🧪 Compare real formula-cache extraction with OpenPyXL."""
from pathlib import Path
from io import BytesIO
from zipfile import ZipFile
import json, tempfile, subprocess, shutil
from openpyxl import Workbook, load_workbook
root=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
cases=json.loads(next(root.rglob("🧪️tests/🧫️fixtures/📋️shared-formulas/🔣️.json")).read_text())["formulaCacheCases"]
book=Workbook();book.active["A1"]="=1+2";original=BytesIO();book.save(original)
for case in cases:
    out=BytesIO()
    with ZipFile(original) as src, ZipFile(out,"w") as dst:
        for name in src.namelist():
            data=src.read(name)
            if name=="xl/worksheets/sheet1.xml":
                assert b'<c r="A1"><f>1+2</f><v /></c>' in data
                kind=(' t="'+case['type']+'"') if case['type'] else ''
                value='' if case['xml'] is None else '<v>'+case['xml']+'</v>'
                data=data.replace(b'<c r="A1"><f>1+2</f><v /></c>',('<c r="A1"'+kind+'><f>1+2</f>'+value+'</c>').encode())
            dst.writestr(name,data)
    assert load_workbook(out,data_only=True).active['A1'].value==case['expected'],case
    assert load_workbook(out,data_only=False).active['A1'].value=='=1+2',case
s=next(root.rglob('💡️inferences/📘️workbook/🦀️.rs')).read_text()
helpers=s[s.index('fn child_text('):s.index('/// 🧭️ One worksheet cell element')]
extract=s[s.index('pub fn extract_cell_value('):s.index('/// 🌳 Projects sparse cells')]
stubs=r"""
use std::{borrow::Cow,collections::BTreeMap};
#[derive(Debug)] enum XmlNode { Element { name:String, children:Vec<XmlNode> }, Text { text:String }, CData { text:String } }
#[derive(Debug,PartialEq)] enum XlsxCellValue { SharedString(usize), InlineString(String), Boolean(bool), Error(String), Number(f64), Empty, Formula { expr:String,cached:Option<Box<XlsxCellValue>> } }
#[derive(Debug)] enum XlsxError { Xml { part:String,detail:String }, Malformed(String) }
struct Master; type SharedFormulas=BTreeMap<String,Master>;
fn namespace_scope(s:&[(String,String)],_:&XmlNode)->Vec<(String,String)>{s.to_vec()}
fn element_matches(n:&XmlNode,_:&[(String,String)],_:&[&str],name:&str)->Result<bool,String>{Ok(matches!(n,XmlNode::Element{name:n,..} if n==name))}
fn decode_cell_text(s:&str)->Cow<'_,str>{Cow::Borrowed(s)}
fn rich_string_text(_:&XmlNode,_:&[(String,String)],_:&str)->Result<String,String>{Ok(String::new())}
fn shared_formula_index(_:&[XmlNode],_:&[(String,String)],_:&str)->Result<Option<String>,String>{Ok(None)}
fn expand_shared_formula(_:&Master,_:u32,_:u32)->String{String::new()}
fn el(name:&str,value:&str)->XmlNode { XmlNode::Element{name:name.into(),children:vec![XmlNode::Text{text:value.into()}]} }
"""
checks=[]
for c in cases:
    kind='None' if c['type'] is None else 'Some('+json.dumps(c['type'])+')'
    value='' if c['xml'] is None else 'nodes.push(el("v",'+json.dumps(c['xml'])+'));'
    expected=c['expected']
    if expected is None: expected='None'
    elif isinstance(expected,bool): expected='Some(Box::new(XlsxCellValue::Boolean('+str(expected).lower()+')))'
    elif isinstance(expected,str): expected='Some(Box::new(XlsxCellValue::InlineString('+json.dumps(expected)+'.into())))'
    else: expected='Some(Box::new(XlsxCellValue::Number('+str(expected)+'.0)))'
    checks.append('{let mut nodes=vec![el("f","1+2")];'+value+'assert_eq!(extract_cell_value(&nodes,&[],"",'+kind+',0,"sheet",&SharedFormulas::new(),None).unwrap(),XlsxCellValue::Formula{expr:"1+2".into(),cached:'+expected+'},'+json.dumps(c['id'])+');}')
with tempfile.TemporaryDirectory(prefix='formula-cache-',dir=Path(__file__).parent/'🗑️generated') as d:
    d=Path(d);src=d/'law.rs';exe=d/'law';src.write_text(stubs+helpers+extract+'fn main(){'+''.join(checks)+'}')
    subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60)
    subprocess.run([str(exe)],check=True,timeout=30)
print('OpenPyXL and actual-source formula cache cases passed')
