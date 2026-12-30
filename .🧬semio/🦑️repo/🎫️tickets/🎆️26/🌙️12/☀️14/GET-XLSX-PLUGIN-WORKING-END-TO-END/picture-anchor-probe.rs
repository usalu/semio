extern crate self as semio_s_artifact_stdio_contract;
pub fn base64_standard(_: &[u8]) -> String { String::new() }
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_s_artifact_stdio_xml;
extern crate self as semio_s_artifact_stdio_zip;
extern crate self as semio_ui_locale;

#[derive(Clone, Copy, PartialEq)] pub enum Locale { En, De }
pub mod schema { pub mod snapshot {
    #[derive(Clone)] pub struct XmlAttr { pub name: String, pub value: String }
    #[derive(Clone)] pub enum XmlNode { Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> }, Text { text: String }, CData { text: String } }
} }
pub mod opc {
    #[derive(Clone, PartialEq)] pub enum OpcTargetMode { Internal, External }
    #[derive(Clone)] pub struct Relationship { pub id: String, pub rel_type: String, pub target: String, pub target_mode: OpcTargetMode }
    pub struct Media { pub bytes: Vec<u8>, pub content_type: String }
    pub struct Opc { pub sheet_relationships: Vec<Relationship>, pub chart_relationships: Vec<Relationship>, pub media: Media }
    impl Opc { pub fn part(&self, path: &str) -> Option<&Media> { (path != "missing").then_some(&self.media) } pub fn part_bytes(&self, path: &str) -> Option<&[u8]> { (path != "missing").then_some(self.media.bytes.as_slice()) } pub fn relationships_for(&self, owner: &str) -> &[Relationship] { if owner == "sheet" { &self.sheet_relationships } else { &self.chart_relationships } } }
    pub fn resolve_relationship_target(_: &str, target: &str) -> String { target.into() }
}
pub mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema {
    pub mod snapshot {
        use crate::{opc::Opc, schema::snapshot::XmlNode};
        pub struct Document { pub root: Option<XmlNode> }
        pub struct Part { pub document: Document }
        pub struct XlsxSnapshot { pub opc: Opc, pub part: Part, pub drawing: Part, pub xml_parts: Vec<()> }
        impl XlsxSnapshot { pub fn xml_part(&self, path: &str) -> Option<&Part> { Some(if path == "drawing" { &self.drawing } else { &self.part }) } }
    }
    pub mod inferences { pub mod workbook {
        use crate::schema::snapshot::XmlNode;
        pub struct PreparedWorksheet<'a> { pub root: &'a XmlNode }
        impl PreparedWorksheet<'_> { pub fn source(&self) -> (&str, &XmlNode) { ("sheet", self.root) } }
    } }
    pub mod vocabulary {
        use crate::schema::snapshot::XmlNode;
        pub const R_NS:&str="r"; pub const R_NS_STRICT:&str="rs"; pub const XLSX_MAX_COLUMN: u32 = 16383; pub const XLSX_MAX_ROW: u32 = 1048576; pub const SML_NS: &str = "s"; pub const SML_NS_STRICT: &str = "strict-s";
        pub fn namespace_scope(parent: &[(String,String)], _: &XmlNode) -> Vec<(String,String)> { parent.to_vec() }
        pub fn expanded_element_name(name: &str, _: &[(String,String)]) -> Result<(String,String), String> { Ok(("http://schemas.openxmlformats.org/drawingml/2006/chart".into(), name.into())) }
        pub fn element_matches(node: &XmlNode, _: &[(String,String)], _: &[&str], local: &str) -> Result<bool, String> { Ok(matches!(node, XmlNode::Element { name, .. } if name == local)) }
        pub fn attribute_value<'a>(node: &'a XmlNode, _: &[(String,String)], _: &[&str], local: &str) -> Result<Option<&'a str>, String> { Ok(match node { XmlNode::Element { attrs, .. } => attrs.iter().find(|attr| attr.name == local).map(|attr|attr.value.as_str()), _ => None }) }
        pub fn column_letter(index:u32) -> String { ((b'A' + index as u8) as char).to_string() }
    }
} } } } }
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/picture-metadata.rs"] mod picture_metadata;
use schema::snapshot::XmlNode;
use standards::v_ecma_376::subsets::base::schema::{inferences::workbook::PreparedWorksheet,snapshot::{Document,Part,XlsxSnapshot}};
fn node(name:&str,attrs:&[(&str,&str)],children:Vec<XmlNode>)->XmlNode { XmlNode::Element {name:name.into(),attrs:attrs.iter().map(|(k,v)|schema::snapshot::XmlAttr{name:k.to_string(),value:v.to_string()}).collect(),children} }
fn find_mut<'a>(node:&'a mut XmlNode,wanted:&str)->Option<&'a mut XmlNode>{
 if matches!(&*node,XmlNode::Element{name,..} if name==wanted){return Some(node)}
 if let XmlNode::Element{children,..}=node{for child in children{if let Some(found)=find_mut(child,wanted){return Some(found)}}}None
}
fn read_chart_node(data: &[u8], at: &mut usize) -> XmlNode {
 fn word(data:&[u8], at:&mut usize)->u32 { let n=u32::from_le_bytes(data[*at..*at+4].try_into().unwrap());*at+=4;n }
 fn text(data:&[u8], at:&mut usize)->String { let n=word(data,at) as usize; let value=std::str::from_utf8(&data[*at..*at+n]).unwrap().to_owned(); *at+=n;value }
 let tag=data[*at];*at+=1;if tag==1 {return XmlNode::Text{text:text(data,at)}}
 let name=text(data,at);let count=word(data,at);let mut attrs=Vec::new();for _ in 0..count{attrs.push(schema::snapshot::XmlAttr{name:text(data,at),value:text(data,at)});}
 let count=word(data,at);let mut children=Vec::new();for _ in 0..count{children.push(read_chart_node(data,at));}XmlNode::Element{name,attrs,children}
}
fn main(){
 let bytes=std::fs::read(std::env::args().nth(1).unwrap()).unwrap();let mut at=0;let drawing=read_chart_node(&bytes,&mut at);assert_eq!(at,bytes.len());
 let worksheet=node("worksheet",&[],vec![node("drawing",&[("id","d")],vec![])]);
 let rel=|id:&str,typ:&str,target:&str|opc::Relationship{id:id.into(),rel_type:typ.into(),target:target.into(),target_mode:opc::OpcTargetMode::Internal};
 let mut doc=XlsxSnapshot{opc:opc::Opc{sheet_relationships:vec![rel("d","http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing","drawing")],chart_relationships:vec![rel("rId1","http://schemas.openxmlformats.org/officeDocument/2006/relationships/image","media")],media:opc::Media{bytes:vec![1],content_type:"image/jpeg".into()}},drawing:Part{document:Document{root:Some(drawing)}},part:Part{document:Document{root:None}},xml_parts:vec![]};
 if std::env::var_os("PICTURE_TRANSFORM").is_some(){
 let pictures=picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet});assert_eq!(pictures.len(),1);assert!(pictures[0].transform_not_shown);println!("{}",picture_metadata::caption(&pictures[0],Locale::En,true));println!("{}",picture_metadata::caption(&pictures[0],Locale::De,true));
 let original=doc.drawing.document.root.clone().unwrap();
 for (attrs,expected) in [(vec![("rot","0"),("flipH","false"),("flipV","0")],false),(vec![("rot","21600000")],false),(vec![("flipH","1")],true),(vec![("flipV","true")],true),(vec![("rot","bogus")],true)] {
 let mut change=original.clone();if let XmlNode::Element{attrs:target,..}=find_mut(&mut change,"xfrm").unwrap(){*target=attrs.iter().map(|(name,value)|schema::snapshot::XmlAttr{name:(*name).into(),value:(*value).into()}).collect();}doc.drawing.document.root=Some(change);assert_eq!(picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet})[0].transform_not_shown,expected); }
 let mut dup=original.clone();if let XmlNode::Element{children,..}=find_mut(&mut dup,"spPr").unwrap(){let x=children.iter().find(|node|matches!(node,XmlNode::Element{name,..} if name=="xfrm")).unwrap().clone();children.push(x);}doc.drawing.document.root=Some(dup);assert!(picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet})[0].transform_not_shown);
 let mut both=original.clone();if let XmlNode::Element{children,..}=find_mut(&mut both,"blipFill").unwrap(){children.push(node("srcRect",&[("l","25000")],vec![]));}doc.drawing.document.root=Some(both);let both=picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet});assert!(picture_metadata::caption(&both[0],Locale::En,true).contains("crop and rotation or flip not shown"));
 doc.drawing.document.root=Some(original);doc.opc.chart_relationships.clear();let missing=picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet});assert!(picture_metadata::caption(&missing[0],Locale::En,false).contains("not displayed"));return;
 }
 if std::env::var_os("PICTURE_CROP").is_some(){
 let pictures=picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet});assert_eq!(pictures.len(),1);assert!(pictures[0].crop_not_shown);println!("{}",picture_metadata::caption(&pictures[0],Locale::En,true));println!("{}",picture_metadata::caption(&pictures[0],Locale::De,true));
 let original=doc.drawing.document.root.clone().unwrap();
 let mut zero=original.clone();if let XmlNode::Element{attrs,..}=find_mut(&mut zero,"srcRect").unwrap(){for attr in attrs {attr.value="0".into();}}doc.drawing.document.root=Some(zero);assert!(!picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet})[0].crop_not_shown);
 let mut malformed=original.clone();if let XmlNode::Element{attrs,..}=find_mut(&mut malformed,"srcRect").unwrap(){attrs[0].value="bogus".into();}doc.drawing.document.root=Some(malformed);assert!(picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet})[0].crop_not_shown);
 let mut duplicate=original.clone();if let XmlNode::Element{children,..}=find_mut(&mut duplicate,"blipFill").unwrap(){let crop=children.iter().find(|node|matches!(node,XmlNode::Element{name,..} if name=="srcRect")).unwrap().clone();children.push(crop);}doc.drawing.document.root=Some(duplicate);assert!(picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet})[0].crop_not_shown);
 doc.drawing.document.root=Some(original);doc.opc.chart_relationships.clear();let missing=picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet});assert!(picture_metadata::raster_source(&doc,&missing[0]).is_none());assert!(picture_metadata::caption(&missing[0],Locale::En,false).contains("not displayed"));return;
 }
 if std::env::var_os("PICTURE_ABSOLUTE").is_some(){
 let pictures=picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet});assert_eq!(pictures.len(),1);assert_eq!((pictures[0].row,pictures[0].column,pictures[0].absolute),(None,None,Some((95250,-47625))));println!("{}",picture_metadata::caption(&pictures[0],Locale::En,true));println!("{}",picture_metadata::caption(&pictures[0],Locale::De,true));
 let original=doc.drawing.document.root.clone().unwrap();
 let saved=doc.opc.chart_relationships.clone();doc.opc.chart_relationships.clear();let missing=picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet});assert_eq!(missing.len(),1);assert!(picture_metadata::raster_source(&doc,&missing[0]).is_none());assert!(picture_metadata::caption(&missing[0],Locale::En,false).contains("not displayed"));doc.opc.chart_relationships=saved;
 for (element,attribute,value) in [("pos","x","27273042316901"),("pos","x","garbage"),("ext","cx","0"),("ext","cy","27273042316901")] { let mut invalid=original.clone();if let XmlNode::Element{attrs,..}=find_mut(&mut invalid,element).unwrap(){attrs.iter_mut().find(|attr|attr.name==attribute).unwrap().value=value.into();}doc.drawing.document.root=Some(invalid);assert!(picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet}).is_empty()); }
 for element in ["pos","ext"] { let mut invalid=original.clone();if let XmlNode::Element{children,..}=find_mut(&mut invalid,"absoluteAnchor").unwrap(){let item=children.iter().find(|node|matches!(node,XmlNode::Element{name,..} if name==element)).unwrap().clone();children.push(item);}doc.drawing.document.root=Some(invalid);assert!(picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet}).is_empty()); }
 return; }
 if let Ok(mode)=std::env::var("PICTURE_UNAVAILABLE") { match mode.as_str() { "missing" => doc.opc.chart_relationships.clear(), "external" => doc.opc.chart_relationships[0].target_mode=opc::OpcTargetMode::External, "target" => doc.opc.chart_relationships[0].target="missing".into(), "duplicate" => doc.opc.chart_relationships.push(doc.opc.chart_relationships[0].clone()), _ => panic!("unknown case") }; let pictures=picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet});assert_eq!(pictures.len(),1);assert!(picture_metadata::raster_source(&doc,&pictures[0]).is_none());println!("{}",picture_metadata::caption(&pictures[0],Locale::En,false));println!("{}",picture_metadata::caption(&pictures[0],Locale::De,false));return; }
 if std::env::var_os("PICTURE_EXPECT_MULTIPLE").is_some(){for index in 2..=5{doc.opc.chart_relationships.push(rel(&format!("rId{index}"),"http://schemas.openxmlformats.org/officeDocument/2006/relationships/image","media"));}let page=picture_metadata::previews(&doc,&PreparedWorksheet{root:&worksheet});assert!(page.more&&!page.scan_truncated);for item in page.items{println!("{}|{}",item.row.unwrap(),item.column.unwrap());}return;}
 let pictures=picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet});assert_eq!(pictures.len(),1);let p=&pictures[0];
 if std::env::var_os("PICTURE_NAME").is_some(){println!("{}",p.name);println!("{}",picture_metadata::caption(p,Locale::En,true));println!("{}",picture_metadata::caption(p,Locale::De,true));return;}
 let start=p.start.as_ref().unwrap();let end=p.end.as_ref().unwrap();assert_eq!((start.row,start.column,start.column_offset_emu,start.row_offset_emu),(3,4,9525,4762));assert_eq!((end.row,end.column,end.column_offset_emu,end.row_offset_emu),(7,6,19050,0));
 println!("{}",picture_metadata::caption(p,Locale::En,true));println!("{}",picture_metadata::caption(p,Locale::De,true));
 let saved_drawing=doc.drawing.document.root.clone().unwrap();if let Some(XmlNode::Element{children,..})=doc.drawing.document.root.as_mut(){let anchor=children[0].clone();for _ in 0..4{children.push(anchor.clone());}}let page=picture_metadata::previews(&doc,&PreparedWorksheet{root:&worksheet});assert_eq!(page.items.len(),4);assert!(page.more);assert!(!page.scan_truncated);if let Some(XmlNode::Element{children,..})=doc.drawing.document.root.as_mut(){children.pop();}let exact=picture_metadata::previews(&doc,&PreparedWorksheet{root:&worksheet});assert_eq!(exact.items.len(),4);assert!(!exact.more);if let Some(XmlNode::Element{children,..})=doc.drawing.document.root.as_mut(){while children.len()<129{children.push(node("spacer",&[],vec![]));}}let clipped=picture_metadata::previews(&doc,&PreparedWorksheet{root:&worksheet});assert!(clipped.scan_truncated);assert!(!clipped.more);doc.drawing.document.root=Some(saved_drawing);
 let saved_relations=doc.opc.chart_relationships.clone();
 doc.opc.chart_relationships.clear();let pictures=picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet});assert_eq!(pictures.len(),1);assert!(picture_metadata::raster_source(&doc,&pictures[0]).is_none());assert!(picture_metadata::caption(&pictures[0],Locale::En,false).contains("not displayed"));
 doc.opc.chart_relationships=saved_relations.clone();doc.opc.chart_relationships[0].target_mode=opc::OpcTargetMode::External;let pictures=picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet});assert_eq!(pictures.len(),1);assert!(picture_metadata::raster_source(&doc,&pictures[0]).is_none());
 doc.opc.chart_relationships=saved_relations.clone();doc.opc.chart_relationships[0].target="missing".into();let pictures=picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet});assert_eq!(pictures.len(),1);assert!(picture_metadata::raster_source(&doc,&pictures[0]).is_none());
 doc.opc.chart_relationships=saved_relations.clone();doc.opc.chart_relationships.push(saved_relations[0].clone());let pictures=picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet});assert_eq!(pictures.len(),1);assert!(picture_metadata::raster_source(&doc,&pictures[0]).is_none());doc.opc.chart_relationships=saved_relations;
 let original=doc.drawing.document.root.clone().unwrap();
 let mut one=original.clone();if let XmlNode::Element{name,children,..}=find_mut(&mut one,"twoCellAnchor").unwrap(){*name="oneCellAnchor".into();children.retain(|node|!matches!(node,XmlNode::Element{name,..} if name=="to"));}doc.drawing.document.root=Some(one);let pictures=picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet});assert!(pictures[0].end.is_none());assert_eq!(picture_metadata::caption(&pictures[0],Locale::En,true),"Picture at E3 (offset x +1 px, y ≈+0.50 px): Picture (preview below)");
 let mut negative=original.clone();if let XmlNode::Element{children,..}=find_mut(find_mut(&mut negative,"from").unwrap(),"colOff").unwrap(){*children=vec![XmlNode::Text{text:"-9525".into()}];}doc.drawing.document.root=Some(negative);let pictures=picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet});assert!(picture_metadata::caption(&pictures[0],Locale::En,true).contains("offset x -1 px"));
 let mut missing=original.clone();if let XmlNode::Element{children,..}=find_mut(&mut missing,"to").unwrap(){children.retain(|node|!matches!(node,XmlNode::Element{name,..} if name=="rowOff"));}doc.drawing.document.root=Some(missing);let pictures=picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet});assert!(pictures[0].end.is_none());assert!(!picture_metadata::caption(&pictures[0],Locale::En,true).contains(" to G7"));
 let mut invalid=original.clone();if let XmlNode::Element{children,..}=find_mut(find_mut(&mut invalid,"to").unwrap(),"row").unwrap(){*children=vec![XmlNode::Text{text:"1048576".into()}];}doc.drawing.document.root=Some(invalid);let pictures=picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet});assert!(pictures[0].end.is_none());
 let mut duplicate=original.clone();if let XmlNode::Element{children,..}=find_mut(&mut duplicate,"twoCellAnchor").unwrap(){let endpoint=children.iter().find(|node|matches!(node,XmlNode::Element{name,..} if name=="to")).unwrap().clone();children.push(endpoint);}doc.drawing.document.root=Some(duplicate);let pictures=picture_metadata::pictures(&doc,&PreparedWorksheet{root:&worksheet});assert!(pictures[0].end.is_none());

}
