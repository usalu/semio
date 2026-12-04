"""🧪 Compare the live single-child XML view with an independent worksheet revision."""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import xml.dom.minidom as xml

ticket = Path(__file__).parent
repo = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
fixture = json.loads((ticket / "xlsx-sparse-undo-revision-law.json").read_text())
module = next(repo.rglob("🧭️revision/🦀️.rs"))
source = module.read_text()
begin = source.rfind("#[derive", 0, source.index("pub struct RevisionHashStream"))
end = source.rfind("#[derive", 0, source.index("pub struct RevisionAddressCursor"))
revision = source[begin:end]
support = r'''
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
static ALLOCATIONS: AtomicUsize=AtomicUsize::new(0);
struct Measure;
#[global_allocator] static ALLOCATOR:Measure=Measure;
unsafe impl GlobalAlloc for Measure {
 unsafe fn alloc(&self,l:Layout)->*mut u8 { ALLOCATIONS.fetch_add(1,Ordering::Relaxed); unsafe {System.alloc(l)} }
 unsafe fn dealloc(&self,p:*mut u8,l:Layout) { unsafe {System.dealloc(p,l)} }
}
#[derive(Clone,Debug,PartialEq)] struct Attr { name:String, value:String }
#[derive(Clone,Debug,PartialEq)] pub enum XmlNode {
 Element{name:String,attrs:Vec<Attr>,children:Vec<XmlNode>},
 Text{text:String},CData{text:String},Comment{text:String},ProcessingInstruction{target:String,data:String},
}
fn element(name:&str,attrs:&[(&str,&str)],children:Vec<XmlNode>)->XmlNode {
 XmlNode::Element{name:name.into(),attrs:attrs.iter().map(|(name,value)|Attr{name:(*name).into(),value:(*value).into()}).collect(),children}
}
fn children(node:&XmlNode)->&[XmlNode]{
 let XmlNode::Element{children,..}=node else{panic!("expected element")};
 children
}
'''
scheduler = r'''
use std::{future::Future, sync::{Arc,Mutex}, task::{Context,Poll,Waker}};
fn poll_revision(root:&Arc<XmlNode>, target:[usize;1], removal:Option<WorksheetChildRemoval>, cut:Option<usize>, stale:bool)->Result<RevisionHashStream,&'static str>{
 let turns=Mutex::new(pinned::RevisionPollTurn::default());
 let active=std::sync::atomic::AtomicBool::new(true);
 let snapshot=Arc::clone(root);
 let mut worker=Box::pin(async{
  let guard=|_:&Arc<XmlNode>|active.load(Ordering::Relaxed);
  fn select(source:&Arc<XmlNode>)->Option<&XmlNode>{Some(source.as_ref())}
  match removal{
   Some(removal)=>pinned::poll_original_removal_revision_seeded_guarded(snapshot,select,target,RevisionHashStream::default(),&turns,guard,removal).await,
   None=>pinned::poll_original_revision_seeded_guarded(snapshot,select,target,RevisionHashStream::default(),&turns,guard).await,
  }
 });
 let mut scheduler=Context::from_waker(Waker::noop());
 let mut in_use=0usize;
 assert!(worker.as_mut().poll(&mut scheduler).is_pending());
 for n in 0..10000{
  if stale && cut==Some(n){active.store(false,Ordering::Relaxed);}
  {
   let mut turn=turns.lock().unwrap();
   turn.funded=true;
   turn.copy_bytes=if n==0{0}else{usize::MAX};
   turn.capacity_bytes=usize::MAX;
   turn.release_bytes=usize::MAX;
   turn.cancel=!stale && cut.is_some_and(|cut|n>=cut);
  }
  let state=worker.as_mut().poll(&mut scheduler);
  let turn=turns.lock().unwrap();
  assert!(turn.work<=1);
  if n==0{assert_eq!((turn.work,turn.copied,turn.reserved),(0,0,0));}
  if let Some(allocation)=turn.page_allocation{assert_eq!(allocation,turn.reserved);}
  in_use+=turn.reserved;
  in_use-=turn.released;
  if let Poll::Ready((returned,path,result))=state{
   assert!(Arc::ptr_eq(&returned,root));
   assert_eq!(path,target);
   assert_eq!(in_use,0);
   return result;
  }
 }
 panic!("revision did not finish")
}
'''
planner_support = r'''use std::collections::BTreeMap;
type Scope=Vec<(String,String)>;
type XmlAttr=Attr;
#[derive(Clone,Debug,PartialEq)]
struct XlsxWorksheetAddress{part_path:String,namespace_uri:String,node_path:Vec<usize>,revision:String}
#[derive(Clone,Debug,PartialEq)]
struct SetArrayAnchor{worksheet:XlsxWorksheetAddress,first_row:u32,first_col:u32,last_row:u32,last_col:u32,row_index:Option<usize>,child_index:usize,result_revision:String,formula:Option<String>}
mod set_array_anchor{pub(super) use crate::SetArrayAnchor;}
#[derive(Debug)] enum XlsxMutation{SetArrayAnchor(SetArrayAnchor)}
struct XlsxSnapshot{root:XmlNode}
struct XlsxPlan{diff:(Vec<usize>,usize),inverse:Vec<XlsxMutation>}
type Planned=Result<XlsxPlan,String>;
fn part_root<'a>(snapshot:&'a XlsxSnapshot,_:&str)->Result<&'a XmlNode,String>{Ok(&snapshot.root)}
fn column_letter(column:u32)->String{((65+column) as u8 as char).to_string()}
fn qualified_like(parent:&str,local:&str)->String{parent.rsplit_once(':').map_or_else(||local.into(),|(prefix,_)|format!("{prefix}:{local}"))}
fn validate_array_creation_bounds(b:(u32,u32,u32,u32))->Result<(),&'static str>{if b.0>b.2||b.1>b.3{Err("invalid bounds")}else{Ok(())}}
enum XlsxCellValue{Formula{expr:String,cached:Option<()>}}
fn new_cell(name:String,_:&Scope,_:&str,r:&str,value:&XlsxCellValue)->Result<XmlNode,String>{
 let XlsxCellValue::Formula{expr,..}=value;
 Ok(element(&name,&[("r",r)],vec![element(&qualified_like(&name,"f"),&[],vec![XmlNode::Text{text:expr.clone()}])]))
}
fn namespace_scope(s:&[(String,String)],_:&XmlNode)->Scope{s.to_vec()}
fn element_matches(node:&XmlNode,_:&Scope,_:&[&str],name:&str)->Result<bool,String>{
 Ok(matches!(node,XmlNode::Element{name:actual,..} if actual.rsplit(':').next()==Some(name)))
}
fn set_attr(attrs:&mut Vec<Attr>,name:&str,value:Option<String>){
 if let Some(value)=value{attrs.push(Attr{name:name.into(),value});}
}
fn children_leaf(removed:Vec<usize>,_:Vec<()>,_:Vec<()>)->usize {removed[0]}
fn part_diff(_:&str,path:&[usize],index:usize)->(Vec<usize>,usize){(path.to_vec(),index)}
struct Group{anchor_path:Vec<usize>,first_row:u32,first_col:u32,last_row:u32,last_col:u32}
fn array_formula_groups(root:&XmlNode)->Result<Vec<Group>,String>{
 let mut out=vec![];
 for (r,row) in children(&children(root)[1]).iter().enumerate(){
  let XmlNode::Element{children:cells,..}=row else{continue};
  for (c,cell) in cells.iter().enumerate(){
   let XmlNode::Element{attrs,children:parts,..}=cell else{continue};
   let [XmlNode::Element{attrs:formula_attrs,..}]=parts.as_slice() else{continue};
   if !formula_attrs.iter().any(|a|a.name=="t"&&a.value=="array"){continue}
   let address=&attrs.iter().find(|a|a.name=="r").unwrap().value;
   let column=u32::from(address.as_bytes()[0]-b'A');
   let row=address[1..].parse().unwrap();
   out.push(Group{anchor_path:vec![1,r,c],first_row:row,first_col:column,last_row:row,last_col:column})
  }
 }
 Ok(out)
}
mod cell_address{
 use super::*;
 pub struct Resolved<'a>{pub node:&'a XmlNode}
 pub fn scoped_node_at_path<'a>(mut root:&'a XmlNode,path:&[usize])->Result<(&'a XmlNode,Scope),String>{
  for &i in path {root=children(root).get(i).ok_or("missing child")?;}
  Ok((root,vec![]))
 }
 pub fn validate_cell_edit_worksheet_location(_:&XmlNode,path:&[usize])->Result<(),String>{if path==[1]{Ok(())}else{Err("noncanonical sheetData".into())}}
 pub fn worksheet_address_in_view<V:XmlRevisionView>(_:&XlsxSnapshot,path:&str,view:&V,node_path:Vec<usize>)->Result<XlsxWorksheetAddress,String>{
  let mut hash=RevisionHashStream::default();
  hash.append_address_in(view,&node_path)?;
  Ok(XlsxWorksheetAddress{part_path:path.into(),namespace_uri:String::new(),node_path,revision:hash.revision()})
 }
 pub fn resolve_xlsx_worksheet_address<'a>(work:&'a XlsxSnapshot,address:&XlsxWorksheetAddress)->Result<Resolved<'a>,String>{
  let actual=worksheet_address_in_view(work,&address.part_path,&MaterializedRevisionView::new(&work.root),address.node_path.clone())?;
  if actual.revision!=address.revision{return Err("stale revision".into())}
  Ok(Resolved{node:scoped_node_at_path(&work.root,&address.node_path)?.0})
 }
}
'''
planner_source = next(repo.rglob("🧭️canonical-edit/🦀️.rs")).read_text()
def rust_function(name):
    start=planner_source.index("fn "+name+"(")
    return planner_source[start:planner_source.index("\n}",start)+2]
