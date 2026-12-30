import json,subprocess
from pathlib import Path
from lxml import etree
from openpyxl import Workbook,load_workbook
from openpyxl.utils.datetime import WINDOWS_EPOCH,MAC_EPOCH
base=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema')
selection=base/'📘️workbook-selection'
cases=json.loads((selection/'🧪️tests/epoch.json').read_text())['cases']
qualified=(base/'🗣️vocabulary/🏷️qualified-names/🦀️.rs').read_text().split('use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;',1)[1]
epoch=(selection/'workbook-epoch.rs').read_text().split('#[cfg(test)]')[0].replace('//!','//',1)
epoch=epoch.replace('use semio_s_artifact_stdio_xlsx_base_vocabulary::{iso_date::XlsxIsoEpoch, WorksheetNamespaceCursor, WorksheetQualifiedNameCursor, SML_NS, SML_NS_STRICT};','use iso_date::XlsxIsoEpoch;').replace('use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;','')
sml='http://schemas.openxmlformats.org/spreadsheetml/2006/main'
strict='http://purl.oclc.org/ooxml/spreadsheetml/main'
enc=lambda x:json.dumps(x,ensure_ascii=False)
def node(n,inherited):
 local=etree.QName(n).localname;name=(n.prefix+':' if n.prefix else '')+local
 attrs=[('xmlns:'+k if k else 'xmlns',v) for k,v in n.nsmap.items() if inherited.get(k)!=v]
 for key,value in n.attrib.items():
  q=etree.QName(key)
  prefix=next((k for k,v in n.nsmap.items() if k and v==q.namespace),None) if q.namespace else None
  attrs.append(((prefix+':' if prefix else '')+q.localname,value))
 return 'XmlNode::Element{name:'+enc(name)+'.into(),attrs:vec!['+','.join('XmlAttr{name:'+enc(k)+'.into(),value:'+enc(v)+'.into()}' for k,v in attrs)+'],children:vec!['+','.join(node(child,n.nsmap) for child in n)+']}'
rows=[]
for case in cases:
 for ns in [sml,strict]:
  root=etree.fromstring(case['xml'].replace('{ns}',ns).encode())
  props=root.findall('{%s}workbookPr'%ns)
  if case.get('invalid'):
   assert len(props)>1 or props[0].get('date1904') not in ('0','1','true','false')
   expect='None'
  else:
   v=props[0].get('date1904') if props else None
   expected=1904 if v in ('1','true') else 1900
   assert expected==case['epoch'],case
   expect='Some(XlsxIsoEpoch::Calendar%d)'%expected
  rows.append('check(&'+node(root,{})+','+expect+');')
support=r'''
#[derive(Clone,Debug)] pub struct XmlAttr { pub name:String,pub value:String }
#[derive(Clone,Debug)] pub enum XmlNode { Element { name:String,attrs:Vec<XmlAttr>,children:Vec<XmlNode> }, Other }
mod iso_date { #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum XlsxIsoEpoch { Calendar1900,Calendar1904 } }
const SML_NS:&str="http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const SML_NS_STRICT:&str="http://purl.oclc.org/ooxml/spreadsheetml/main";
fn check(root:&XmlNode,expected:Option<XlsxIsoEpoch>){
 for grant in [1,2,7] {
  let mut c=WorkbookEpochCursor::default();assert_eq!(c.advance(root,0),Ok((0,WorkbookEpochStep::Pending)));
  let mut outcome=None;
  for _ in 0..10000 { match c.advance(root,grant) {
   Ok((work,WorkbookEpochStep::Pending))=>assert!(work<=grant),
   Ok((work,WorkbookEpochStep::Ready(epoch)))=>{assert!(work<=grant);outcome=Some(Some(epoch));break},
   Err(_)=>{outcome=Some(None);break}
  }}
  assert_eq!(outcome.expect("cursor must terminate"),expected);
 }
 let other=root.clone();let mut c=WorkbookEpochCursor::default();c.advance(root,1).unwrap();assert_eq!(c.advance(&other,1),Err("workbook epoch source changed"));
}
'''
out=Path(__file__).parent/'🗑️generated/workbook-epoch-native'
r=subprocess.run(['rustc','--crate-name','workbook_epoch','--edition','2021','--test','-','-o',str(out)],input=support+qualified+epoch+'\n#[test] fn fixture(){'+''.join(rows)+'}',text=True,capture_output=True)
if r.returncode:print(r.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(out)],capture_output=True,text=True);print(r.stdout);print(r.stderr)
if r.returncode:raise SystemExit(r.returncode)
for epoch in [WINDOWS_EPOCH,MAC_EPOCH]:
 from io import BytesIO
 b=Workbook();b.epoch=epoch;io=BytesIO();b.save(io);io.seek(0);assert load_workbook(io).epoch==epoch
print(f'Actual epoch cursor and lxml agreed on {len(rows)} namespace cases; openpyxl preserved both epochs')
