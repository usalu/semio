# Actual decision and row composition with a shaped paid row producer; native producer tested separately.
from pathlib import Path
from io import BytesIO
from zipfile import ZipFile
from openpyxl import Workbook,load_workbook
import runpy,tempfile,shutil,subprocess
prior=runpy.run_path(str(Path(__file__).parent/"audit-xlsx-authored-decision.py"));s=prior["s"]
s=s.replace('children:vec![row]};let root=', 'children:vec![]};let root=')
s=s.replace('WorksheetChildInsertion::Cell{sheet_data:0,row:0,cell:0}},id:7}', 'WorksheetChildInsertion::Row{sheet_data:0,row:0}},id:7}')
needle='assert!(messages.is_empty());assert_eq!(diff.xml_parts.unwrap().modified[0].id,"xl/worksheets/sheet1.xml");}'
assert needle in s
s=s.replace(needle, r"""assert!(messages.is_empty());let part=diff.xml_parts.unwrap().modified.pop().unwrap();assert_eq!(part.id,"xl/worksheets/sheet1.xml");let schema::diff::XmlNodeDiff::Element(root)=part.patch.document.unwrap().root.unwrap();let data=root.children.unwrap().modified.pop().unwrap();let schema::diff::XmlNodeDiff::Element(data)=data.diff;let row=data.children.unwrap().added.pop().unwrap().item;let XmlNode::Element{name,attrs,children}=row else{panic!()};let XmlNode::Element{name:cell,attrs:ca,children}=children.into_iter().next().unwrap()else{panic!()};let XmlNode::Element{name:v,children:body,..}=&children[0]else{panic!()};let XmlNode::Text{text}=&body[0]else{panic!()};println!("<{name} xmlns:z='http://schemas.openxmlformats.org/spreadsheetml/2006/main' {}='{}'><{cell} {}='{}'><{v}>{text}</{v}></{cell}></{name}>",attrs[0].name,attrs[0].value,ca[0].name,ca[0].value);}""")
with tempfile.TemporaryDirectory(prefix="missing-row-decision-",dir=Path(__file__).parent/"🗑️generated") as d:
 d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text(s);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60);row=subprocess.check_output([str(exe)],text=True,timeout=30).strip()
b=Workbook();old=BytesIO();b.save(old);out=BytesIO()
with ZipFile(old) as src, ZipFile(out,"w") as dst:
 for name in src.namelist():
  data=src.read(name)
  if name=="xl/worksheets/sheet1.xml":
   assert b"<sheetData></sheetData>" in data or b"<sheetData/>" in data
   data=data.replace(b"<sheetData></sheetData>",b"<sheetData>"+row.encode()+b"</sheetData>").replace(b"<sheetData/>",b"<sheetData>"+row.encode()+b"</sheetData>")
  dst.writestr(name,data)
assert load_workbook(out).active["B2"].value==12.5
print("Missing-row decision published B2 as a new row; OpenPyXL read passed")