lexemes = (module.parent.parent/"array-anchor-lexemes.rs").read_text()
coordinates = "use std::io::{Cursor, Write};\n" + lexemes[lexemes.index("const REFERENCE_BYTES"):lexemes.index("/// 🏷 Borrows its exact worksheet parent")]
vocabulary = (module.parent.parent/"🦀️.rs").read_text()
column_start = vocabulary.index("fn column_letter_in(")
column_fn = vocabulary[column_start:vocabulary.index("\n}",column_start)+2]
coordinates += "\nconst XLSX_MAX_COLUMN:u32=16_383; const XLSX_MAX_ROW:u32=1_048_576;\n" + column_fn
planner = coordinates + "\n" + "\n".join(map(rust_function,("remove_array_anchor","tag_array_anchor")))
def word(value):
    return value.to_bytes(8, "little")
def field(value):
    data = value.encode()
    return word(len(data)) + data
def header(node):
    if node.nodeType in (node.COMMENT_NODE,node.TEXT_NODE):
        return field(node.data)
    return bytes([0]) + field(node.tagName) + word(node.attributes.length) + b"".join(field(k)+field(v) for k,v in node.attributes.items()) + word(len(node.childNodes))
def document_subtree(node):
    return header(node) + b"".join(map(document_subtree,node.childNodes))
