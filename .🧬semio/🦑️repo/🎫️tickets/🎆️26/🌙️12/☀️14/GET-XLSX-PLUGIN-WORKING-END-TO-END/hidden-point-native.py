import json,subprocess
from pathlib import Path
from xml.dom import minidom
from io import BytesIO
from openpyxl import Workbook,load_workbook
ticket=Path(__file__).parent
p=ticket/'sheet-inert-scan-probe.py';s=p.read_text();scope={'__file__':str(p)};exec(s[:s.index('checks=[]')],scope)
base=scope['base'];node=scope['node'];q=scope['q']
pre=scope['preamble']+r'''
extern crate self as semio_s_artifact_stdio_xlsx_base_inferences;
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_s_artifact_stdio_xml;
pub mod schema { pub mod snapshot { pub use crate::XmlNode; } }
pub mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema {
 pub mod snapshot { pub use crate::WorksheetAttributeCursor; }
 pub mod vocabulary { pub use crate::{WorksheetQualifiedNameCursor,WorksheetNamespaceCursor,SML_NS,SML_NS_STRICT,XLSX_MAX_ROW,XLSX_MAX_COLUMN}; pub mod sheet_id { pub use crate::{SheetIdCursor,SheetIdStatus}; } }
 pub mod inferences { pub mod cell_address { pub mod worksheet_cells { pub use crate::{WorksheetCellCursor,WorksheetCellStatus}; } } }
}}}}}
'''
pre=pre.replace('const XLSX_MAX_COLUMN:u32','pub const XLSX_MAX_COLUMN:u32').replace('const XLSX_MAX_ROW:u32','pub const XLSX_MAX_ROW:u32').replace('const SML_NS:&str','pub const SML_NS:&str').replace('const SML_NS_STRICT:&str','pub const SML_NS_STRICT:&str')
sheetid=(base/'🧬️schema/🗣️vocabulary/sheet-id.rs').read_text();sheetid=sheetid[sheetid.index('/// 🔢 A sheet ID'):sheetid.index('/// 📚 Reads a complete sheet ID')]
visibility=(base/'✏️editor/🔎️find/visibility.rs').read_text().replace('//!','//',1)
fixture=json.loads((base/'🧬️schema/💡️inferences/📘️workbook/hidden-axis-viewer.json').read_text())
root=node(minidom.parseString(fixture['xml']).documentElement)
checks=r'''
fn run(root:&XmlNode,row:u32,col:u32)->Result<visibility::VisibilityPoint,&'static str>{
 let mut c=visibility::VisibilityPointCursor::new(row,col)?;
 for _ in 0..100_000 { if let Some(value)=c.advance(root)? { return Ok(value) } }
 panic!("visibility scan did not finish")
}
#[test] fn point_laws(){
 let root=ROOT;
 use visibility::VisibilityPoint as P;
 assert_eq!(run(&root,1,0),Ok(P::Visible{row:0,column:0}));
 assert_eq!(run(&root,3,2),Ok(P::Visible{row:1,column:1}));
 assert_eq!(run(&root,40,2),Ok(P::Visible{row:38,column:1}));
 assert_eq!(run(&root,2,1),Ok(P::Hidden));
 assert_eq!(run(&root,1,1),Ok(P::Hidden));
 let default=xml("worksheet",&[("xmlns",SML_NS)],vec![xml("sheetFormatPr",&[("zeroHeight","1")],vec![]),xml("sheetData",&[],vec![xml("row",&[("r","2"),("hidden","0")],vec![]),xml("row",&[("r","4"),("hidden","0")],vec![])])]);
 assert_eq!(run(&default,2,0),Ok(P::Visible{row:0,column:0}));assert_eq!(run(&default,4,0),Ok(P::Visible{row:1,column:0}));assert_eq!(run(&default,3,0),Ok(P::Hidden));
}
'''.replace('ROOT',root)
source='\n'.join([pre,scope['names'],scope['attribute'],scope['axis'],scope['revision'],scope['cell'],sheetid,'mod visibility{'+visibility+'}',checks])
out=ticket/'🗑️generated/hidden-point-native'
r=subprocess.run(['rustc','--crate-name','hidden_point','--edition','2021','--test','-','-o',str(out)],input=source,text=True,capture_output=True)
if r.returncode:print(r.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(out)],capture_output=True,text=True);print(r.stdout);print(r.stderr)
if r.returncode:raise SystemExit(r.returncode)
b=Workbook();b.active.row_dimensions[2].hidden=True;b.active.column_dimensions['B'].hidden=True;stream=BytesIO();b.save(stream);stream.seek(0);w=load_workbook(stream);assert w.active.row_dimensions[2].hidden and w.active.column_dimensions['B'].hidden
print('actual bounded point scan matched neutral worksheet and independent openpyxl hidden dimensions')
