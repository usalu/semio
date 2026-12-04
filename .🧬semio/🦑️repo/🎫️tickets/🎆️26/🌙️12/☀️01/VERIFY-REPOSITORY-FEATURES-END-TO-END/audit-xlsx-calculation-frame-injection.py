
frame=(retained/"semantic-frame.rs").resolve()
types=r'''
pub mod diff {
 use super::snapshot::XmlNode;
 pub struct XmlChildAdded{pub index:usize,pub item:XmlNode} pub struct XmlChildModified{pub index:usize,pub diff:XmlNodeDiff}
 #[derive(Default)]pub struct XmlChildrenDiff{pub added:Vec<XmlChildAdded>,pub modified:Vec<XmlChildModified>,pub removed:Vec<usize>}
 #[derive(Default)]pub struct XmlDiff{pub root:Option<XmlNodeDiff>} #[derive(Default)]pub struct XmlElementDiff{pub children:Option<XmlChildrenDiff>}
 pub enum XmlNodeDiff{Replace{node:Option<XmlNode>},Element(XmlElementDiff)}
}
'''
s=s.replace("pub mod schema { pub mod snapshot {","pub mod schema { "+types+" pub mod snapshot {")
more=r'''
pub mod standards{pub mod v_ecma_376{pub mod subsets{pub mod base{pub mod schema{pub mod diff{
 use crate::schema::diff::XmlDiff;
 #[derive(Default)]pub struct XlsxDiff{pub xml_parts:Option<XlsxXmlPartsDelta>}
 pub struct XlsxXmlPartDiff{pub content_type:Option<String>,pub document:Option<XmlDiff>}
 pub struct XlsxXmlPartModification{pub id:String,pub patch:XlsxXmlPartDiff}
 #[derive(Default)]pub struct XlsxXmlPartsDelta{pub modified:Vec<XlsxXmlPartModification>}
}}}}}}
#[path="FRAME"] mod frame;
struct Mutation{path:String,node:Option<XmlNode>,index:Option<usize>}
impl frame::CalculationInverse for Mutation{fn inverse_calculation(path:String,node:Option<XmlNode>,index:Option<usize>)->Self{Self{path,node,index}}}
fn frame_law(){
 use retained_clone::{RetainedCloneRef,OriginalSourceTurnIssuerIdentity};use frame::{CalculationFrameInputs as I,CalculationDecision as D};
 let root=e("workbook",vec![a("xmlns",SML_NS)],vec![e("calcPr",vec![],vec![])]);let mutation=Mutation{path:String::new(),node:None,index:None};let mr=RetainedCloneRef{value:&mutation,id:(1,1,1,1)};let rr=RetainedCloneRef{value:&root,id:(1,2,2,2)};
 for decision in [D::NoChange,D::Insert(1),D::Remove(1),D::Replace(1)]{let write=matches!(decision,D::Insert(_)|D::Replace(_));let old=matches!(decision,D::Remove(_)|D::Replace(_));let mut x=I{decision,mutation:mr.id,root:rr.id,issuer:OriginalSourceTurnIssuerIdentity(7),diff_path:Some("xl/workbook.xml".into()),inverse_path:Some("xl/workbook.xml".into()),authored:write.then(||e("calcPr",vec![a("calcMode","auto")],vec![])),previous:old.then(||e("calcPr",vec![a("calcMode","manual")],vec![])),added:Some(Vec::with_capacity(1)),modified:Some(Vec::with_capacity(1)),removed:Some(Vec::with_capacity(1)),parts:Some(Vec::with_capacity(1)),inverse:Some(Vec::with_capacity(usize::from(!matches!(decision,D::NoChange))))};let mut diff=None;let mut inverse=None;let(q,w)=frame::calculation_frame_quote::<Mutation>();let changed=if matches!(decision,D::NoChange){D::Insert(0)}else{D::NoChange};assert!(frame::frame_calculation(changed,mr,rr,&mut x,&mut diff,&mut inverse,&mut effect(q.copy_bytes,w,7)).result.is_err());let wrong=RetainedCloneRef{value:&mutation,id:(1,1,1,9)};assert!(frame::frame_calculation(decision,wrong,rr,&mut x,&mut diff,&mut inverse,&mut effect(q.copy_bytes,w,7)).result.is_err());assert!(frame::frame_calculation(decision,mr,rr,&mut x,&mut diff,&mut inverse,&mut effect(q.copy_bytes-1,w,7)).result.unwrap().is_none());assert!(frame::frame_calculation(decision,mr,rr,&mut x,&mut diff,&mut inverse,&mut effect(q.copy_bytes,w-1,7)).result.unwrap().is_none());assert!(frame::frame_calculation(decision,mr,rr,&mut x,&mut diff,&mut inverse,&mut effect(q.copy_bytes,w,8)).result.is_err());assert!(frame::frame_calculation(decision,mr,rr,&mut x,&mut diff,&mut inverse,&mut effect(q.copy_bytes,w,7)).result.unwrap().is_some());let d=diff.unwrap();let inv=inverse.unwrap();if matches!(decision,D::NoChange){assert!(d.xml_parts.is_none());assert!(inv.is_empty());continue}let parts=d.xml_parts.unwrap().modified;assert_eq!(parts.len(),1);assert_eq!(parts[0].id,"xl/workbook.xml");let child=match parts[0].patch.document.as_ref().unwrap().root.as_ref().unwrap(){schema::diff::XmlNodeDiff::Element(e)=>e.children.as_ref().unwrap(),_=>panic!()};match decision{D::Insert(i)=>assert_eq!(child.added[0].index,i),D::Remove(i)=>assert_eq!(child.removed[0],i),D::Replace(i)=>assert_eq!(child.modified[0].index,i),_=>unreachable!()}assert_eq!(inv.len(),1);assert_eq!(inv[0].path,"xl/workbook.xml");assert_eq!(inv[0].index,if old{Some(1)}else{None});assert_eq!(inv[0].node.is_some(),old);if old{let Some(XmlNode::Element{attrs,..})=&inv[0].node else{panic!()};assert_eq!(attrs[0].value,"manual");}
 }
}
'''.replace("FRAME",str(frame))
s=s.replace("fn main(){paid();",more+"\nfn main(){paid();frame_law();",1)
