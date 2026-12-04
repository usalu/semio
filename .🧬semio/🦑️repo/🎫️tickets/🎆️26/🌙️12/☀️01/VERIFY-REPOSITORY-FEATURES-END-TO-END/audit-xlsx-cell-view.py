"""🧪 Compare real worksheet cursor over revision views against physical worksheet order."""
from pathlib import Path
import ast,shutil,subprocess,tempfile,sys
cache=Path.home()/".cache/uv/archive-v0";sys.path[:0]=[str(p) for p in cache.glob("*") if any((p/n/"__init__.py").is_file() for n in ("openpyxl","et_xmlfile"))]
from openpyxl import Workbook
book=Workbook(); sheet=book.active
for coordinate in ("A1","B1","C1"): sheet[coordinate]=1
assert [(cell.row,cell.column) for row in sheet for cell in row if cell.value is not None]==[(1,1),(1,2),(1,3)]
ticket=Path(__file__).parent
repo=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
prior=ast.parse((ticket/"audit-xlsx-array-one-unit-real.py").read_text())
head=next(ast.literal_eval(n.value) for n in prior.body if isinstance(n,ast.Assign) and any(isinstance(t,ast.Name) and t.id=="head" for t in n.targets))
base=next(repo.glob("**/💡️inferences/🧭️cell-address/🦀️.rs")).parents[2]
address=(base/"💡️inferences/🧭️cell-address/🦀️.rs").read_text()
names=(base/"🗣️vocabulary/🏷️qualified-names/🦀️.rs").read_text();names=names[names.index("/// 🏷️ Incrementally splits"):]
attrs=address[address.index("/// 🏷️ Resumable selection of a sheet"):address.index("/// 📄️ Resumable selection of the first named")]
v=(base/"🗣️vocabulary/🦀️.rs").read_text();axis=v[v.index("/// 🧭️ Specifies which sheetData coordinate"):v.index("/// 🧭️ Visits the first qualified sheetData")]
revision=(base/"🗣️vocabulary/🧭️revision/🦀️.rs").read_text();view=revision[revision.index("pub trait XmlRevisionView"):revision.index("/// 🔤️ A resumable length-prefixed")]
insertion=(base/"🗣️vocabulary/🧭️revision/insertion.rs").read_text();insertion=insertion[insertion.index("/// 📍 Physical insertion site"):].replace("impl StableRevisionView for WorksheetInsertionView<'_> {}","")
cell=base/"💡️inferences/🧭️cell-address/🔎️worksheet-cells/🦀️.rs"
law=r"""
mod insertion {use super::*; INSERTION }
fn element(name:&str,attrs:Vec<XmlAttr>,children:Vec<XmlNode>)->XmlNode{XmlNode::Element{name:name.into(),attrs,children}}
fn attr(name:&str,value:&str)->XmlAttr{XmlAttr{name:name.into(),value:value.into()}}
fn cell(name:&str)->XmlNode{element("c",vec![attr("r",name)],vec![])}
struct Replace<'a>{root:&'a XmlNode,old:&'a XmlNode,new:&'a XmlNode}
impl<'a> XmlRevisionView for Replace<'a>{type Node=&'a XmlNode;fn root(&self)->Self::Node{self.root}fn header(&self,n:Self::Node)->(&XmlNode,Option<usize>){(n,if let XmlNode::Element{children,..}=n{Some(children.len())}else{None})}fn child(&self,n:Self::Node,i:usize)->Option<Self::Node>{if let XmlNode::Element{children,..}=n{let node=children.get(i)?;Some(if std::ptr::eq(node,self.old){self.new}else{node})}else{None}}}
fn scan<V:XmlRevisionView>(view:&V)->Vec<([usize;3],u32,u32)>{let mut c=worksheet_cells::WorksheetCellCursor::default();let mut found=Vec::new();for _ in 0..10000{let(n,s)=c.advance_in(view,1).unwrap();assert!(n<=1);match s{worksheet_cells::WorksheetCellStatus::Cell(p)=>found.push((p.path,p.row,p.col)),worksheet_cells::WorksheetCellStatus::Complete=>return found,_=>{}}}panic!("scan failed")}
fn main(){
 let root=element("worksheet",vec![attr("xmlns",SPREADSHEETML_NAMESPACES[0])],vec![element("sheetData",vec![],vec![element("row",vec![attr("r","1")],vec![cell("A1"),cell("C1")])])]);
 let inserted=cell("B1");let view=insertion::WorksheetInsertionView::new(&root,&inserted,insertion::WorksheetChildInsertion::Cell{sheet_data:0,row:0,cell:1}).unwrap();
 let expected=vec![([0,0,0],1,0),([0,0,1],1,1),([0,0,2],1,2)];assert_eq!(scan(&view),expected);
 let physical=element("worksheet",vec![attr("xmlns",SPREADSHEETML_NAMESPACES[0])],vec![element("sheetData",vec![],vec![element("row",vec![attr("r","1")],vec![cell("A1"),cell("B1"),cell("C1")])])]);assert_eq!(scan(&MaterializedRevisionView::new(&physical)),expected);
 let XmlNode::Element{children,..}=&physical else{panic!()};let XmlNode::Element{children,..}=&children[0] else{panic!()};let XmlNode::Element{children,..}=&children[0] else{panic!()};let replacement=cell("D1");let replaced=Replace{root:&physical,old:&children[1],new:&replacement};let cells=scan(&replaced);assert_eq!(cells,vec![([0,0,0],1,0),([0,0,1],1,3),([0,0,2],1,2)]);
 let mut stored=worksheet_cells::WorksheetCellCursor::default();let mut from_stored=Vec::new();for _ in 0..10000{let(n,s)=stored.advance(&physical,1).unwrap();assert!(n<=1);match s{worksheet_cells::WorksheetCellStatus::Cell(p)=>from_stored.push((p.path,p.row,p.col)),worksheet_cells::WorksheetCellStatus::Complete=>break,_=>{}}}assert_eq!(from_stored,expected);
 println!("view insertion, replacement and stored-root one-unit parity passed");
}
""".replace("INSERTION",insertion)
with tempfile.TemporaryDirectory(prefix="cell-view-",dir=ticket/"🗑️generated") as d:
 d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text("\n".join([head,view,names,attrs,axis,f'#[path="{cell.resolve()}"] mod worksheet_cells;',law]));subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=30);subprocess.run([str(exe)],check=True,timeout=10)
