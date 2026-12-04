"""🧪 Exercise the current array-anchor cache reconstruction against OpenPyXL."""
import io
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
from xml.etree import ElementTree as ET

ticket = Path(__file__).parent
sys.path.insert(0, str(ticket / '🗑️generated' / 'openpyxl'))
import openpyxl

root = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx')
source = next(root.rglob('🧮️cell-nodes/🦀️.rs')).read_text()
helpers = source[source.index('pub fn text_element('):source.index('/// 🔎️ The typed value the cell element')]
start = source.index('pub fn rebuilt_cell(')
helpers += source[start:source.index('\n}', start) + 2]
inventory = next(root.rglob('📚️inventory/🦀️.rs')).read_text()
start = inventory.index('pub fn qualified_like(')
helpers += inventory[start:inventory.index('\n}', start) + 2]
planner = next(root.rglob('🧭️canonical-edit/🦀️.rs')).read_text()
start = planner.index('if node.is_none() && !preserve_array')
end = planner.index('\n    if next == *resolved.node', start)
condition = planner[start:end]
assert 'set_cell_plan_inner(&next, &address, &value, None, true, true)' in planner
header = r'''
use std::borrow::Cow;
#[derive(Clone,Debug,PartialEq)] struct XmlAttr { name:String,value:String }
#[derive(Clone,Debug,PartialEq)] enum XmlNode { Element{name:String,attrs:Vec<XmlAttr>,children:Vec<XmlNode>},Text{text:String} }
#[derive(Clone)] enum XlsxCellValue { Number(f64),SharedString(u32),InlineString(String),Boolean(bool),Error(String),Formula{expr:String,cached:Option<Box<XlsxCellValue>>},Empty }
fn namespace_scope(s:&[(String,String)],_:&XmlNode)->Vec<(String,String)>{s.to_vec()}
fn element_matches(n:&XmlNode,_:&[(String,String)],_:&[&str],local:&str)->Result<bool,String>{Ok(matches!(n,XmlNode::Element{name,..} if name.rsplit(':').next()==Some(local)))}
fn encode_cell_text(s:&str)->Cow<'_,str>{Cow::Borrowed(s)}
struct Address { namespace_uri:String }
struct Group; impl Group {fn is_single(&self)->bool{false}}
'''
main = r'''
fn main()->Result<(),String>{
 for prefix in ["", "x:"] { for (label,cache) in [("number",XlsxCellValue::Number(3.0)),("boolean",XlsxCellValue::Boolean(true)),("text",XlsxCellValue::InlineString("abc".into())),("error",XlsxCellValue::Error("#DIV/0!".into()))] {
  let original=XmlNode::Element{name:format!("{prefix}c"),attrs:vec![XmlAttr{name:"r".into(),value:"B2".into()}],children:vec![XmlNode::Element{name:format!("{prefix}f"),attrs:vec![XmlAttr{name:"t".into(),value:"array".into()},XmlAttr{name:"ref".into(),value:"B2:B4".into()}],children:vec![XmlNode::Text{text:"A2:A4*3".into()}]}]};
  let old_value=XlsxCellValue::Formula{expr:"A2:A4*3".into(),cached:None};let value_owned=XlsxCellValue::Formula{expr:"A2:A4*3".into(),cached:Some(Box::new(cache))}; let value=&value_owned;
  let mut next=rebuilt_cell(&original,&[],"urn:test",value,&old_value).unwrap();
  let node:Option<&XmlNode>=None;let preserve_array=true;let array=Some(Group);let whole_array=true;let scope=vec![];let address=Address{namespace_uri:"urn:test".into()};
  CONDITION
  let XmlNode::Element{attrs,children,..}=next else{panic!()};let XmlNode::Element{attrs:fa,children:fc,..}=&children[0] else{panic!()};
  assert_eq!(fa.iter().map(|a|(a.name.as_str(),a.value.as_str())).collect::<Vec<_>>(),vec![("t","array"),("ref","B2:B4")]);assert_eq!(fc, &vec![XmlNode::Text{text:"A2:A4*3".into()}]);
  let XmlNode::Element{children:vc,..}=&children[1] else{panic!()};let XmlNode::Text{text}= &vc[0] else{panic!()};
  println!("{}|{}|{}|{}",prefix,label,attrs.iter().find(|a|a.name=="t").map(|a|a.value.as_str()).unwrap_or("n"),text);
 }}
 Ok(())
}
'''.replace('CONDITION', condition)
with tempfile.TemporaryDirectory(dir=ticket / '🗑️generated') as d:
    src = Path(d) / 'law.rs'
    exe = Path(d) / 'law'
    src.write_text(header + helpers + main)
    subprocess.run([shutil.which('rustc'), '--edition=2021', '-Awarnings', str(src), '-o', str(exe)], check=True)
    rows = subprocess.check_output([str(exe)], text=True).splitlines()
    assert len(rows) == 8
    for row in rows:
        prefix, label, typ, value = row.split('|')
        expected = {'number':3, 'boolean':True, 'text':'abc', 'error':'#DIV/0!'}[label]
        book = openpyxl.Workbook()
        data = io.BytesIO(); book.save(data)
        xml = f'<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="2"><c r="B2" t="{typ}"><f t="array" ref="B2:B4">A2:A4*3</f><v>{value}</v></c></row></sheetData></worksheet>'.encode()
        out = io.BytesIO()
        with ZipFile(io.BytesIO(data.getvalue())) as inp, ZipFile(out, 'w', ZIP_DEFLATED) as dst:
            for item in inp.infolist(): dst.writestr(item, xml if item.filename == 'xl/worksheets/sheet1.xml' else inp.read(item.filename))
        out.seek(0)
        assert openpyxl.load_workbook(out, data_only=True).active['B2'].value == expected, row
        out.seek(0)
        formula = openpyxl.load_workbook(out, data_only=False).active['B2'].value
        assert (formula.text, formula.ref) == ('=A2:A4*3', 'B2:B4'), row
print('live array cache reconstruction: four value types and both qualified-name forms matched OpenPyXL')
