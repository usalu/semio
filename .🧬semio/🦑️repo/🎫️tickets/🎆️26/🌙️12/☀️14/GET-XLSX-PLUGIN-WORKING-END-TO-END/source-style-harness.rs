extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_s_artifact_stdio_xml;
pub mod schema { pub mod snapshot {
    #[derive(Clone)] pub struct XmlAttr { pub name: String, pub value: String }
    #[derive(Clone)] pub enum XmlNode { Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> }, Text }
}}
pub mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema { pub mod vocabulary {
    use crate::schema::snapshot::XmlNode;
    pub const SML_NS: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
    pub const SML_NS_STRICT: &str = "http://purl.oclc.org/ooxml/spreadsheetml/main";
    pub const XLSX_MAX_COLUMN: u32 = 16383; pub const XLSX_MAX_ROW: u32 = 1048576;
    pub fn namespace_scope_for(parent: &[(String,String)], node: &XmlNode) -> Vec<(String,String)> { let mut out=parent.to_vec(); if let XmlNode::Element { attrs, .. }=node { for a in attrs { if a.name=="xmlns" { out.push((String::new(),a.value.clone())); } } } out }
    pub fn expanded_element_name(name:&str, scope:&[(String,String)]) -> Result<(String,String),String> { Ok((scope.last().map(|x|x.1.clone()).unwrap_or_default(),name.to_string())) }
    pub fn element_matches(node:&XmlNode, scope:&[(String,String)], namespaces:&[&str], local:&str)->Result<bool,String> { if let XmlNode::Element {name,..}=node {let (ns,n)=expanded_element_name(name,scope)?; Ok(n==local && namespaces.contains(&ns.as_str()))} else { Ok(false) } }
    pub fn attribute_value<'a>(node:&'a XmlNode, _scope:&[(String,String)], _ns:&[&str], name:&str)->Result<Option<&'a str>,String> { if let XmlNode::Element{attrs,..}=node {Ok(attrs.iter().find(|x|x.name==name).map(|x|x.value.as_str()))} else {Ok(None)} }
    pub enum WorksheetAxis { Rows, Columns(u32) }
    pub struct Entry<'a> { pub position:u32, pub node:&'a XmlNode, pub scope:Vec<(String,String)> }
    pub fn positioned_worksheet_children<'a>(children:&'a [XmlNode], parent:&[(String,String)], ns:&str, axis:WorksheetAxis)->std::vec::IntoIter<Result<Entry<'a>,String>> {
        let mut previous=None; let mut out=Vec::new();
        for child in children { let scope=namespace_scope_for(parent,child); let local=match axis {WorksheetAxis::Rows=>"row",WorksheetAxis::Columns(_)=>"c"}; if !element_matches(child,&scope,&[ns],local).unwrap(){continue} let r=attribute_value(child,&scope,&[""],"r").unwrap(); let position=match axis {WorksheetAxis::Rows=>r.map(|v|v.parse().unwrap()).unwrap_or(previous.unwrap_or(0)+1), WorksheetAxis::Columns(row)=>r.map(|v| {let letters=v.trim_end_matches(|c:char|c.is_ascii_digit()); let number:u32=v[letters.len()..].parse().unwrap(); assert_eq!(number,row); letters.bytes().fold(0,|n,c|n*26+(c-b'A'+1) as u32)-1}).unwrap_or(previous.map_or(0,|v|v+1))}; previous=Some(position); out.push(Ok(Entry{position,node:child,scope})); } out.into_iter()
    }
}}}}}}
#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🔢️number-format/🎨️inherited-style/source-style.rs"] mod source_style;
