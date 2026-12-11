mod schema { pub mod snapshot {
#[derive(Default)] pub struct XmlDocument { pub root:Option<XmlNode>,pub doctype:Option<XmlDoctype>,pub declaration:Option<XmlDeclaration>,pub prolog:Vec<XmlNode>,pub epilog:Vec<XmlNode> }
pub struct XmlDeclaration; pub struct XmlDoctype { pub prolog_position:u64 } pub struct XmlAttr;
pub enum XmlNode { Element{name:String,attrs:Vec<XmlAttr>,children:Vec<XmlNode>},CData{text:String},Comment{text:String},ProcessingInstruction{target:String,data:String},Text{text:String} }
pub fn validate_xml_document_boundaries(_: &XmlDocument)->Result<(),String>{Ok(())}
}}
mod owner { use crate::schema::snapshot::*;
pub fn parse_attrs(_: &str,_:&mut usize)->Result<Vec<XmlAttr>,String>{Ok(Vec::new())}
pub fn parse_misc(s:&str,p:&mut usize,_:bool)->Result<(Option<XmlDoctype>,Vec<XmlNode>),String>{skip_ws(s,p);Ok((None,Vec::new()))}
pub fn parse_name(s:&str,p:&mut usize)->Result<String,String>{let n=s[*p..].bytes().take_while(|c|c.is_ascii_alphanumeric()).count();if n==0{return Err("name".into())}let a=*p;*p+=n;Ok(s[a..*p].into())}
pub fn parse_xml_declaration_prolog(_: &str,_:&mut usize)->Result<Option<XmlDeclaration>,String>{Ok(None)}
pub fn skip_ws(s:&str,p:&mut usize){while s.as_bytes().get(*p).is_some_and(|c|c.is_ascii_whitespace()){*p+=1}}
pub fn xml_unescape_text(s:&str)->Result<String,String>{Ok(s.into())}
#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🚪️io/📝️text/📸️snapshot/🧵️document-cursor/🦀️.rs"] pub mod cursor;
}
#[test] fn bounded_outer_scan(){for (left,right,root,budget) in [(" ","\n",true,7),("\u{2003}","\u{a0}",true,5),("\u{2003}","",false,4)] {let text=format!("{}{}{}",left.repeat(4096),if root{"<root/>"}else{""},right.repeat(4096));let mut cursor=owner::cursor::XmlDocumentCursor::new(text.clone());assert_eq!(cursor.consumed(),0);assert_eq!(cursor.total(),text.len());for _ in 0..10 {let before=cursor.consumed();assert!(matches!(cursor.advance(budget).unwrap(),owner::cursor::XmlCursorStep::More));assert!(cursor.consumed()-before<=budget+3);}assert_eq!(cursor.take_text(),text);let mut cursor=owner::cursor::XmlDocumentCursor::new(text.clone());loop{if let owner::cursor::XmlCursorStep::Complete(doc)=cursor.advance(budget).unwrap(){assert_eq!(doc.root.is_some(),root);break}}assert_eq!(cursor.consumed(),text.len());}}

#[test] fn bounded_boundary_comments(){for (before,after,valid) in [("<!--", "--><root/>",true),("<root/><!--", "-->",true),("<!--", "<root/>",false)] {let text=format!("{}{}{}",before,"x".repeat(4096),after);let mut cursor=owner::cursor::XmlDocumentCursor::new(text.clone());let mut turns=0;let mut paused=false;let result=loop{turns+=1;let old=cursor.consumed();let result=cursor.advance(7);assert!(cursor.last_work()<=10,"turn {turns} work {} old {old} new {}",cursor.last_work(),cursor.consumed());if cursor.consumed()==old&&turns>10{paused=true;}match result{Ok(owner::cursor::XmlCursorStep::More)=>{},Ok(owner::cursor::XmlCursorStep::Complete(_))=>break Ok(()),Err(e)=>break Err(e)}};assert!(turns>4096/7);if valid{assert!(result.is_ok());assert!(paused);}else{assert_eq!(result.unwrap_err(),"unclosed comment");}}}
