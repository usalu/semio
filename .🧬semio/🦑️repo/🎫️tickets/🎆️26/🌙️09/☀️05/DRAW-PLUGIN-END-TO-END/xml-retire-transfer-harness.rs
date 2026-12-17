#![allow(dead_code,private_interfaces)]
mod schema { pub mod snapshot {
    #[derive(Default)] pub struct XmlDocument { pub root:Option<XmlNode>,pub doctype:Option<XmlDoctype>,pub declaration:Option<XmlDeclaration>,pub prolog:Vec<XmlNode>,pub epilog:Vec<XmlNode> }
    pub struct XmlDeclaration;
    pub struct XmlDoctype { pub prolog_position:u64 }
    pub struct XmlAttr { pub name:String, pub value:String }
    pub enum XmlNode { Element { name:String,attrs:Vec<XmlAttr>,children:Vec<XmlNode> },Text { text:String },Comment { text:String },CData { text:String },ProcessingInstruction { target:String,data:String } }
    pub fn validate_xml_document_boundaries(doc:&XmlDocument)->Result<(),String>{validate_xml_boundary_parts(doc.declaration.as_ref(),&doc.prolog,doc.doctype.as_ref(),&doc.epilog)}
    pub fn validate_xml_boundary_parts(_:Option<&XmlDeclaration>,prolog:&[XmlNode],doctype:Option<&XmlDoctype>,epilog:&[XmlNode])->Result<(),String>{
        for (boundary,nodes) in [("prolog",prolog),("epilog",epilog)] {if nodes.iter().any(|node|!matches!(node,XmlNode::Comment{..}|XmlNode::ProcessingInstruction{..})){return Err(format!("XML {boundary} may contain only comments and processing instructions"));}}
        if doctype.is_some_and(|d|d.prolog_position>prolog.len() as u64){return Err("DOCTYPE position".into())}Ok(())
    }
}}
mod standards { pub mod v1_0 { pub mod subsets { pub mod base { pub mod schema { pub mod snapshot { pub mod lexemes {
    pub fn xml_decode_entity(s:&str)->Result<char,String>{if s=="amp"{Ok('&')}else{Err("entity".into())}}
}}}}}}}
mod codec {
    use crate::schema::snapshot::*;
    pub fn skip_ws(s:&str,p:&mut usize){while s.as_bytes().get(*p).is_some_and(|c|c.is_ascii_whitespace()){*p+=1}}
    pub fn parse_name(s:&str,p:&mut usize)->Result<String,String>{let n=s[*p..].bytes().take_while(|c|c.is_ascii_alphabetic()).count();if n==0{return Err("name".into())}let a=*p;*p+=n;Ok(s[a..*p].into())}
    pub fn parse_attrs(_: &str,_:&mut usize)->Result<Vec<XmlAttr>,String>{Ok(Vec::new())}
    pub fn parse_misc(s:&str,p:&mut usize,_:bool)->Result<(Option<XmlDoctype>,Vec<XmlNode>),String>{skip_ws(s,p);Ok((None,Vec::new()))}
    pub fn parse_xml_declaration_prolog(_: &str,_:&mut usize)->Result<Option<XmlDeclaration>,String>{Ok(None)}
    #[path = "__OVERLAY_PATH__"] pub mod cursor;
}
use codec::cursor::{CursorRetireRecord as Record,CursorRetireStep as Step,XmlCursorStep,XmlDocumentCursor};
#[test] fn partial_open_and_text_are_transferred_one_at_a_time(){
    let mut c=XmlDocumentCursor::new("<svg><g>αβγ".into());
    loop {if c.advance(1).is_err(){break}}
    let before=c.consumed();assert!(matches!(c.retire_one(0),Step::Pending));assert_eq!(before,c.consumed());
    let mut names=Vec::new();let mut text=String::new();let mut source=String::new();let mut count=0;
    loop {match c.retire_one(1){Step::Record(record)=>{count+=1;match record{Record::ElementName(n)=>names.push(n),Record::PendingText(t)=>text=t,Record::Node(crate::schema::snapshot::XmlNode::Text{text:t})=>text=t,Record::Source(s)=>source=s,_=>{}}},Step::Complete=>break,Step::Pending=>panic!("positive grant stalled")}}
    assert_eq!(names,["g","svg"]);assert_eq!(text,"αβγ");assert_eq!(source,"<svg><g>αβγ");assert!(count>=4);assert!(matches!(c.retire_one(1),Step::Complete));
}
#[test] fn completed_document_and_cursor_have_separate_owners(){
    let mut c=XmlDocumentCursor::new("<svg/>".into());
    let doc=loop{if let XmlCursorStep::Complete(doc)=c.advance(1).unwrap(){break doc}};
    assert!(matches!(doc.root,Some(crate::schema::snapshot::XmlNode::Element{..})));
    assert!(matches!(c.retire_one(1),Step::Record(Record::Source(s)) if s=="<svg/>"));
    assert!(matches!(c.retire_one(1),Step::Complete));
}
#[test] fn zero_grant_preserves_source_and_early_cancel(){
    let mut c=XmlDocumentCursor::new("<svg/>".into());
    assert!(matches!(c.retire_one(0),Step::Pending));assert_eq!(c.total(),6);
    assert!(matches!(c.retire_one(1),Step::Record(Record::Source(s)) if s=="<svg/>"));
    assert!(matches!(c.retire_one(1),Step::Complete));
}
