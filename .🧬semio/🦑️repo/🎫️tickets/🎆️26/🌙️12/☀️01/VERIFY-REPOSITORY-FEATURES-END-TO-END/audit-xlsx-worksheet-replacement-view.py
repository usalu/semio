'''🧪 Verify staged XLSX child identity and traversal against an independent XML reader.'''
from pathlib import Path
import shutil
import subprocess
import tempfile
import xml.etree.ElementTree as ET

ticket = Path(__file__).parent
xlsx = next(Path("✏️s").glob("*/🗄️stdio/🗿️artifacts/📕️xlsx"))
source = next(xlsx.rglob("🧭️revision/insertion.rs")).parent
fixture = ET.fromstring('<worksheet><sheetData><row><c r="A1"/><c r="B1"><v>9</v></c><c r="C1"><f>1</f></c></row></sheetData></worksheet>')
expected = ",".join(cell.attrib["r"] for cell in fixture.findall(".//c"))
probe = r'''
#[derive(Debug)]
enum XmlNode { Element { name: String, children: Vec<XmlNode> }, Text }
trait XmlRevisionView {
    type Node: Copy;
    fn root(&self) -> Self::Node;
    fn header(&self, node: Self::Node) -> (&XmlNode,Option<usize>);
    fn child(&self, node: Self::Node, index: usize) -> Option<Self::Node>;
}
mod stable { pub trait StableRevisionView: super::XmlRevisionView {} }
#[path = "INSERTION_FILE"] mod insertion;
#[path = "REPLACEMENT_FILE"] mod replacement;
use insertion::{WorksheetChildInsertion, WorksheetInsertionView};
use replacement::WorksheetCellReplacementView;
fn element(name: &str, children: Vec<XmlNode>) -> XmlNode { XmlNode::Element { name:name.into(), children } }
fn children(node:&XmlNode)->&[XmlNode] {
    let XmlNode::Element{children,..}=node else { panic!("expected fixture element") };
    children
}
fn main() {
    let c = |label| element("c",vec![element(label,vec![])]);
    let root = element("worksheet",vec![element("sheetData",vec![element("row",vec![c("A1"),c("B1")])])]);
    let inserted = c("C1");
    let changed = element("c",vec![element("B1",vec![]),XmlNode::Text]);
    let row = &children(&children(&root)[0])[0];
    let [a,b] = children(row) else { panic!("two original cells") };
    let inserted_view = WorksheetInsertionView::new(&root,&inserted,WorksheetChildInsertion::Cell { sheet_data:0,row:0,cell:2 }).unwrap();
    let edited = WorksheetCellReplacementView::new(inserted_view,[0,0,1],b,&changed).unwrap();
    let data = edited.child(edited.root(),0).unwrap();
    let edit_row = edited.child(data,0).unwrap();
    assert_eq!(edited.header(edit_row).1,Some(3));
    let cells: Vec<_> = (0..3).map(|i|edited.child(edit_row,i).unwrap()).collect();
    assert!(std::ptr::eq(cells[0],a)&&std::ptr::eq(cells[1],&changed)&&std::ptr::eq(cells[2],&inserted));
    assert_eq!(edited.header(cells[1]).1,Some(2));
    assert!(matches!(edited.child(cells[1],1),Some(XmlNode::Text)));
    assert!(WorksheetCellReplacementView::new(inserted_view,[0,0,1],&inserted,&changed).is_err());
    assert!(WorksheetCellReplacementView::new(inserted_view,[0,0,1],b,row).is_err());
    assert!(WorksheetCellReplacementView::new(inserted_view,[0,0,3],b,&changed).is_err());
    let next = c("B1");
    assert!(WorksheetCellReplacementView::new(edited,[0,0,1],b,&next).is_err());
    let later = WorksheetCellReplacementView::new(edited,[0,0,1],&changed,&next).unwrap();
    fn require_stable<V: stable::StableRevisionView>(_: &V) {}
    require_stable(&later);
    assert!(std::ptr::eq(later.child(edit_row,1).unwrap(),&next));
    let another_row = element("row",vec![c("D2")]);
    let row_insertion = WorksheetInsertionView::new(&root,&another_row,WorksheetChildInsertion::Row { sheet_data:0,row:1 }).unwrap();
    let another_value = c("D2");
    let inserted_cell = &children(&another_row)[0];
    let row_replaced = WorksheetCellReplacementView::new(row_insertion,[0,1,0],inserted_cell,&another_value).unwrap();
    assert!(std::ptr::eq(row_replaced.child(&another_row,0).unwrap(),&another_value));
    fn by_name(node: &XmlNode) -> &str { match node { XmlNode::Element{name,..} => name.as_str(), _ => panic!("missing cell marker") } }
    println!("{}", cells.iter().map(|cell|by_name(edited.child(cell,0).unwrap())).collect::<Vec<_>>().join(","));
}
'''
for key, name in (("INSERTION_FILE","insertion.rs"),("REPLACEMENT_FILE","replacement.rs")):
    probe = probe.replace(key, str((source / name).resolve()).replace("\\","\\\\"))
with tempfile.TemporaryDirectory(prefix="overlay-view-",dir=ticket / "🗑️generated") as scratch:
    p = Path(scratch)
    (p / "main.rs").write_text(probe)
    binary = p / "law"
    subprocess.run([shutil.which("rustc"),"--edition=2024",str(p / "main.rs"),"-o",str(binary)],check=True,timeout=30)
    actual = subprocess.check_output([str(binary)],text=True,timeout=15).strip()
    assert actual == expected, (actual, expected)
print("Actual XLSX overlay preserves original, staged and replaced identities and follows independent XML sibling order.")
