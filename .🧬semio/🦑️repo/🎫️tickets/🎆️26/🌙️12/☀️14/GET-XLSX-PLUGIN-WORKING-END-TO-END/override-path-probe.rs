extern crate self as semio_s_artifact_stdio_zip_opc;
pub mod opc {
    #[derive(Default)] pub struct OpcPackage { pub content_types: ContentTypes }
    #[derive(Default)] pub struct ContentTypes { pub overrides: Vec<(String, String)> }
}
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/📘️workbook-selection/override-path.rs"] mod override_path;
use std::io::{self, Read};
fn main() {
    let mut bytes=Vec::new();io::stdin().read_to_end(&mut bytes).unwrap();let mut offset=0;
    fn word(bytes:&[u8],offset:&mut usize)->usize {let value=u32::from_le_bytes(bytes[*offset..*offset+4].try_into().unwrap()) as usize;*offset+=4;value}
    fn text<'a>(bytes:&'a [u8],offset:&mut usize)->&'a str {let length=word(bytes,offset);let value=std::str::from_utf8(&bytes[*offset..*offset+length]).unwrap();*offset+=length;value}
    let path=text(&bytes,&mut offset);let count=word(&bytes,&mut offset);let mut package=opc::OpcPackage::default();for _ in 0..count{package.content_types.overrides.push((text(&bytes,&mut offset).to_owned(),String::new()));}
    for grant in [1,2,7,128] {let mut cursor=override_path::ContentTypeOverrideCursor::default();assert_eq!(cursor.advance(&package,path.as_bytes(),0),(0,false));let mut turns=0;loop{let (used,done)=cursor.advance(&package,path.as_bytes(),grant);assert!(used<=grant);turns+=1;assert!(turns < 100_000);if done {println!("{}",cursor.index().map_or_else(|| "none".into(),|i|i.to_string()));assert_eq!(cursor.advance(&package,path.as_bytes(),grant),(0,true));break;}assert!(used>0);}}
}
