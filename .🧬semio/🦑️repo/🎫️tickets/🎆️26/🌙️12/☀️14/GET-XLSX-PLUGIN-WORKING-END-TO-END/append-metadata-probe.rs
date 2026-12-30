extern crate self as semio_s_artifact_stdio_xlsx_base_vocabulary;
extern crate self as semio_s_artifact_stdio_xml;
pub mod schema { pub mod snapshot {
    #[derive(Debug)] pub struct XmlAttr { pub name: String, pub value: String }
    #[derive(Debug)] pub enum XmlNode { Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> }, Text { text: String } }
} }
pub const SML_NS: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
pub const SML_NS_STRICT: &str = "http://purl.oclc.org/ooxml/spreadsheetml/main";
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/🏷️qualified-names/🦀️.rs"] mod names;
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/sheet-id.rs"] pub mod sheet_id;
pub use names::{WorksheetNamespaceCursor,WorksheetQualifiedNameCursor};
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/📘️workbook-selection/append-metadata.rs"] mod metadata;
use schema::snapshot::{XmlAttr,XmlNode};
use metadata::{AppendMetadataCursor,AppendMetadataStep};
use std::io::{self,Read};
fn word(b:&[u8],p:&mut usize)->usize {let x=u32::from_le_bytes(b[*p..*p+4].try_into().unwrap()) as usize;*p+=4;x}
fn text(b:&[u8],p:&mut usize)->String{let n=word(b,p);let x=std::str::from_utf8(&b[*p..*p+n]).unwrap().into();*p+=n;x}
fn node(b:&[u8],p:&mut usize)->XmlNode {let tag=b[*p];*p+=1;if tag==1{return XmlNode::Text{text:text(b,p)}}let name=text(b,p);let n=word(b,p);let mut attrs=Vec::new();for _ in 0..n{attrs.push(XmlAttr{name:text(b,p),value:text(b,p)});}let n=word(b,p);let mut children=Vec::new();for _ in 0..n{children.push(node(b,p));}XmlNode::Element{name,attrs,children}}
fn main(){let mut b=Vec::new();io::stdin().read_to_end(&mut b).unwrap();let mut p=0;let count=word(&b,&mut p);let ns=text(&b,&mut p);let root=node(&b,&mut p);assert_eq!(p,b.len());
 for grant in [1,2,7,128]{let mut c=AppendMetadataCursor::default();assert_eq!(c.advance(&root,&ns,count,0),Ok((0,AppendMetadataStep::Pending)));let mut out=Vec::new();for _ in 0..200000{match c.advance(&root,&ns,count,grant){Ok((used,AppendMetadataStep::Pending))=>{assert!(used<=grant);assert!(used>0)},Ok((used,AppendMetadataStep::Field{container,item,attribute,kind,value}))=>{assert!(used<=grant);out.push(format!("{container},{item},{attribute},{kind:?},{value}"));},Ok((used,AppendMetadataStep::Complete))=>{assert!(used<=grant);assert_eq!(c.advance(&root,&ns,count,grant),Ok((0,AppendMetadataStep::Complete)));break},Err(err)=>{out.push(format!("ERROR:{err}"));break}}}println!("{}",out.join(";"));}
}
