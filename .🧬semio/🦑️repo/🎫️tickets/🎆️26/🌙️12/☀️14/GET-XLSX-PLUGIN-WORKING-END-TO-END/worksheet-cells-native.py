from pathlib import Path
from xml.dom import minidom
import json,subprocess
ticket=Path(__file__).parent
p=ticket/'sheet-inert-owner-probe.py';s=p.read_text();scope={'__file__':str(p)};exec(s[:s.index("tests=r'''")],scope)
pre=scope['preamble'].replace('pub use crate::{WorksheetCellCursor,WorksheetCellPosition,WorksheetCellStatus};','');base=scope['base'];nested=scope['scope'];names=nested['names'];attribute=nested['attribute'];axis=nested['axis'];revision=nested['revision'];cell=(base/'🧬️schema/📘️workbook-selection/worksheet-cells.rs').read_text().split('\n#[cfg(test)]')[0]
fixture=json.loads((base/'🧬️schema/📘️workbook-selection/🧪️tests/worksheet-cells.json').read_text())
def q(s):return json.dumps(s,ensure_ascii=False)
def node(n):
 if n.nodeType==n.ELEMENT_NODE:
  attrs=','.join('('+q(n.attributes.item(i).name)+','+q(n.attributes.item(i).value)+')' for i in range(n.attributes.length));children=','.join(node(c) for c in n.childNodes)
  return 'xml('+q(n.tagName)+',&['+attrs+'],vec!['+children+'])'
 if n.nodeType==n.CDATA_SECTION_NODE:return 'XmlNode::CData{text:'+q(n.data)+'.into()}'
 if n.nodeType==n.TEXT_NODE:return 'XmlNode::Text{text:'+q(n.data)+'.into()}'
 return 'XmlNode::Other'
root=node(minidom.parseString(fixture['worksheet']).documentElement)
expected=','.join('('+str(c['row'])+','+str(c['column'])+',['+','.join(map(str,c['path']))+'])' for c in fixture['cells'])
insertion=(base/'🧬️schema/🗣️vocabulary/🧭️revision/insertion.rs').read_text().split('\n',1)[1]
tests=r'''
#[test]fn neutral_cells_obey_small_grants(){let root=ROOT;let expected=&[EXPECTED];for grant in [1,2,7]{let mut cursor=WorksheetCellCursor::default();let mut seen=Vec::new();let mut complete=false;for _ in 0..100000{let(work,status)=cursor.advance(&root,grant).unwrap();assert!(work<=grant);match status{WorksheetCellStatus::Cell(p)=>seen.push((p.row,p.col,p.path)),WorksheetCellStatus::Complete=>{complete=true;break},_=>{}}}assert!(complete);assert_eq!(&seen,expected);}}
#[test]fn overlay_inserted_array_cell_preserves_positions(){let root=xml("worksheet",&[("xmlns",SML_NS)],vec![xml("sheetData",&[],vec![xml("row",&[("r","1")],vec![xml("c",&[("r","B1")],vec![])])])]);let inserted=xml("c",&[("r","A1")],vec![xml("f",&[("t","array")],vec![XmlNode::Text{text:"1+2".into()}])]);let view=insertion::WorksheetInsertionView::new(&root,&inserted,insertion::WorksheetChildInsertion::Cell{sheet_data:0,row:0,cell:0}).unwrap();let mut cursor=WorksheetCellCursor::default();let mut seen=Vec::new();for _ in 0..10000{let(_,status)=cursor.advance_in(&view,1).unwrap();match status{WorksheetCellStatus::Cell(p)=>seen.push((p.row,p.col,p.path)),WorksheetCellStatus::Complete=>break,_=>{}}}assert_eq!(seen,vec![(1,0,[0,0,0]),(1,1,[0,0,1])]);}
'''.replace('ROOT',root).replace('EXPECTED',expected)
pre += '\nextern crate self as semio_s_artifact_stdio_xlsx_base_vocabulary;extern crate self as semio_s_artifact_stdio_xml;pub mod schema{pub mod snapshot{pub use crate::XmlNode;}}pub mod revision{pub use crate::{MaterializedRevisionView,XmlRevisionView};}\n'
text='\n'.join([pre,names,attribute,axis,revision,'mod stable {use super::XmlRevisionView;pub trait StableRevisionView:XmlRevisionView{}}','mod insertion {'+insertion+'}','mod worksheet_cells {'+cell+'}','use worksheet_cells::*;',tests]);out=ticket/'🗑️generated/worksheet-cells-native';r=subprocess.run(['rustc','--crate-name','worksheet_cells','--edition','2021','--test','-','-o',str(out)],input=text,text=True,capture_output=True)
if r.returncode:print(r.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(out)],text=True,capture_output=True);print(r.stdout);print(r.stderr);raise SystemExit(r.returncode)
