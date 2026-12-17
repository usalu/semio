import {readFile, writeFile, mkdir} from "node:fs/promises";
import {dirname, join, resolve} from "node:path";
import {fileURLToPath} from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const out = join(ticket, "🗑️generated");
await mkdir(out, {recursive:true});
const cursor = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🚪️io/📝️text/📸️snapshot/🧵️document-cursor/🦀️.rs");
let source = await readFile(cursor, "utf8");
const method = await readFile(join(ticket,"xml-open-stack-funded-method.rs"),"utf8");
const tagCapture = await readFile(join(ticket,"xml-tag-capture-candidate.rs"),"utf8") + "\n" + await readFile(join(ticket,"xml-tag-accumulator-candidate.rs"),"utf8");
const anchor = "    /// 📏️ Source bytes scanned or consumed so far.\n";
const stepAnchor = "/// 🧵️ What one bounded advance of an [`XmlDocumentCursor`] produced.\n";
if (source.split(anchor).length !== 2 || source.split(stepAnchor).length !== 2) throw Error("live XML cursor changed");
source = source.replace("//!", "//").replace(stepAnchor, tagCapture + "\n" + "pub enum XmlStackAdvance { NoWork, NeedsOpenSlot, NeedsTextBuffer, NeedsTextCapacity, NeedsChildSlot, Advanced(XmlCursorStep) }\n" + stepAnchor).replace(anchor, method + "\n" + anchor);
let prefix = (await readFile(join(ticket,"xml-retire-transfer-harness.rs"),"utf8")).split("use codec::cursor::{CursorRetireRecord")[0];
prefix = prefix.replace('#[path = "__OVERLAY_PATH__"] pub mod cursor;', 'pub mod cursor {\n' + source + '\n}');
const stub = `
extern crate self as semio_framework_value;
#[derive(Clone,Copy,Default)] pub struct RetirementDemand {pub copy_bytes:usize,pub capacity_bytes:usize,pub release_bytes:usize,pub depth:usize}
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq)] pub struct RetainedCloneProgress {pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}
#[derive(Clone,Copy,Default)] pub struct Grant {pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_release_bytes:usize,pub maximum_depth:usize}
#[derive(Debug)] pub struct ValueError; pub enum ValueRefusalKind {InvariantViolated,WorkLimit,AllocationFailed}
impl ValueError {pub fn literal(_:ValueRefusalKind,_:&str)->Self{Self} pub fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}
pub struct RetainedAllocationEffect<'a> {pub grant:Grant,pub work:u64,pub actual:&'a mut Option<usize>}
impl RetainedAllocationEffect<'_> {pub fn grant(&self)->Grant{self.grant} pub fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.work)} pub fn actual(&mut self)->&mut Option<usize>{self.actual} pub fn performed(&mut self,n:u64)->Result<bool,ValueError>{if self.work<n{return Ok(false)}self.work-=n;Ok(true)}}
`;
let tests = `
use codec::cursor::{XmlDocumentCursor,XmlStackAdvance,XmlCursorStep};
fn fund_child(c:&mut XmlDocumentCursor){let before=c.consumed();let d=c.child_growth_demand(1).unwrap();let g=Grant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let mut a=None;let mut denied=RetainedAllocationEffect{grant:g,work:1,actual:&mut a};assert_eq!(c.grow_pending_children(1,&mut denied).unwrap(),RetainedCloneProgress::default());assert!(a.is_none());assert_eq!(c.consumed(),before);let mut e=RetainedAllocationEffect{grant:g,work:d.copy_bytes as u64,actual:&mut a};let p=c.grow_pending_children(1,&mut e).unwrap();assert_eq!(a,Some(p.retained_capacity_bytes));assert_eq!(p.released_bytes,d.release_bytes);assert_eq!(c.consumed(),before);}
#[test] fn exact_xml_seam_denies_axes_then_blocks_nested_push(){
 let mut c=XmlDocumentCursor::new("<svg><g/></svg>".into());let d=c.initial_open_stack_demand(1).unwrap();
 for axis in 0..5 {let mut g=Grant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:0,maximum_depth:d.depth};match axis{0=>g.maximum_items=0,1=>g.maximum_copy_bytes=0,2=>g.maximum_capacity_bytes=0,3=>g.maximum_depth=0,_=>{}}let mut actual=None;let mut e=RetainedAllocationEffect{grant:g,work:u64::from(axis!=4),actual:&mut actual};assert_eq!(c.reserve_initial_open_stack(1,&mut e).unwrap(),RetainedCloneProgress::default());assert_eq!(c.consumed(),0);assert!(actual.is_none());}
 let mut actual=None;let mut e=RetainedAllocationEffect{grant:Grant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:0,maximum_depth:d.depth},work:1,actual:&mut actual};let receipt=c.reserve_initial_open_stack(1,&mut e).unwrap();assert_eq!(actual,Some(receipt.retained_capacity_bytes));
 assert!(matches!(c.advance_with_reserved_open_stack(0).unwrap(),XmlStackAdvance::NoWork));
 loop {let before=c.consumed();match c.advance_with_reserved_open_stack(1).unwrap(){XmlStackAdvance::Advanced(XmlCursorStep::More)=>{},XmlStackAdvance::NeedsOpenSlot=>{assert_eq!(c.consumed(),before);assert!(matches!(c.advance_with_reserved_open_stack(1).unwrap(),XmlStackAdvance::NeedsOpenSlot));assert_eq!(c.consumed(),before);let d=c.open_stack_growth_demand(1).unwrap();let g=Grant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let mut a=None;let mut e=RetainedAllocationEffect{grant:g,work:1,actual:&mut a};assert_eq!(c.grow_open_stack(1,&mut e).unwrap(),RetainedCloneProgress::default());assert_eq!(c.consumed(),before);let mut e=RetainedAllocationEffect{grant:g,work:d.copy_bytes as u64,actual:&mut a};let p=c.grow_open_stack(1,&mut e).unwrap();assert_eq!(p.released_bytes,d.release_bytes);assert!(matches!(c.advance_with_reserved_open_stack(1).unwrap(),XmlStackAdvance::NeedsChildSlot));fund_child(&mut c);assert!(matches!(c.advance_with_reserved_open_stack(1).unwrap(),XmlStackAdvance::Advanced(XmlCursorStep::More)));break},_=>panic!("unexpected outcome")}}
}
#[test] fn exact_text_frontier_waits_for_buffer_and_preserves_utf8_entities(){
 let mut c=XmlDocumentCursor::new("<svg>α&amp;x</svg>".into());let d=c.initial_open_stack_demand(1).unwrap();let mut actual=None;let mut e=RetainedAllocationEffect{grant:Grant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:0,maximum_depth:d.depth},work:1,actual:&mut actual};c.reserve_initial_open_stack(1,&mut e).unwrap();
 loop{let before=c.consumed();match c.advance_with_reserved_open_stack(1).unwrap(){XmlStackAdvance::Advanced(XmlCursorStep::More)=>{},XmlStackAdvance::NeedsTextBuffer=>{assert_eq!(c.consumed(),before);assert!(matches!(c.advance_with_reserved_open_stack(1).unwrap(),XmlStackAdvance::NeedsTextBuffer));let d=c.initial_text_buffer_demand(16).unwrap();let mut marker=None;let mut denied=RetainedAllocationEffect{grant:Grant::default(),work:1,actual:&mut marker};assert_eq!(c.reserve_initial_text_buffer(16,&mut denied).unwrap(),RetainedCloneProgress::default());assert!(marker.is_none());assert_eq!(c.consumed(),before);let mut funded=RetainedAllocationEffect{grant:Grant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:0,maximum_depth:d.depth},work:1,actual:&mut marker};let p=c.reserve_initial_text_buffer(16,&mut funded).unwrap();assert_eq!(marker,Some(p.retained_capacity_bytes));break},_=>panic!("unexpected text frontier")}}
 loop{match c.advance_with_reserved_open_stack(1).unwrap(){XmlStackAdvance::Advanced(XmlCursorStep::More)=>{},XmlStackAdvance::NeedsChildSlot=>fund_child(&mut c),XmlStackAdvance::Advanced(XmlCursorStep::Complete(doc))=>{let Some(schema::snapshot::XmlNode::Element{children,..})=doc.root else {panic!("missing root")};assert!(matches!(&children[0],schema::snapshot::XmlNode::Text{text} if text=="α&x"));break},_=>panic!("unexpected text gate")}}
}
#[test] fn insufficient_text_capacity_yields_without_consuming_utf8(){
 let mut c=XmlDocumentCursor::new("<svg>α</svg>".into());let d=c.initial_open_stack_demand(1).unwrap();let mut a=None;let mut e=RetainedAllocationEffect{grant:Grant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:0,maximum_depth:d.depth},work:1,actual:&mut a};c.reserve_initial_open_stack(1,&mut e).unwrap();
 loop{if matches!(c.advance_with_reserved_open_stack(1).unwrap(),XmlStackAdvance::NeedsTextBuffer){break}}
 let d=c.initial_text_buffer_demand(1).unwrap();let mut a=None;let mut e=RetainedAllocationEffect{grant:Grant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:0,maximum_depth:d.depth},work:1,actual:&mut a};c.reserve_initial_text_buffer(1,&mut e).unwrap();let before=c.consumed();assert!(matches!(c.advance_with_reserved_open_stack(1).unwrap(),XmlStackAdvance::NeedsTextCapacity));assert_eq!(c.consumed(),before);assert!(matches!(c.advance_with_reserved_open_stack(1).unwrap(),XmlStackAdvance::NeedsTextCapacity));assert_eq!(c.consumed(),before);
}
#[test] fn funded_child_growth_preserves_existing_sibling(){
 let mut c=XmlDocumentCursor::new("<svg><g/><g/></svg>".into());let d=c.initial_open_stack_demand(2).unwrap();let mut a=None;let mut e=RetainedAllocationEffect{grant:Grant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:0,maximum_depth:d.depth},work:1,actual:&mut a};c.reserve_initial_open_stack(2,&mut e).unwrap();let mut allocations=0;
 loop{match c.advance_with_reserved_open_stack(1).unwrap(){XmlStackAdvance::Advanced(XmlCursorStep::More)=>{},XmlStackAdvance::NeedsChildSlot=>{let d=c.child_growth_demand(1).unwrap();if allocations==0{assert_eq!(d.release_bytes,0)}else{assert!(d.release_bytes>0)}fund_child(&mut c);allocations+=1},XmlStackAdvance::Advanced(XmlCursorStep::Complete(doc))=>{let Some(schema::snapshot::XmlNode::Element{children,..})=doc.root else{panic!("missing root")};assert_eq!(children.len(),2);assert!(children.iter().all(|n|matches!(n,schema::snapshot::XmlNode::Element{name,..} if name=="g")));break},_=>panic!("unexpected child frontier")}}
 assert_eq!(allocations,2);
}
`;
tests += `
#[test] fn funded_text_growth_resumes_utf8_without_losing_existing_text(){
 let mut c=XmlDocumentCursor::new("<svg>aα&amp;b</svg>".into());let d=c.initial_open_stack_demand(1).unwrap();let mut a=None;let mut e=RetainedAllocationEffect{grant:Grant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:0,maximum_depth:d.depth},work:1,actual:&mut a};c.reserve_initial_open_stack(1,&mut e).unwrap();
 loop{if matches!(c.advance_with_reserved_open_stack(1).unwrap(),XmlStackAdvance::NeedsTextBuffer){break}}
 let d=c.initial_text_buffer_demand(1).unwrap();let mut a=None;let mut e=RetainedAllocationEffect{grant:Grant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:0,maximum_depth:d.depth},work:1,actual:&mut a};c.reserve_initial_text_buffer(1,&mut e).unwrap();
 let mut grew=0;loop{let before=c.consumed();match c.advance_with_reserved_open_stack(1).unwrap(){XmlStackAdvance::Advanced(XmlCursorStep::More)=>{},XmlStackAdvance::NeedsTextCapacity=>{let d=c.text_buffer_growth_demand(8).unwrap();let g=Grant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};for axis in 0..6{let mut denied=g;match axis{0=>denied.maximum_items=0,1=>denied.maximum_copy_bytes=0,2=>denied.maximum_capacity_bytes=0,3=>denied.maximum_release_bytes=0,4=>denied.maximum_depth=0,_=>{}}let mut marker=None;let mut e=RetainedAllocationEffect{grant:denied,work:if axis==5{0}else{d.copy_bytes as u64},actual:&mut marker};assert_eq!(c.grow_text_buffer(8,&mut e).unwrap(),RetainedCloneProgress::default());assert!(marker.is_none());assert_eq!(c.consumed(),before);}let mut marker=None;let mut e=RetainedAllocationEffect{grant:g,work:d.copy_bytes as u64,actual:&mut marker};let p=c.grow_text_buffer(8,&mut e).unwrap();assert_eq!(p.released_bytes,d.release_bytes);assert_eq!(marker,Some(p.retained_capacity_bytes));grew+=1},XmlStackAdvance::NeedsChildSlot=>fund_child(&mut c),XmlStackAdvance::Advanced(XmlCursorStep::Complete(doc))=>{let Some(schema::snapshot::XmlNode::Element{children,..})=doc.root else{panic!("missing root")};assert!(matches!(&children[0],schema::snapshot::XmlNode::Text{text} if text=="aα&b"));break},_=>panic!("unexpected outcome")}}assert_eq!(grew,1);
}
`;
tests += `
#[test] fn funded_tag_capture_stops_before_eager_parse_and_holds_ranges(){
 use codec::cursor::{XmlTagCaptureTurn,XmlTagItem,XmlTagCapture};
 let source="<svg a=\\\"α&amp;x\\\" b=\\\"y\\\"/>";let mut c=XmlDocumentCursor::new(source.into());let mut cap:Option<XmlTagCapture>=None;
 let grant=Grant{maximum_items:1,maximum_copy_bytes:std::mem::size_of::<Option<XmlTagCapture>>(),maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
 let mut a=None;let mut denied=RetainedAllocationEffect{grant:Grant::default(),work:1,actual:&mut a};
 loop{let before=c.consumed();let result=c.advance_with_tag_capture(&mut cap,false,&mut denied);match result{Ok((XmlTagCaptureTurn::Advanced(step),_))=>{let _=step;},Ok((XmlTagCaptureTurn::Denied,_))=>{assert_eq!(before,c.consumed());break},_=>panic!("expected tag frontier")}}
 assert!(cap.is_none());let before=c.consumed();let mut items=Vec::new();
 loop {let mut marker=None;let mut e=RetainedAllocationEffect{grant,work:32768,actual:&mut marker};let (turn,receipt)=match c.advance_with_tag_capture(&mut cap,false,&mut e){Ok(v)=>v,Err(_)=>panic!("capture failed")};assert_eq!(c.consumed(),before);assert!(marker.is_none());match turn{XmlTagCaptureTurn::Scanned=>assert_eq!(receipt.copied_items,1),XmlTagCaptureTurn::Item(item)=>{let position=cap.as_ref().unwrap().position();let mut marker=None;let mut denied=RetainedAllocationEffect{grant:Grant::default(),work:0,actual:&mut marker};let repeated=c.advance_with_tag_capture(&mut cap,false,&mut denied);assert!(matches!(repeated,Ok((XmlTagCaptureTurn::Item(same),_)) if same==item));assert_eq!(cap.as_ref().unwrap().position(),position);items.push(item);if matches!(item,XmlTagItem::End{..}){break}let mut e=RetainedAllocationEffect{grant,work:32768,actual:&mut marker};assert!(matches!(c.advance_with_tag_capture(&mut cap,true,&mut e),Ok((XmlTagCaptureTurn::Scanned,_))))},_=>panic!("unexpected capture turn")}}
 assert_eq!(items.len(),4);assert!(matches!(items[0],XmlTagItem::Name{start,end} if &source[start..end]=="svg"));assert!(matches!(items[1],XmlTagItem::Attribute{name_start,name_end,value_start,value_end} if &source[name_start..name_end]=="a" && &source[value_start..value_end]=="α&amp;x"));assert!(matches!(items[2],XmlTagItem::Attribute{name_start,name_end,value_start,value_end} if &source[name_start..name_end]=="b" && &source[value_start..value_end]=="y"));assert!(matches!(items[3],XmlTagItem::End{end,empty:true} if end==source.len()));
}
`;
tests += `
#[test] fn captured_tag_builds_owned_names_and_decoded_attributes_before_publication() {
 use codec::cursor::{XmlTagCaptureTurn,XmlTagAccumulator,XmlTagBuffer,XmlTagBuildTurn,XmlTagCommitTurn,XmlTagItem};
 let source="<svg a=\\\"α&amp;x\\\" b=\\\"&#x000000000000000000000041;\\\"/>";let mut c=XmlDocumentCursor::new(source.into());let mut cap=None;let mut owner=Some(XmlTagAccumulator::new());
 let grant=Grant{maximum_items:10,maximum_copy_bytes:32768,maximum_capacity_bytes:32768,maximum_release_bytes:32768,maximum_depth:10};
 loop {
  let mut marker=None;let mut e=RetainedAllocationEffect{grant,work:32768,actual:&mut marker};
  let (turn,_)=match c.advance_with_funded_tag_capture(&mut cap,owner.as_ref().unwrap(),false,&mut e){Ok(v)=>v,Err(_)=>panic!("capture")};
  match turn {
   XmlTagCaptureTurn::Advanced(_)|XmlTagCaptureTurn::Scanned=>{},
   XmlTagCaptureTurn::Item(item)=>{
    let mut marker=None;let mut denied=RetainedAllocationEffect{grant:Grant::default(),work:0,actual:&mut marker};assert!(!c.queue_captured_tag_item(&cap,owner.as_mut().unwrap(),&mut denied).unwrap().0);assert!(c.advance_with_funded_tag_capture(&mut cap,owner.as_ref().unwrap(),true,&mut denied).is_err());let other=XmlDocumentCursor::new(source.into());let mut e=RetainedAllocationEffect{grant,work:32768,actual:&mut marker};assert!(other.queue_captured_tag_item(&cap,owner.as_mut().unwrap(),&mut e).is_err());let mut e=RetainedAllocationEffect{grant,work:32768,actual:&mut marker};assert!(c.queue_captured_tag_item(&cap,owner.as_mut().unwrap(),&mut e).unwrap().0);
    loop {
     let mut marker=None;let mut e=RetainedAllocationEffect{grant,work:32768,actual:&mut marker};
     let (turn,_)=c.advance_tag_accumulator(&cap,owner.as_mut().unwrap(),&mut e).unwrap();
     match turn {
      XmlTagBuildTurn::More=>{},
      XmlTagBuildTurn::NeedsName|XmlTagBuildTurn::NeedsAttributeName|XmlTagBuildTurn::NeedsAttributeValue=>{
       let which=match turn{XmlTagBuildTurn::NeedsName=>XmlTagBuffer::Name,XmlTagBuildTurn::NeedsAttributeName=>XmlTagBuffer::AttributeName,_=>XmlTagBuffer::AttributeValue};
       let mut marker=None;let mut denied=RetainedAllocationEffect{grant:Grant::default(),work:0,actual:&mut marker};
       assert_eq!(owner.as_mut().unwrap().reserve_buffer(which,32,&mut denied).unwrap(),RetainedCloneProgress::default());assert!(marker.is_none());
       let mut e=RetainedAllocationEffect{grant,work:32768,actual:&mut marker};let receipt=owner.as_mut().unwrap().reserve_buffer(which,32,&mut e).unwrap();assert_eq!(marker,Some(receipt.retained_capacity_bytes));
      }
      XmlTagBuildTurn::NeedsAttributeSlot=>{let mut marker=None;let mut e=RetainedAllocationEffect{grant,work:32768,actual:&mut marker};owner.as_mut().unwrap().reserve_attributes(1,&mut e).unwrap();},
      XmlTagBuildTurn::Accepted=>break,
      XmlTagBuildTurn::Complete=>{assert!(matches!(item,XmlTagItem::End{..}));break},
      _=>panic!("build frontier {:?}",turn),
     }
    }
    if matches!(item,XmlTagItem::End{..}){
      let before=c.consumed();let mut marker=None;let mut denied=RetainedAllocationEffect{grant:Grant::default(),work:0,actual:&mut marker};assert!(matches!(c.commit_captured_tag(&mut cap,&mut owner,&mut denied),Ok((XmlTagCommitTurn::Denied,_))));assert_eq!(before,c.consumed());assert!(cap.is_some() && owner.is_some());
      let mut e=RetainedAllocationEffect{grant,work:32768,actual:&mut marker};assert!(matches!(c.commit_captured_tag(&mut cap,&mut owner,&mut e),Ok((XmlTagCommitTurn::Committed,_))));assert!(cap.is_none() && owner.is_none());break
    }
    let mut marker=None;let mut e=RetainedAllocationEffect{grant,work:32768,actual:&mut marker};assert!(matches!(c.advance_with_funded_tag_capture(&mut cap,owner.as_ref().unwrap(),true,&mut e),Ok((XmlTagCaptureTurn::Scanned,_))));
   }
   _=>panic!("unexpected capture frontier"),
  }
 }
 loop {match c.advance_with_reserved_open_stack(1).unwrap(){XmlStackAdvance::Advanced(XmlCursorStep::More)=>{},XmlStackAdvance::Advanced(XmlCursorStep::Complete(doc))=>{let Some(schema::snapshot::XmlNode::Element{name,attrs,..})=doc.root else {panic!("missing root")};assert_eq!(name,"svg");assert_eq!(attrs.len(),2);assert_eq!((&*attrs[0].name,&*attrs[0].value),("a","α&x"));assert_eq!((&*attrs[1].name,&*attrs[1].value),("b","A"));break},_=>panic!("unexpected finish")}}
}
`;
await writeFile(join(out,"xml-funded-stack-harness.rs"),stub+prefix.replace("#![allow(dead_code,private_interfaces)]", "")+tests);