def revision_of(root, index):
    binary = header(root) + word(index) + b"".join(map(header,root.childNodes)) + document_subtree(root.childNodes[index])
    result = 0xcbf29ce484222325
    for byte in binary:
        result = ((result ^ byte) * 0x100000001b3) & ((1<<64)-1)
    return f"{result:016x}"
def string(value):
    return json.dumps(value,ensure_ascii=False)
def rust(node):
    if node.nodeType == node.CDATA_SECTION_NODE:
        return "XmlNode::CData{text:"+string(node.data)+".into()}"
    if node.nodeType == node.COMMENT_NODE:
        return "XmlNode::Comment{text:"+string(node.data)+".into()}"
    if node.nodeType == node.TEXT_NODE:
        return "XmlNode::Text{text:"+string(node.data)+".into()}"
    attributes = ",".join("("+string(k)+","+string(v)+")" for k,v in node.attributes.items())
    return f"element({string(node.tagName)},&[{attributes}],vec!["+",".join(map(rust,node.childNodes))+"])"
tests = []
for case in fixture:
    root = xml.parseString(case["postXml"]).documentElement
    path = case["removed"]
    assert path[0] == 1
    original = rust(root)
    parent = root.childNodes[path[0]]
    if len(path)==3:
        parent = parent.childNodes[path[1]]
        removal = f"WorksheetChildRemoval::Cell{{sheet_data:{path[0]},row:{path[1]},cell:{path[2]}}}"
    else:
        removal = f"WorksheetChildRemoval::Row{{sheet_data:{path[0]},row:{path[1]}}}"
    parent.removeChild(parent.childNodes[path[-1]])
    pre = xml.parseString(case["restoredXml"]).documentElement
    assert root.toxml() == pre.toxml(), case["id"]
    expected = revision_of(root,path[0])
    parent_source = "&children(&children(&root)[1])["+str(path[1])+"]" if len(path)==3 else "&children(&root)[1]"
    row_code = 'None' if len(path)==2 else f'Some({path[1]})'
    first_col = 0 if len(path)==2 else 1
    ambiguous = '''
      let moved=SetArrayAnchor{row_index:None,child_index:0,..edit.clone()};
      assert_eq!(remove_array_anchor(&snapshot,&moved,false).err().unwrap(),"array anchor would change its declared result revision");
    ''' if case["id"]=="existing-empty-row" else ""
    tests.append(f'''{{
      let root={original};
      let materialized={rust(root)};
      let before=ALLOCATIONS.load(Ordering::Relaxed);
      let view=WorksheetRemovalView::new(&root,{removal}).unwrap();
      assert!(WorksheetRemovalView::new(&root,WorksheetChildRemoval::Cell{{sheet_data:0,row:0,cell:0}}).is_err());
      assert!(WorksheetRemovalView::new(&root,WorksheetChildRemoval::Row{{sheet_data:1,row:usize::MAX}}).is_err());
      let parent={parent_source};
      assert_eq!(view.header(parent).1,Some(children(parent).len()-1));
      assert!(view.child(parent,usize::MAX).is_none());
      for i in 0..children(parent).len()-1 {{
       assert!(std::ptr::eq(view.child(parent,i).unwrap(),&children(parent)[i+usize::from(i>={path[-1]})]));
      }}
      let mut hash=RevisionHashStream::default();
      hash.append_address_in(&view,&[1]).unwrap();
      assert_eq!(ALLOCATIONS.load(Ordering::Relaxed),before);
      assert_eq!(hash.revision(),"{expected}");
      let mut cold=RevisionHashStream::default();
      cold.append_address_in(&MaterializedRevisionView::new(&materialized),&[1]).unwrap();
      assert_eq!(hash,cold);
      let root=Arc::new(root);
      let materialized=Arc::new(materialized);
      assert_eq!(poll_revision(&root,[1],Some({removal}),None,false),Ok(hash));
      assert_eq!(poll_revision(&materialized,[1],None,None,false),Ok(hash));
      for cut in 0..25 {{
       assert_eq!(poll_revision(&root,[1],Some({removal}),Some(cut),false),Err("revision cancelled"));
       assert_eq!(poll_revision(&root,[1],Some({removal}),Some(cut),true),Err("revision source authority changed"));
      }}
      assert_eq!(poll_revision(&root,[1],Some(WorksheetChildRemoval::Row{{sheet_data:1,row:usize::MAX}}),None,false),Err("worksheet removal child missing"));


      let snapshot=XlsxSnapshot{{root:root.as_ref().clone()}};
      let worksheet=cell_address::worksheet_address_in_view(&snapshot,"sheet.xml",&MaterializedRevisionView::new(root.as_ref()),vec![1]).unwrap();
      let (row_index,child_index)=({row_code},{path[-1]});
      let edit=SetArrayAnchor{{worksheet,first_row:2,first_col:{first_col},last_row:2,last_col:{first_col},row_index,child_index,result_revision:hash.revision(),formula:None}};
      let XlsxPlan{{diff,inverse}}=remove_array_anchor(&snapshot,&edit,true).unwrap();
      assert_eq!(diff,(vec!{path[:-1]},{path[-1]}));
      let [XlsxMutation::SetArrayAnchor(redo)]=inverse.as_slice() else {{panic!("expected inverse")}};
      assert_eq!(redo.worksheet.revision,hash.revision());
      assert_eq!(redo.formula.as_deref(),Some("1+1"));
      assert!(remove_array_anchor(&snapshot,&SetArrayAnchor{{child_index:usize::MAX,..edit.clone()}},false).is_err());
      let mut stale=edit.clone();stale.worksheet.revision="0000000000000000".into();
      assert!(remove_array_anchor(&snapshot,&stale,false).is_err());
      {ambiguous}
    }}''')
child = module.parent / "removal.rs"
modules = {
    "stable":"🌿️stable-traversal/🦀️.rs", "removal":"removal.rs", "insertion":"insertion.rs",
    "address":"🧭️stable-address/🦀️.rs", "pages":"📚️frame-pages/🦀️.rs", "pinned":"🧷️original-poll/🦀️.rs",
}
includes = "".join(f'#[path="{(module.parent / path).resolve()}"] mod {name};\n' for name,path in modules.items())
with tempfile.TemporaryDirectory(prefix="sparse-undo-revision-",dir=ticket/"🗑️generated") as work:
    place=Path(work)
    code=place/"law.rs"
    exe=place/("law.exe" if __import__("sys").platform=="win32" else "law")
    code.write_text(support+revision+includes+'use removal::*;use insertion::*;\n'+scheduler+planner_support+planner+'fn main(){\n'+'\n'.join(tests)+'\n}\n')
    subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(code),"-o",str(exe)],check=True,timeout=30)
    subprocess.run([str(exe)],check=True,timeout=10)
print(f"Verified {len(tests)} sparse worksheet undo revisions, stable original children, zero overlay allocations and 150 paid cancellation/staleness cuts. Verified cold removal planning, redo binding and forged/stale refusal.")
