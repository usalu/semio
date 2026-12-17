extern crate self as semio_s_artifact_stdio_svg;
pub mod schema { pub mod snapshot {
    #[derive(Debug,PartialEq)] pub struct SvgDocument {pub root:Option<i32>,pub metadata:String}
}}
pub mod standards { pub mod v1_1 {pub mod subsets {pub mod base {pub mod io {pub mod text {pub mod snapshot {
    use crate::schema::snapshot::SvgDocument;
    pub struct SvgXmlInput {pub bound:Option<SvgDocument>,pub cancelled:bool}
    impl SvgXmlInput {pub fn take_bound(&mut self)->Result<SvgDocument,String>{if self.cancelled{return Err("cancelled".into())}self.bound.take().ok_or("not ready".into())}}
}}}}}}}
use schema::snapshot::SvgDocument;
use standards::v1_1::subsets::base::io::text::snapshot::SvgXmlInput;
struct SvgImportJob {root:i32}
impl SvgImportJob {
    fn from_svg_root(root:&mut Option<i32>,_:&str)->Result<Self,String>{
        if root.as_ref()!=Some(&1){return Err("invalid viewport".into())}
        Ok(Self{root:root.take().unwrap()})
    }
    include!("draw-svg-input-boundary-method.rs");
}
#[test]
fn not_ready_or_cancelled_never_transfers(){
    let mut input=SvgXmlInput{bound:None,cancelled:false};let mut slot=None;
    assert!(SvgImportJob::from_svg_xml_input(&mut input,&mut slot,"id").is_err());assert!(slot.is_none());
    input.bound=Some(SvgDocument{root:Some(1),metadata:"m".into()});input.cancelled=true;
    assert!(SvgImportJob::from_svg_xml_input(&mut input,&mut slot,"id").is_err());assert!(slot.is_none());assert!(input.bound.is_some());
}
#[test]
fn success_moves_root_and_retains_metadata(){
    let mut input=SvgXmlInput{bound:Some(SvgDocument{root:Some(1),metadata:"m".into()}),cancelled:false};let mut slot=None;
    let job=SvgImportJob::from_svg_xml_input(&mut input,&mut slot,"id").unwrap();assert_eq!(job.root,1);
    assert_eq!(slot.unwrap(),SvgDocument{root:None,metadata:"m".into()});
}
#[test]
fn refusal_retains_root_and_empty_id_never_consumes(){
    let mut input=SvgXmlInput{bound:Some(SvgDocument{root:Some(2),metadata:"m".into()}),cancelled:false};let mut slot=None;
    assert!(SvgImportJob::from_svg_xml_input(&mut input,&mut slot,"").is_err());assert!(input.bound.is_some());
    assert!(SvgImportJob::from_svg_xml_input(&mut input,&mut slot,"id").is_err());
    assert_eq!(slot.unwrap(),SvgDocument{root:Some(2),metadata:"m".into()});
}
