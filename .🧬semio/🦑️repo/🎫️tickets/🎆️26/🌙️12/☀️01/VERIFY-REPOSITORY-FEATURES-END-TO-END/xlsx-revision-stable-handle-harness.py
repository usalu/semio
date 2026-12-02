"""🧪 Compare staged handle traversal with current canonical revision hashing."""
from pathlib import Path
root = Path.cwd()
ticket = Path(__file__).parent
source = next(p for p in (root / "✏️s").rglob("🧭️revision/🦀️.rs") if "pub struct RevisionHashStream" in p.read_text()).read_text()
start = source.rfind("#[derive", 0, source.index("pub struct RevisionHashStream"))
end = source.rfind("#[derive", 0, source.index("pub struct RevisionAddressCursor"))
header = r'''
#[derive(Clone, Debug)] struct Attr { name: String, value: String }
#[derive(Clone, Debug)] pub enum XmlNode { Element { name: String, attrs: Vec<Attr>, children: Vec<XmlNode> }, Text { text: String }, CData { text: String }, Comment { text: String }, ProcessingInstruction { target: String, data: String } }
'''
stage = str((ticket / "xlsx-revision-stable-handle-stage.rs").resolve())
module = "\n#[path = " + chr(34) + stage + chr(34) + "] mod stable;\n"
tests = r'''
#[cfg(test)] mod tests {
use super::*;
struct Arena { nodes: Vec<XmlNode>, children: Vec<Vec<usize>> }
impl Arena {
 fn new(root: &XmlNode) -> Self { let mut out=Self {nodes:vec![],children:vec![]}; out.add(root); out }
 fn add(&mut self, node: &XmlNode) -> usize {
  let id=self.nodes.len();
  let shallow=match node { XmlNode::Element {name,attrs,..} => XmlNode::Element {name:name.clone(),attrs:attrs.clone(),children:vec![]}, _ => node.clone() };
  self.nodes.push(shallow); self.children.push(vec![]);
  if let XmlNode::Element { children,.. }=node { for child in children { let next=self.add(child); self.children[id].push(next); } }
  id
 }
}
impl XmlRevisionView for Arena {
 type Node=usize;
 fn root(&self)->usize { 0 }
 fn header(&self,n:usize)->(&XmlNode,Option<usize>) { (&self.nodes[n], if matches!(self.nodes[n],XmlNode::Element {..}) {Some(self.children[n].len())} else {None}) }
 fn child(&self,n:usize,i:usize)->Option<usize> {self.children.get(n)?.get(i).copied()}
}
impl stable::StableRevisionView for Arena {}
fn compare(root:&XmlNode, recursive:bool) {
 let arena=Arena::new(root); let mut old=RevisionTreeCursor::new(recursive); let mut before=RevisionHashStream::default(); let mut old_frames=vec![RevisionTreeFrame::default();arena.nodes.len()+1];
 assert!(matches!(old.advance(&mut before,root,&mut old_frames,1),Ok((0,RevisionTreeStatus::NeedBudget(2)))));
 loop { if matches!(old.advance(&mut before,root,&mut old_frames,usize::MAX).unwrap().1,RevisionTreeStatus::Complete) {break} }
 let mut new=stable::StableRevisionTreeCursor::new(recursive); let mut after=RevisionHashStream::default(); let mut frames=vec![];
 assert!(matches!(new.advance(&mut after,&arena,&mut frames,0),Ok((0,stable::StableRevisionStatus::Progress))));
 for _ in 0..1_000_000 { let (work,status)=new.advance(&mut after,&arena,&mut frames,1).unwrap(); assert!(work<=1); match status {stable::StableRevisionStatus::NeedFrames(n)=> { assert_eq!(work,0); frames.resize(n,None); }, stable::StableRevisionStatus::Complete=> {assert_eq!(before,after); assert!(matches!(new.advance(&mut after,&arena,&mut frames,1),Ok((0,stable::StableRevisionStatus::Complete)))); return}, _=>() } }
 panic!("cursor did not finish")
}
#[test] fn neutral_xml_revision_fixture() {
 let root=XmlNode::Element{name:"sheetData".into(),attrs:vec![],children:vec![XmlNode::Element{name:"row".into(),attrs:vec![Attr{name:"r".into(),value:"1".into()}],children:vec![XmlNode::Text{text:"Ä".into()}]}]};
 compare(&root,true); let mut cursor=RevisionTreeCursor::new(true); let mut hash=RevisionHashStream::default(); let mut frames=vec![RevisionTreeFrame::default();4];
 assert!(matches!(cursor.advance(&mut hash,&root,&mut frames,usize::MAX),Ok((_,RevisionTreeStatus::Complete)))); assert_eq!(hash.revision(),"3a875654c164ebf7");
}
#[test] fn arbitrary_depth_and_all_node_kinds_match_canonical() {
 let mut node=XmlNode::Text{text:"Ä".into()}; for _ in 0..300 {node=XmlNode::Element{name:"n".into(),attrs:vec![],children:vec![node]};}
 compare(&node,true); compare(&node,false);
 let root=XmlNode::Element{name:"r".into(),attrs:vec![Attr{name:"a".into(),value:"v".into()}],children:vec![XmlNode::Text{text:"a".into()},XmlNode::CData{text:"b".into()},XmlNode::Comment{text:"c".into()},XmlNode::ProcessingInstruction{target:"p".into(),data:"d".into()}]}; compare(&root,true);
}
}
'''
out = ticket / "🗑️generated/xlsx-revision-stable-handle-harness.rs"
out.write_text(header + source[start:end] + module + tests)
print(out)
