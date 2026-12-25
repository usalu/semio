//! 📦️ IDML package semantics over stdio ZIP/XML; no parallel container or markup parser.
use super::*;
#[path = "🔤️wrap.rs"]
mod text_wrap;
pub(super) mod text_styles {
//! 🔤️ IDML paragraph/character styles and UTF8-native story ranges.
use super::*;
use semio_s_artifact_layout_layout_model::{ParagraphStyle,CharacterStyle,TextStyleRun,PAGE_COUNT,PAGE_NUMBER};
fn property(node:&XmlNode,key:&str)->Option<String>{let props=children(node).iter().find(|node|local(node)=="Properties")?;let value=children(props).iter().find(|node|local(node)==key)?;let mut out=String::new();text(value,&mut out);Some(out)}
fn property_node(key:&str,value:String,kind:&str)->XmlNode{element(key,vec![("type",kind.into())],vec![XmlNode::Text{text:value}])}
fn number(node:&XmlNode,key:&str)->Result<Option<f64>,String>{let Some(value)=attr(node,key).map(str::to_string).or_else(||property(node,key))else{return Ok(None)};if value=="Auto"{return Ok(None)}let number=value.parse::<f64>().map_err(|_|"layout.idml.style-number")?;if !number.is_finite(){return Err("layout.idml.style-number".into());}Ok(Some(number))}
fn font_style(weight:u32,italic:bool)->String{let face=match weight{0..=150=>"Thin",151..=250=>"ExtraLight",251..=350=>"Light",351..=450=>"Regular",451..=550=>"Medium",551..=650=>"SemiBold",651..=750=>"Bold",751..=850=>"ExtraBold",_=>"Black"};if italic{format!("{face} Italic")}else{face.into()}}
fn weight(face:&str)->u32{if face.contains("ExtraBold"){800}else if face.contains("SemiBold"){600}else if face.contains("Bold"){700}else if face.contains("Black"){900}else if face.contains("ExtraLight"){200}else if face.contains("Light"){300}else if face.contains("Thin"){100}else if face.contains("Medium"){500}else{400}}
fn alignment(value:&str)->Result<&'static str,String>{match value{"left"|"LeftAlign"=>Ok("LeftAlign"),"center"|"CenterAlign"=>Ok("CenterAlign"),"right"|"RightAlign"=>Ok("RightAlign"),"justify"|"LeftJustified"|"FullyJustified"=>Ok("LeftJustified"),_=>Err("layout.idml.justification".into())}}
pub(crate) fn paragraph_node(style:&ParagraphStyle)->Result<XmlNode,String>{let mut attrs=vec![("Self",style.id.clone()),("Name",style.name.clone()),("PointSize",style.font_size.to_string()),("FontStyle",font_style(style.font_weight,false)),("Tracking",style.tracking.to_string()),("Justification",alignment(&style.alignment)?.into())];for(key,value)in[("SpaceBefore",style.space_before),("SpaceAfter",style.space_after),("FirstLineIndent",style.first_line_indent),("LeftIndent",style.left_indent),("RightIndent",style.right_indent)]{if let Some(value)=value{attrs.push((key,value.to_string()));}}let mut properties=vec![property_node("AppliedFont",style.font_family.clone(),"string"),property_node("Leading",style.leading.to_string(),"unit")];match style.list_kind.as_deref(){Some("bullet")=>{attrs.push(("BulletsAndNumberingListType","BulletList".into()));if let Some(marker)=style.list_marker.as_deref(){let mut rest=marker.chars();if let Some(first)=rest.next(){attrs.push(("BulletsTextAfter",format!("{}^t",rest.as_str())));properties.push(element("BulletChar",vec![("BulletCharacterType","UnicodeOnly".into()),("BulletCharacterValue",u32::from(first).to_string())],Vec::new()));}}},Some("number")=>{attrs.push(("BulletsAndNumberingListType","NumberedList".into()));if let Some(marker)=style.list_marker.as_deref(){attrs.push(("NumberingExpression",format!("^#{marker}^t")));}},_=>{}}Ok(element("ParagraphStyle",attrs,vec![element("Properties",Vec::new(),properties)]))}
fn length(source:&XmlNode,key:&str,base:Option<f64>)->Result<Option<f64>,String>{Ok(match number(source,key)?{Some(value)=>(value!=0.0).then_some(value),None=>base})}
fn list(source:&XmlNode,base:Option<&ParagraphStyle>)->(Option<String>,Option<String>){let kind=match attr(source,"BulletsAndNumberingListType"){Some("BulletList")=>Some("bullet".to_string()),Some("NumberedList")=>Some("number".to_string()),Some(_)=>None,None=>base.and_then(|base|base.list_kind.clone())};let inherited=||base.and_then(|base|base.list_marker.clone());let marker=match kind.as_deref(){Some("bullet")=>children(source).iter().find(|node|local(node)=="Properties").and_then(|properties|children(properties).iter().find(|node|local(node)=="BulletChar")).and_then(|node|attr(node,"BulletCharacterValue")).and_then(|value|value.parse::<u32>().ok()).and_then(char::from_u32).map(|first|{let after=attr(source,"BulletsTextAfter").unwrap_or("");format!("{first}{}",after.strip_suffix("^t").unwrap_or(after))}).or_else(inherited),Some("number")=>attr(source,"NumberingExpression").and_then(|value|value.strip_prefix("^#")).map(|value|value.strip_suffix("^t").unwrap_or(value)).filter(|value|*value!=".").map(str::to_string).or_else(inherited),_=>None};(kind,marker)}
pub(crate) fn character_node(style:&CharacterStyle)->Result<XmlNode,String>{let mut attrs=vec![("Self",style.id.clone())];if let Some(name)=&style.name{attrs.push(("Name",name.clone()));}if let Some(size)=style.font_size{attrs.push(("PointSize",size.to_string()));}if let Some(tracking)=style.tracking{attrs.push(("Tracking",tracking.to_string()));}if style.font_weight.is_some()||style.italic.is_some(){attrs.push(("FontStyle",font_style(style.font_weight.unwrap_or(400),style.italic.unwrap_or(false))));}if style.color.is_some(){attrs.push(("FillColor",format!("Color/style-{}",style.id)));}let mut properties=Vec::new();if let Some(font)=&style.font_family{properties.push(property_node("AppliedFont",font.clone(),"string"));}Ok(element("CharacterStyle",attrs,if properties.is_empty(){Vec::new()}else{vec![element("Properties",Vec::new(),properties)]}))}
pub(crate) fn character_color(style:&CharacterStyle)->Result<Option<XmlNode>,String>{let Some(color)=style.color else{return Ok(None)};if color.iter().any(|channel|!channel.is_finite()||*channel<0.0||*channel>1.0)||color[3]!=1.0{return Err("layout.idml.text-color-alpha".into());}Ok(Some(element("Color",vec![("Self",format!("Color/style-{}",style.id)),("Name",format!("style-{}",style.id)),("Model","Process".into()),("Space","RGB".into()),("ColorValue",format!("{} {} {}",color[0]*255.0,color[1]*255.0,color[2]*255.0))],Vec::new())))}
fn paragraph_style(source:&XmlNode,base:Option<&ParagraphStyle>,id:String)->Result<ParagraphStyle,String>{let size=number(source,"PointSize")?.or(base.map(|base|base.font_size)).unwrap_or(12.0);let justify=alignment(attr(source,"Justification").unwrap_or_else(||base.map_or("left",|base|base.alignment.as_str())))?;Ok(ParagraphStyle{id,name:attr(source,"Name").unwrap_or("Paragraph").into(),font_family:property(source,"AppliedFont").or_else(||attr(source,"AppliedFont").map(str::to_string)).or_else(||base.map(|base|base.font_family.clone())).unwrap_or_else(||"sans-serif".into()),font_size:size,font_weight:attr(source,"FontStyle").map(weight).or(base.map(|base|base.font_weight)).unwrap_or(400),leading:number(source,"Leading")?.or(base.map(|base|base.leading)).unwrap_or(size*1.2),tracking:number(source,"Tracking")?.or(base.map(|base|base.tracking)).unwrap_or(0.0),alignment:match justify{"CenterAlign"=>"center","RightAlign"=>"right","LeftJustified"=>"justify",_=>"left"}.into(),space_before:length(source,"SpaceBefore",base.and_then(|base|base.space_before))?,space_after:length(source,"SpaceAfter",base.and_then(|base|base.space_after))?,first_line_indent:length(source,"FirstLineIndent",base.and_then(|base|base.first_line_indent))?,left_indent:length(source,"LeftIndent",base.and_then(|base|base.left_indent))?,right_indent:length(source,"RightIndent",base.and_then(|base|base.right_indent))?,list_kind:list(source,base).0,list_marker:list(source,base).1})}
fn character_style(source:&XmlNode,base:Option<&CharacterStyle>,colors:&BTreeMap<String,[f32;4]>,id:String)->Result<CharacterStyle,String>{let face=attr(source,"FontStyle");Ok(CharacterStyle{id,name:attr(source,"Name").map(str::to_string),font_family:property(source,"AppliedFont").or_else(||attr(source,"AppliedFont").map(str::to_string)).or_else(||base.and_then(|base|base.font_family.clone())),font_size:number(source,"PointSize")?.or(base.and_then(|base|base.font_size)),font_weight:face.map(weight).or(base.and_then(|base|base.font_weight)),italic:face.map(|face|face.contains("Italic")||face.contains("Oblique")).or(base.and_then(|base|base.italic)),color:if attr(source,"FillColor").is_some(){paint(source,"FillColor",colors)?}else{base.and_then(|base|base.color)},tracking:number(source,"Tracking")?.or(base.and_then(|base|base.tracking))})}
fn based_on(node:&XmlNode)->Option<String>{property(node,"BasedOn").or_else(||attr(node,"BasedOn").map(str::to_string)).filter(|id|id!="n"&&id!="[No paragraph style]"&&id!="[No character style]")}
fn resolve_paragraph(id:&str,sources:&BTreeMap<String,&XmlNode>,resolved:&mut BTreeMap<String,ParagraphStyle>,visiting:&mut HashSet<String>)->Result<ParagraphStyle,String>{if let Some(style)=resolved.get(id){return Ok(style.clone());}if !visiting.insert(id.into()){return Err("layout.idml.style-cycle".into());}let node=sources.get(id).ok_or("layout.idml.missing-base-style")?;let base=if let Some(base)=based_on(node){Some(resolve_paragraph(&base,sources,resolved,visiting)?)}else{None};let style=paragraph_style(node,base.as_ref(),id.into())?;visiting.remove(id);resolved.insert(id.into(),style.clone());Ok(style)}
fn resolve_character(id:&str,sources:&BTreeMap<String,&XmlNode>,resolved:&mut BTreeMap<String,CharacterStyle>,visiting:&mut HashSet<String>,colors:&BTreeMap<String,[f32;4]>)->Result<CharacterStyle,String>{if let Some(style)=resolved.get(id){return Ok(style.clone());}if !visiting.insert(id.into()){return Err("layout.idml.style-cycle".into());}let node=sources.get(id).ok_or("layout.idml.missing-base-style")?;let base=if let Some(base)=based_on(node){Some(resolve_character(&base,sources,resolved,visiting,colors)?)}else{None};let style=character_style(node,base.as_ref(),colors,id.into())?;visiting.remove(id);resolved.insert(id.into(),style.clone());Ok(style)}
pub(crate) fn import_styles(doc:&mut LayoutSnapshot,entries:&BTreeMap<String,Vec<u8>>,root:&XmlNode,colors:&BTreeMap<String,[f32;4]>)->Result<(),String>{
    for reference in nodes(root,"Styles")?{let Some(src)=attr(reference,"src")else{continue};let part=read_xml(entries,src)?;let paragraphs=nodes(&part,"ParagraphStyle")?;let characters=nodes(&part,"CharacterStyle")?;let p_sources=paragraphs.iter().map(|node|Ok((identity(node)?,*node))).collect::<Result<BTreeMap<_,_>,String>>()?;let c_sources=characters.iter().map(|node|Ok((identity(node)?,*node))).collect::<Result<BTreeMap<_,_>,String>>()?;let mut p_resolved=BTreeMap::new();let mut c_resolved=BTreeMap::new();let mut visiting=HashSet::new();
        for source in paragraphs{let id=identity(source)?;if id=="ParagraphStyle/$ID/NormalParagraphStyle"&&attr(source,"PointSize").is_none()&&property(source,"AppliedFont").is_none(){continue;}doc.paragraph_styles.push(resolve_paragraph(&id,&p_sources,&mut p_resolved,&mut visiting)?);}
        for source in characters{let id=identity(source)?;if id=="CharacterStyle/$ID/[No character style]"{continue;}doc.character_styles.push(resolve_character(&id,&c_sources,&mut c_resolved,&mut visiting,colors)?);}
    }Ok(())
}
fn append(story:&mut TextStory,value:&str,paragraph:Option<&str>,character:Option<&str>){let start=story.content.len()as u64;story.content.push_str(value);let end=story.content.len()as u64;if start==end||paragraph.is_none()&&character.is_none(){return;}if let Some(previous)=story.style_runs.last_mut(){if previous.end==start&&previous.paragraph_style_id.as_deref()==paragraph&&previous.character_style_id.as_deref()==character{previous.end=end;return;}}story.style_runs.push(TextStyleRun{start,end,paragraph_style_id:paragraph.map(str::to_string),character_style_id:character.map(str::to_string)});}
fn inline_paragraph(node:&XmlNode,doc:&mut LayoutSnapshot,current:Option<String>)->Result<Option<String>,String>{let direct=attr(node,"AppliedParagraphStyle").map(str::to_string).or(current);let reference=direct.filter(|id|doc.paragraph_styles.iter().any(|style|&style.id==id));if !["PointSize","FontStyle","Tracking","Justification","AppliedFont","Leading"].iter().any(|key|attr(node,key).is_some())&&property(node,"AppliedFont").is_none()&&property(node,"Leading").is_none(){return Ok(reference);}let base=reference.as_ref().and_then(|id|doc.paragraph_styles.iter().find(|style|&style.id==id));let mut sequence=doc.paragraph_styles.len()+1;while doc.paragraph_styles.iter().any(|style|style.id==format!("inline-paragraph-{sequence}")){sequence+=1;}let id=format!("inline-paragraph-{sequence}");let style=paragraph_style(node,base,id.clone())?;doc.paragraph_styles.push(style);Ok(Some(id))}
fn inline_character(node:&XmlNode,doc:&mut LayoutSnapshot,current:Option<String>,colors:&BTreeMap<String,[f32;4]>)->Result<Option<String>,String>{let direct=attr(node,"AppliedCharacterStyle").map(str::to_string).or(current);let reference=direct.filter(|id|doc.character_styles.iter().any(|style|&style.id==id));if !["PointSize","FontStyle","Tracking","FillColor","AppliedFont"].iter().any(|key|attr(node,key).is_some())&&property(node,"AppliedFont").is_none(){return Ok(reference);}let base=reference.as_ref().and_then(|id|doc.character_styles.iter().find(|style|&style.id==id));let mut sequence=doc.character_styles.len()+1;while doc.character_styles.iter().any(|style|style.id==format!("inline-character-{sequence}")){sequence+=1;}let id=format!("inline-character-{sequence}");let style=character_style(node,base,colors,id.clone())?;doc.character_styles.push(style);Ok(Some(id))}
fn walk_story(node:&XmlNode,story:&mut TextStory,paragraph:Option<String>,character:Option<String>,doc:&mut LayoutSnapshot,colors:&BTreeMap<String,[f32;4]>)->Result<(),String>{let paragraph=if local(node)=="ParagraphStyleRange"{inline_paragraph(node,doc,paragraph)?}else{paragraph};let character=if local(node)=="CharacterStyleRange"{inline_character(node,doc,character,colors)?}else{character};match local(node){"Content"=>{let mut value=String::new();for child in children(node){match child{XmlNode::ProcessingInstruction{target,data}if target=="ACE"&&data.trim()=="18"=>value.push(PAGE_NUMBER),XmlNode::ProcessingInstruction{..}=>{},_=>text(child,&mut value)}}append(story,&value,paragraph.as_deref(),character.as_deref());},"TextVariableInstance"=>{let count=attr(node,"AssociatedTextVariable").is_some_and(|variable|variable.ends_with("Last Page Number"));let value=if count{PAGE_COUNT.to_string()}else{attr(node,"ResultText").unwrap_or("").to_string()};append(story,&value,paragraph.as_deref(),character.as_deref());},"Br"=>append(story,"\n",paragraph.as_deref(),character.as_deref()),_=>for child in children(node){walk_story(child,story,paragraph.clone(),character.clone(),doc,colors)?;}}Ok(())}
pub(crate) fn import_story(node:&XmlNode,doc:&mut LayoutSnapshot,colors:&BTreeMap<String,[f32;4]>)->Result<TextStory,String>{let mut story=TextStory{id:identity(node)?,content:String::new(),style_runs:Vec::new()};walk_story(node,&mut story,None,None,doc,colors)?;Ok(story)}
fn content_nodes(value:&str)->Vec<XmlNode>{let mut nodes=Vec::new();for(at,piece)in value.split(PAGE_NUMBER).enumerate(){if at>0{nodes.push(XmlNode::ProcessingInstruction{target:"ACE".into(),data:"18".into()});}if !piece.is_empty(){nodes.push(XmlNode::Text{text:piece.into()});}}nodes}
#[derive(Debug)]
pub(crate) struct StoryFragmentPlan{start:usize,end:usize,index:usize,owner:Option<usize>}
impl StoryFragmentPlan{
    pub(crate) fn new(story:&TextStory,start:usize)->Result<Self,String>{if start>=story.content.len()||!story.content.is_char_boundary(start){return Err("layout.idml.story-cursor".into());}let mut end=(start+512).min(story.content.len());while !story.content.is_char_boundary(end){end-=1;}Ok(Self{start,end,index:0,owner:None})}
    pub(crate) fn advance(&mut self,story:&TextStory)->Result<Option<(usize,XmlNode)>,String>{
        if let Some(run)=story.style_runs.get(self.index){let a=usize::try_from(run.start).map_err(|_|"layout.idml.style-range")?;let b=usize::try_from(run.end).map_err(|_|"layout.idml.style-range")?;if a>b||b>story.content.len()||!story.content.is_char_boundary(a)||!story.content.is_char_boundary(b){return Err("layout.idml.style-range".into());}if a>self.start{self.end=self.end.min(a);}if b>self.start{self.end=self.end.min(b);}if a<=self.start&&b>self.start{self.owner=Some(self.index);}self.index+=1;return Ok(None);}
        let run=self.owner.and_then(|index|story.style_runs.get(index));let paragraph=run.and_then(|run|run.paragraph_style_id.as_deref());let character=run.and_then(|run|run.character_style_id.as_deref());
        let content=if story.content.as_bytes()[self.start]==b'\n'{self.end=self.start+1;element("Br",Vec::new(),Vec::new())}else{if let Some(next)=story.content[self.start..self.end].find('\n'){self.end=self.start+next;}while !story.content.is_char_boundary(self.end){self.end-=1;}if story.content[self.start..].starts_with(PAGE_COUNT){self.end=self.start+PAGE_COUNT.len_utf8();element("TextVariableInstance",vec![("Self",format!("{}-pages-{}",story.id,self.start)),("Name","Last Page Number".into()),("ResultText",String::new()),("AssociatedTextVariable","TextVariable/Last Page Number".into())],Vec::new())}else{if let Some(next)=story.content[self.start..self.end].find(PAGE_COUNT){self.end=self.start+next;}element("Content",Vec::new(),content_nodes(&story.content[self.start..self.end]))}};
        Ok(Some((self.end,element("ParagraphStyleRange",vec![("AppliedParagraphStyle",paragraph.unwrap_or("ParagraphStyle/$ID/NormalParagraphStyle").into())],vec![element("CharacterStyleRange",vec![("AppliedCharacterStyle",character.unwrap_or("CharacterStyle/$ID/[No character style]").into())],vec![content])]))))
    }
}
pub(crate) fn story_fragment(story:&TextStory,start:usize)->Result<(usize,XmlNode),String>{let mut plan=StoryFragmentPlan::new(story,start)?;loop{if let Some(fragment)=plan.advance(story)?{return Ok(fragment);}}}

pub(crate) fn frame_preferences(frame:&Frame)->Result<Vec<XmlNode>,String>{let Frame::Text{columns,inset,wrap_mode,vertical_align,..}=frame else{return Ok(Vec::new())};if !(1..=40).contains(columns){return Err("layout.idml.text-column-limit".into());}let mode=super::text_wrap::encode(wrap_mode).ok_or("layout.idml.text-wrap-mode")?;let spacing=[inset.y,inset.x,inset.height,inset.width].into_iter().map(|value|property_node("ListItem",value.to_string(),"unit")).collect();let mut preference=vec![("TextColumnCount",columns.to_string()),("UseFixedColumnWidth","false".into())];if let Some(align)=vertical_align.as_deref(){preference.push(("VerticalJustification",match align{"center"=>"CenterAlign","bottom"=>"BottomAlign",_=>"TopAlign"}.into()));}Ok(vec![element("TextFramePreference",preference,vec![element("Properties",Vec::new(),vec![element("InsetSpacing",vec![("type","list".into())],spacing)])]),element("TextWrapPreference",vec![("TextWrapMode",mode.into())],Vec::new())])}
pub(crate) fn read_frame_preferences(source:&XmlNode)->Result<(u32,LayoutRect,String,Option<String>),String>{let preference=children(source).iter().find(|node|local(node)=="TextFramePreference");let columns=preference.and_then(|node|attr(node,"TextColumnCount")).unwrap_or("1").parse::<u32>().map_err(|_|"layout.idml.text-column-limit")?;if !(1..=40).contains(&columns){return Err("layout.idml.text-column-limit".into());}let mut spacing=vec![0.0;4];if let Some(preference)=preference{if let Some(node)=nodes(preference,"InsetSpacing")?.first(){let values=nodes(node,"ListItem")?;if values.len()!=4{return Err("layout.idml.text-inset".into());}for(index,node)in values.iter().enumerate(){let mut value=String::new();text(node,&mut value);spacing[index]=value.parse::<f64>().map_err(|_|"layout.idml.text-inset")?;if !spacing[index].is_finite(){return Err("layout.idml.text-inset".into());}}}}let mode=children(source).iter().find(|node|local(node)=="TextWrapPreference").and_then(|node|attr(node,"TextWrapMode")).unwrap_or("None");let wrap_mode=super::text_wrap::decode(mode).ok_or("layout.idml.text-wrap-mode")?;let vertical=match preference.and_then(|node|attr(node,"VerticalJustification")){Some("CenterAlign")=>Some("center".to_string()),Some("BottomAlign")=>Some("bottom".to_string()),_=>None};Ok((columns,LayoutRect{x:spacing[1],y:spacing[0],width:spacing[3],height:spacing[2]},wrap_mode.into(),vertical))}

}
pub(super) mod assets {
//! 🖼️ IDML embedded raster contents preserve actual firstparty PNG/JPEG bytes.
use super::*;
use semio_s_artifact_layout_layout_model::ImageLink;
fn encoded(node:XmlNode)->Result<Vec<u8>,String>{xml_document_to_text_checked(&XmlDocument{root:Some(node),..XmlDocument::default()}).map(String::into_bytes)}
fn opening(node:XmlNode)->Result<Vec<u8>,String>{let mut bytes=encoded(node)?;if !bytes.ends_with(b"/>"){return Err("layout.idml.xml-open".into());}bytes.truncate(bytes.len()-2);bytes.push(b'>');Ok(bytes)}
fn data<'a>(doc:&'a LayoutSnapshot,frame:&Frame)->Result<(&'a ImageLink,Option<&'a str>,&'static str),String>{let Frame::Image{link_id,..}=frame else{return Err("layout.idml.image-frame".into())};let link=doc.links.iter().find(|link|&link.id==link_id).ok_or("layout.idml.missing-image-link")?;let (payload,format)=if let Some(source)=link.proxy_data_url.as_deref(){let(header,payload)=source.split_once(',').ok_or("layout.idml.image-data-url")?;let format=match header{"data:image/png;base64"=>"$ID/Portable Network Graphics (PNG)","data:image/jpeg;base64"=>"$ID/JPEG",_=>return Err("layout.idml.image-codec".into())};(Some(payload),format)}else{let format=if link.artifact_kind=="s.stdio.png"||link.path.to_ascii_lowercase().ends_with(".png"){"$ID/Portable Network Graphics (PNG)"}else if link.artifact_kind=="s.stdio.jpeg"||link.path.to_ascii_lowercase().ends_with(".jpg")||link.path.to_ascii_lowercase().ends_with(".jpeg"){"$ID/JPEG"}else{return Err("layout.idml.image-codec".into())};(None,format)};if link.width==0||link.height==0||link.dpi==0||payload.is_some_and(|payload|payload.len()>MAX_INTERCHANGE_BYTES){return Err("layout.idml.image-envelope".into());}Ok((link,payload,format))}
pub(crate) fn payload<'a>(doc:&'a LayoutSnapshot,frame:&Frame)->Result<&'a str,String>{Ok(data(doc,frame)?.1.unwrap_or(""))}
fn graphic(doc:&LayoutSnapshot,frame:&Frame,id:&str)->Result<XmlNode,String>{let(link,payload,format)=data(doc,frame)?;let b=frame.bounds();let width=f64::from(link.width)*72.0/f64::from(link.dpi);let height=f64::from(link.height)*72.0/f64::from(link.dpi);Ok(element("Image",vec![("Self",format!("{id}-graphic")),("ImageTypeName",format.into()),("ActualPpi",format!("{} {}",link.dpi,link.dpi)),("EffectivePpi",format!("{} {}",f64::from(link.width)*72.0/b.width,f64::from(link.height)*72.0/b.height)),("ItemTransform",format!("{} 0 0 {} 0 0",b.width/width,b.height/height)),("Visible","true".into())],vec![element("Properties",Vec::new(),vec![element("GraphicBounds",vec![("Left","0".into()),("Top","0".into()),("Right",width.to_string()),("Bottom",height.to_string())],Vec::new()),element("Label",Vec::new(),vec![element("KeyValuePair",vec![("Key","semio:image-link".into()),("Value",link.id.clone())],Vec::new())])]),element("Link",vec![("Self",format!("{id}-link")),("LinkResourceURI",format!("file:{}",link.path)),("LinkResourceFormat",format.into()),("StoredState",if payload.is_some(){"Embedded"}else{"Normal"}.into()),("LinkClassID","35906".into()),("LinkClientID","257".into()),("CanEmbed","true".into()),("CanUnembed","true".into())],Vec::new())]))}
pub(crate) fn attach(doc:&LayoutSnapshot,frame:&Frame,node:&mut XmlNode)->Result<(),String>{let(_,payload,_)=data(doc,frame)?;if payload.is_some_and(|payload|payload.bytes().any(|byte|!byte.is_ascii_alphanumeric()&&!b"+/=".contains(&byte))){return Err("layout.idml.image-base64".into());}let mut image=graphic(doc,frame,&identity(node)?)?;let XmlNode::Element{children:parts,..}=&mut image else{unreachable!()};let XmlNode::Element{children:properties,..}=&mut parts[0]else{unreachable!()};if let Some(payload)=payload{properties.insert(0,element("Contents",Vec::new(),vec![XmlNode::Text{text:payload.into()}]));}let XmlNode::Element{children,..}=node else{unreachable!()};children.push(image);Ok(())}
pub(crate) fn export_parts<'a>(doc:&'a LayoutSnapshot,frame:&Frame,x:f64)->Result<(Vec<u8>,&'a str,Vec<u8>),String>{export_parts_from_node(doc,frame,frame_node_at(doc,frame,x)?)}
pub(crate) fn export_parts_from_node<'a>(doc:&'a LayoutSnapshot,frame:&Frame,mut node:XmlNode)->Result<(Vec<u8>,&'a str,Vec<u8>),String>{
    let(_,payload,_)=data(doc,frame)?;if payload.is_none(){attach(doc,frame,&mut node)?;return Ok((encoded(node)?,"",Vec::new()));}let payload=payload.unwrap();let id=identity(&node)?;let XmlNode::Element{name,attrs,children}=node else{unreachable!()};let mut prefix=opening(XmlNode::Element{name,attrs,children:Vec::new()})?;for child in children{prefix.extend(encoded(child)?);}
    let XmlNode::Element{name,attrs,children}=graphic(doc,frame,&id)? else{unreachable!()};prefix.extend(opening(XmlNode::Element{name,attrs,children:Vec::new()})?);prefix.extend(b"<Properties><Contents>");let mut suffix=b"</Contents>".to_vec();
    for child in children{if let XmlNode::Element{name,children,..}=&child{if name=="Properties"{for property in children{suffix.extend(encoded(property.clone())?);}suffix.extend(b"</Properties>");continue;}}suffix.extend(encoded(child)?);}suffix.extend(b"</Image></Rectangle>");Ok((prefix,payload,suffix))
}
pub(crate) fn import(doc:&mut LayoutSnapshot,source:&XmlNode)->Result<String,String>{
    let link=nodes(source,"Link")?.first().copied();let labels=nodes(source,"KeyValuePair")?.into_iter().filter(|node|attr(node,"Key")==Some("semio:image-link")).collect::<Vec<_>>();if labels.len()>1{return Err("layout.idml.image-link-label".into());}let id=labels.first().and_then(|node|attr(node,"Value")).map(str::to_string).or(link.map(identity).transpose()?).unwrap_or_else(||format!("image-{}",doc.links.len()+1));
    let uri=link.and_then(|link|attr(link,"LinkResourceURI")).unwrap_or("");let path=uri.strip_prefix("file:").unwrap_or(uri).to_string();let contents=nodes(source,"Contents")?.first().copied();let mut proxy=None;let mut width=1;let mut height=1;let format=link.and_then(|link|attr(link,"LinkResourceFormat")).or_else(||attr(source,"ImageTypeName")).unwrap_or("");let mut kind=if format.contains("PNG"){"s.stdio.png"}else if format.contains("JPEG"){"s.stdio.jpeg"}else{""}.to_string();
    let dpi=attr(source,"ActualPpi").map(|value|numbers(value,2)).transpose()?.map_or(72.0,|values|values[0]).round().clamp(1.0,9600.0)as u32;
    if let Some(contents)=contents{let mut payload=String::new();text(contents,&mut payload);payload.retain(|character|!character.is_ascii_whitespace());let bytes=semio_framework_io_base64::base64_standard_decode(&payload).map_err(|_|"layout.idml.image-base64")?;if bytes.len()>MAX_INTERCHANGE_CONTENT_BYTES{return Err("layout.interchange.byte-limit".into());}let mime=if bytes.starts_with(b"\x89PNG\r\n\x1a\n"){if bytes.len()<24{return Err("layout.idml.png-header".into());}let w=u32::from_be_bytes(bytes[16..20].try_into().map_err(|_|"layout.idml.png-header")?);let h=u32::from_be_bytes(bytes[20..24].try_into().map_err(|_|"layout.idml.png-header")?);if u64::from(w)*u64::from(h)>4_194_304{return Err("layout.idml.image-pixel-limit".into());}let png=semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::project_png(&bytes)?;width=png.width;height=png.height;kind="s.stdio.png".into();"image/png"}else if bytes.starts_with(&[255,216,255]){kind="s.stdio.jpeg".into();"image/jpeg"}else{return Err("layout.idml.image-codec".into())};proxy=Some(format!("data:{mime};base64,{}",semio_framework_io_base64::base64_standard_encode(&bytes)));}
    if let Some(bounds)=nodes(source,"GraphicBounds")?.first(){let left=attr(bounds,"Left").unwrap_or("0").parse::<f64>().map_err(|_|"layout.idml.graphic-bounds")?;let top=attr(bounds,"Top").unwrap_or("0").parse::<f64>().map_err(|_|"layout.idml.graphic-bounds")?;let right=attr(bounds,"Right").unwrap_or("1").parse::<f64>().map_err(|_|"layout.idml.graphic-bounds")?;let bottom=attr(bounds,"Bottom").unwrap_or("1").parse::<f64>().map_err(|_|"layout.idml.graphic-bounds")?;if kind!="s.stdio.png"||proxy.is_none(){width=((right-left)*f64::from(dpi)/72.0).round().max(1.0)as u32;height=((bottom-top)*f64::from(dpi)/72.0).round().max(1.0)as u32;}}
    let value=ImageLink{id:id.clone(),path,hash:String::new(),width,height,dpi,color_profile:None,state:Some(if proxy.is_some(){"ok"}else{"missing"}.into()),proxy_data_url:proxy,artifact_kind:kind,artifact_ref:String::new()};if let Some(existing)=doc.links.iter().find(|link|link.id==id){if existing!=&value{return Err("layout.idml.conflicting-image-link".into());}}else{doc.links.push(value);}Ok(id)
}

}
pub(super) mod parents {
//! 📃️ Editable native parent pages map to real IDML MasterSpread parts and AppliedMaster references.
use super::*;
use semio_s_artifact_layout_layout_model::ParentPage;
pub(crate) fn node(doc:&LayoutSnapshot,parent:&ParentPage)->Result<XmlNode,String>{let mut items=vec![element("Page",vec![("Self",format!("{}-page",parent.id)),("Name",parent.name.clone()),("GeometricBounds",format!("0 0 {} {}",parent.height,parent.width)),("ItemTransform","1 0 0 1 0 0".into()),("AppliedMaster","n".into())],Vec::new())];for frame in &parent.frames{let mut value=frame_node(doc,frame)?;if matches!(frame,Frame::Image{..}){assets::attach(doc,frame,&mut value)?;}attach_card(doc,frame,&Default::default(),&mut value)?;items.push(value);}Ok(package("MasterSpread",element("MasterSpread",vec![("Self",parent.id.clone()),("Name",parent.name.clone()),("NamePrefix","A".into()),("BaseName",parent.name.clone()),("PageCount","1".into()),("ItemTransform","1 0 0 1 0 0".into())],items)))}
pub(crate) fn import(doc:&mut LayoutSnapshot,entries:&BTreeMap<String,Vec<u8>>,root:&XmlNode,global_layers:&[&XmlNode],colors:&BTreeMap<String,[f32;4]>,seen:&mut HashSet<String>)->Result<(),String>{
    for reference in nodes(root,"MasterSpread")?{let Some(src)=attr(reference,"src")else{continue};let part=read_xml(entries,src)?;let spread=single_part_record(&part,"MasterSpread","layout.idml.master-spread")?;let id=identity(spread)?;if !seen.insert(format!("master:{id}")){return Err("layout.idml.duplicate-identity".into());}let pages=nodes(spread,"Page")?;if pages.len()!=1{return Err("layout.idml.multi-page-master".into());}let page=pages[0];if attr(page,"AppliedMaster").is_some_and(|id|id!="n"){return Err("layout.idml.nested-master".into());}let (bounds,_,_)=geometry(page)?;if bounds.rotation.abs()>1e-8{return Err("layout.idml.rotated-page".into());}check_dimensions(bounds.width,bounds.height)?;
        let mut parent=ParentPage{id:id.clone(),name:attr(spread,"Name").unwrap_or(&id).into(),width:bounds.width,height:bounds.height,layer_ids:Vec::new(),layers:Vec::new(),frames:Vec::new()};
        parent.layers=if global_layers.is_empty(){vec![Layer{id:format!("{id}:content"),name:"Content".into(),visible:true,locked:false,object_ids:Vec::new()}]}else{global_layers.iter().map(|node|Ok(Layer{id:format!("{id}:{}",identity(node)?),name:attr(node,"Name").unwrap_or("Layer").into(),visible:attr(node,"Visible")!=Some("false"),locked:attr(node,"Locked")==Some("true"),object_ids:Vec::new()})).collect::<Result<Vec<_>,String>>()?};parent.layer_ids=parent.layers.iter().map(|layer|layer.id.clone()).collect();
        for source in children(spread).iter().filter(|node|matches!(local(node),"Rectangle"|"TextFrame")){let mut b=geometry(source)?.0;b.x-=bounds.x;b.y-=bounds.y;let frame_id=identity(source)?;if !seen.insert(format!("frame:{frame_id}")){return Err("layout.idml.duplicate-identity".into());}let layer=attr(source,"ItemLayer").and_then(|key|parent.layers.iter().position(|layer|layer.id==format!("{id}:{key}"))).unwrap_or(0);let layer_id=parent.layers[layer].id.clone();let locked=Some(attr(source,"Locked")==Some("true"));let visible=Some(attr(source,"Visible")!=Some("false"));let image=nodes(source,"Image")?.first().copied();let frame=if let Some(image)=image{Frame::Image{id:frame_id.clone(),layer_id,bounds:b,link_id:assets::import(doc,image)?,locked,visible}}else if local(source)=="TextFrame"{let story_id=attr(source,"ParentStory").ok_or("layout.idml.parent-story")?.to_string();if !doc.stories.iter().any(|story|story.id==story_id){return Err("layout.idml.missing-story".into());}let(columns,inset,wrap_mode,vertical_align)=text_styles::read_frame_preferences(source)?;Frame::Text{id:frame_id.clone(),layer_id,bounds:b,story_id,thread_next:attr(source,"NextTextFrame").filter(|id|*id!="n").map(str::to_string),columns,inset,wrap_mode,locked,visible,vertical_align}}else{Frame::Rect{id:frame_id.clone(),layer_id,bounds:b,fill:paint(source,"FillColor",colors)?,stroke:paint(source,"StrokeColor",colors)?,locked,visible}};parent.layers[layer].object_ids.push(frame_id);parent.frames.push(frame);}
        doc.parent_pages.push(parent);
    }Ok(())
}

}
pub(super) mod guides {
//! 📐️ Editable rectangular native guides map to four real IDML ruler guides with owned grouping labels.
use super::*;
fn labels(page:&str,index:usize,edge:&str)->XmlNode{element("Properties",Vec::new(),vec![element("Label",Vec::new(),vec![element("KeyValuePair",vec![("Key","semio:guide-page".into()),("Value",page.into())],Vec::new()),element("KeyValuePair",vec![("Key","semio:guide-index".into()),("Value",index.to_string())],Vec::new()),element("KeyValuePair",vec![("Key","semio:guide-edge".into()),("Value",edge.into())],Vec::new())])])}
fn label<'a>(node:&'a XmlNode,key:&str)->Result<Option<&'a str>,String>{Ok(nodes(node,"KeyValuePair")?.into_iter().find(|node|attr(node,"Key")==Some(key)).and_then(|node|attr(node,"Value")))}
pub(crate) fn nodes_for(page:&Page,index:usize,x:f64,position:usize)->Result<Vec<XmlNode>,String>{let guide=page.guides.get(index).ok_or("layout.idml.guide-index")?;if [guide.x,guide.y,guide.width,guide.height].iter().any(|value|!value.is_finite()){return Err("layout.idml.guide-geometry".into());}Ok([("left","Vertical",guide.x+x),("top","Horizontal",guide.y),("right","Vertical",guide.x+guide.width+x),("bottom","Horizontal",guide.y+guide.height)].into_iter().map(|(edge,orientation,location)|element("Guide",vec![("Self",format!("{}-guide-{index}-{edge}",page.id)),("Orientation",orientation.into()),("Location",location.to_string()),("FitToPage","true".into()),("PageIndex",position.to_string())],vec![labels(&page.id,index,edge)])).collect())}
pub(crate) fn import(spread:&XmlNode,pages:&mut[Page],origins:&[(f64,f64,f64,f64)])->Result<(),String>{let mut groups:BTreeMap<(usize,usize),[Option<f64>;4]>=BTreeMap::new();
    for guide in children(spread).iter().filter(|node|local(node)=="Guide"){let location=attr(guide,"Location").unwrap_or("0").parse::<f64>().map_err(|_|"layout.idml.guide-geometry")?;if !location.is_finite(){return Err("layout.idml.guide-geometry".into());}
        if let Some(id)=label(guide,"semio:guide-page")?{let page=pages.iter().position(|page|page.id==id).ok_or("layout.idml.guide-page")?;let index=label(guide,"semio:guide-index")?.ok_or("layout.idml.guide-index")?.parse::<usize>().map_err(|_|"layout.idml.guide-index")?;if index>=MAX_INTERCHANGE_ITEMS{return Err("layout.idml.guide-index".into());}let edge=match label(guide,"semio:guide-edge")?{Some("left")=>0,Some("top")=>1,Some("right")=>2,Some("bottom")=>3,_=>return Err("layout.idml.guide-edge".into())};let row=groups.entry((page,index)).or_insert([None;4]);if row[edge].replace(location-if edge==0||edge==2{origins[page].0}else{origins[page].1}).is_some(){return Err("layout.idml.duplicate-guide-edge".into());}}
        else{let position=attr(guide,"PageIndex").unwrap_or("0").parse::<usize>().map_err(|_|"layout.idml.guide-page")?;let page=pages.get_mut(position).ok_or("layout.idml.guide-page")?;let(x,y,_,_)=origins[position];page.guides.push(match attr(guide,"Orientation").unwrap_or("Horizontal"){"Horizontal"=>LayoutRect{x:0.0,y:location-y,width:page.width,height:0.0},"Vertical"=>LayoutRect{x:location-x,y:0.0,width:0.0,height:page.height},_=>return Err("layout.idml.guide-orientation".into())});}
    }
    for((page,_),edges)in groups{let[left,top,right,bottom]=edges;let(left,top,right,bottom)=(left.ok_or("layout.idml.guide-edges")?,top.ok_or("layout.idml.guide-edges")?,right.ok_or("layout.idml.guide-edges")?,bottom.ok_or("layout.idml.guide-edges")?);pages[page].guides.push(LayoutRect{x:left,y:top,width:right-left,height:bottom-top});}Ok(())
}

}
pub(super) mod overrides {
//! 📎️ IDML overrides suppress master items and materialize editable body copies with sparse relationship labels.
use super::*;
use semio_s_artifact_layout_layout_model::{PageOverride,ParentPage,apply_page_override};
const SOURCE:&str="semio:override-source";
const FIELDS:&str="semio:override-fields";
fn parent<'a>(doc:&'a LayoutSnapshot,page:&Page)->Result<&'a ParentPage,String>{let id=page.parent_page_id.as_ref().ok_or("layout.idml.override-source")?;doc.parent_pages.iter().find(|parent|&parent.id==id).ok_or_else(||"layout.idml.override-source".into())}
pub(crate) fn source<'a>(doc:&'a LayoutSnapshot,page:&Page,index:usize)->Result<&'a Frame,String>{let item=page.overrides.get(index).ok_or("layout.idml.override-index")?;if page.overrides.len()>64||item.object_id.is_empty()||item.object_id.len()>256||item.object_id.chars().any(char::is_whitespace){return Err("layout.idml.override-envelope".into());}if page.overrides[..index].iter().any(|earlier|earlier.object_id==item.object_id){return Err("layout.idml.duplicate-override".into());}let parent=parent(doc,page)?;let frame=parent.frames.iter().find(|frame|frame.id()==item.object_id).ok_or("layout.idml.override-source")?;if matches!(frame,Frame::Text{thread_next:Some(_),..})||parent.frames.iter().any(|candidate|matches!(candidate,Frame::Text{thread_next:Some(next),..}if next==frame.id())){return Err("layout.idml.threaded-master-override".into());}if item.bounds.as_ref().is_some_and(|bounds|[bounds.x,bounds.y,bounds.width,bounds.height,bounds.rotation].iter().any(|value|!value.is_finite())||bounds.width<0.0||bounds.height<0.0){return Err("layout.idml.override-bounds".into());}Ok(frame)}
fn resolved(doc:&LayoutSnapshot,page:&Page,index:usize)->Result<Frame,String>{let mut frame=source(doc,page,index)?.clone();apply_page_override(&mut frame,&page.overrides[index]);Ok(frame)}
fn used(doc:&LayoutSnapshot,id:&str)->bool{doc.pages.iter().any(|page|page.id==id||page.layers.iter().any(|layer|layer.id==id)||page.frames.iter().any(|frame|frame.id()==id))||doc.parent_pages.iter().any(|page|page.id==id||page.layers.iter().any(|layer|layer.id==id)||page.frames.iter().any(|frame|frame.id()==id))||doc.spreads.iter().any(|spread|spread.id==id)||doc.stories.iter().any(|story|story.id==id)||doc.links.iter().any(|link|link.id==id)||doc.paragraph_styles.iter().any(|style|style.id==id)||doc.character_styles.iter().any(|style|style.id==id)}
fn copy_id(doc:&LayoutSnapshot,page:&Page,index:usize)->String{let mut suffix=0;loop{let id=format!("{}-override-{index}-{suffix}",page.id);if !used(doc,&id){return id;}suffix+=1;}}
fn tag(doc:&LayoutSnapshot,page:&Page,index:usize,node:&mut XmlNode)->Result<(),String>{let item=page.overrides.get(index).ok_or("layout.idml.override-index")?;let mut fields=Vec::new();if item.bounds.is_some(){fields.push("bounds");}if item.visible.is_some(){fields.push("visible");}if item.locked.is_some(){fields.push("locked");}let XmlNode::Element{attrs,children,..}=node else{return Err("layout.idml.override-copy".into())};let self_attr=attrs.iter_mut().find(|attr|attr.name=="Self").ok_or("layout.idml.override-copy")?;self_attr.value=copy_id(doc,page,index);let labels=element("Label",Vec::new(),vec![element("KeyValuePair",vec![("Key",SOURCE.into()),("Value",item.object_id.clone())],Vec::new()),element("KeyValuePair",vec![("Key",FIELDS.into()),("Value",fields.join(" "))],Vec::new())]);if let Some(XmlNode::Element{children:properties,..})=children.iter_mut().find(|node|local(node)=="Properties"){properties.push(labels);}else{children.insert(0,element("Properties",Vec::new(),vec![labels]));}Ok(())}
pub(crate) fn node(doc:&LayoutSnapshot,page:&Page,index:usize,x:f64,drawings:&crate::card_scene::CardDrawings)->Result<XmlNode,String>{let frame=resolved(doc,page,index)?;let mut node=frame_node_at(doc,&frame,x)?;tag(doc,page,index,&mut node)?;attach_card(doc,&frame,drawings,&mut node)?;if matches!(frame,Frame::Image{..}){assets::attach(doc,&frame,&mut node)?;}Ok(node)}
pub(crate) fn image_parts<'a>(doc:&'a LayoutSnapshot,page:&Page,index:usize,x:f64)->Result<(Vec<u8>,&'a str,Vec<u8>),String>{let frame=resolved(doc,page,index)?;let mut node=frame_node_at(doc,&frame,x)?;tag(doc,page,index,&mut node)?;assets::export_parts_from_node(doc,&frame,node)}
pub(crate) fn payload<'a>(doc:&'a LayoutSnapshot,page:&Page,index:usize)->Result<&'a str,String>{assets::payload(doc,source(doc,page,index)?)}
pub(super) fn read_page(doc:&LayoutSnapshot,page:&mut Page,node:&XmlNode,show_master_items:bool)->Result<(),String>{let transform=attr(node,"MasterPageTransform").map(|value|numbers(value,6).map_err(|_|"layout.idml.master-page-transform")).transpose()?.unwrap_or_else(||vec![1.0,0.0,0.0,1.0,0.0,0.0]);if transform[0]!=1.0||transform[1]!=0.0||transform[2]!=0.0||transform[3]!=1.0||transform.iter().any(|number|!number.is_finite()){return Err("layout.idml.master-page-transform".into());}let list=attr(node,"OverrideList").unwrap_or("");for id in list.split_whitespace(){if page.overrides.len()>=64{return Err("layout.idml.override-envelope".into());}if page.overrides.iter().any(|item|item.object_id==id){return Err("layout.idml.duplicate-override".into());}if !parent(doc,page)?.frames.iter().any(|frame|frame.id()==id){return Err("layout.idml.override-source".into());}page.overrides.push(PageOverride{object_id:id.into(),bounds:None,visible:Some(false),locked:None});}if (show_master_items&&transform[4]==0.0&&transform[5]==0.0)||page.parent_page_id.is_none(){return Ok(());}for frame in &parent(doc,page)?.frames{if page.overrides.iter().any(|item|item.object_id==frame.id()){continue;}if page.overrides.len()>=64{return Err("layout.idml.override-envelope".into());}let mut bounds=frame.bounds().clone();bounds.x+=transform[4];bounds.y+=transform[5];page.overrides.push(PageOverride{object_id:frame.id().into(),bounds:show_master_items.then_some(bounds),visible:(!show_master_items).then_some(false),locked:None});}Ok(())}
fn label<'a>(node:&'a XmlNode,key:&str)->Result<Option<&'a str>,String>{let values=nodes(node,"KeyValuePair")?.into_iter().filter(|node|attr(node,"Key")==Some(key)).collect::<Vec<_>>();if values.len()>1{return Err("layout.idml.override-label".into());}Ok(values.first().and_then(|node|attr(node,"Value")))}
fn same_bounds(a:&LayoutBounds,b:&LayoutBounds)->bool{[a.x-b.x,a.y-b.y,a.width-b.width,a.height-b.height,a.rotation-b.rotation].iter().all(|difference|difference.abs()<1e-8)}
fn same_content(a:&Frame,b:&Frame)->bool{match(a,b){(Frame::Rect{fill:a,stroke:b,..},Frame::Rect{fill:c,stroke:d,..})=>a==c&&b==d,(Frame::Text{story_id:a,thread_next:b,columns:c,inset:d,wrap_mode:e,..},Frame::Text{story_id:f,thread_next:g,columns:h,inset:i,wrap_mode:j,..})=>a==f&&b==g&&c==h&&d==i&&e==j,(Frame::Image{link_id:a,..},Frame::Image{link_id:b,..})=>a==b,(Frame::Card{card_kind:a,content:b,link_id:c,..},Frame::Card{card_kind:d,content:e,link_id:f,..})=>a==d&&b==e&&c==f,_=>false}}
pub(super) fn recover(page:&mut Page,parent:&ParentPage,node:&XmlNode,candidate:&Frame)->Result<Option<String>,String>{let Some(id)=label(node,SOURCE)? else{return Ok(None)};let slot=page.overrides.iter().position(|item|item.object_id==id).ok_or("layout.idml.override-source")?;let base=parent.frames.iter().find(|frame|frame.id()==id).ok_or("layout.idml.override-source")?;let fields=label(node,FIELDS)?.ok_or("layout.idml.override-label")?.split_whitespace().collect::<Vec<_>>();if fields.len()>3||fields.iter().enumerate().any(|(index,field)|!matches!(*field,"bounds"|"visible"|"locked")||fields[..index].contains(field)){return Err("layout.idml.override-label".into());}if !same_content(base,candidate)||(!fields.contains(&"bounds")&&!same_bounds(base.bounds(),candidate.bounds()))||(!fields.contains(&"visible")&&base.visible()!=candidate.visible())||(!fields.contains(&"locked")&&base.locked()!=candidate.locked()){return Err("layout.idml.override-copy-content".into());}page.overrides[slot]=PageOverride{object_id:id.into(),bounds:fields.contains(&"bounds").then(||candidate.bounds().clone()),visible:fields.contains(&"visible").then(||candidate.visible()),locked:fields.contains(&"locked").then(||candidate.locked())};Ok(Some(id.to_string()))}

}
use std::collections::{BTreeMap, HashSet};
use semio_s_artifact_stdio_zip::{ZipSnapshot, schema::snapshot::ZipEntry};
use semio_s_artifact_stdio_xml::{schema::snapshot::{XmlAttr, XmlDocument, XmlNode}, standards::v1_0::subsets::base::io::text::snapshot::{xml_document_from_text, xml_document_to_text_checked}};
pub(super) const MIME: &str = "application/vnd.adobe.indesign-idml-package";
pub(super) const NS: &str = "http://ns.adobe.com/AdobeInDesign/idml/1.0/packaging";
fn local(node: &XmlNode) -> &str { match node { XmlNode::Element { name, .. } => name.rsplit(':').next().unwrap_or(name), _ => "" } }
fn attr<'a>(node: &'a XmlNode, key: &str) -> Option<&'a str> { match node { XmlNode::Element { attrs, .. } => attrs.iter().find(|attr| attr.name == key).map(|attr| attr.value.as_str()), _ => None } }
fn children(node: &XmlNode) -> &[XmlNode] { match node { XmlNode::Element { children, .. } => children, _ => &[] } }
fn find<'a>(node: &'a XmlNode, name: &str, out: &mut Vec<&'a XmlNode>, depth: usize) -> Result<(), String> {
    if depth > 128 || out.len() >= MAX_INTERCHANGE_ITEMS { return Err("layout.idml.node-limit".into()); }
    if local(node) == name { out.push(node); }
    for child in children(node) { find(child, name, out, depth + 1)?; }
    Ok(())
}
fn nodes<'a>(node: &'a XmlNode, name: &str) -> Result<Vec<&'a XmlNode>, String> { let mut out = Vec::new(); find(node, name, &mut out, 0)?; Ok(out) }
/// 📦️ Selects genuine records inside an IDML packaging element or a bare part.
fn part_records<'a>(root: &'a XmlNode, expected: &str) -> Result<Vec<&'a XmlNode>, String> {
    let XmlNode::Element { name, .. } = root else { return Ok(Vec::new()); };
    if name == expected && attr(root, "xmlns").unwrap_or("").is_empty() {
        return Ok(vec![root]);
    }
    let packaging = if name == expected {
        attr(root, "xmlns") == Some(NS)
    } else {
        let Some((prefix, local_name)) = name.split_once(':') else { return Ok(Vec::new()); };
        local_name == expected && attr(root, &format!("xmlns:{prefix}")) == Some(NS)
    };
    if !packaging {
        return Ok(Vec::new());
    }
    let mut records = Vec::new();
    for child in children(root) {
        if matches!(child, XmlNode::Element { name, .. } if name == expected)
            && attr(child, "xmlns").or_else(|| attr(root, "xmlns")).unwrap_or("").is_empty()
        {
            if records.len() >= MAX_INTERCHANGE_ITEMS { return Err("layout.idml.node-limit".into()); }
            records.push(child);
        }
    }
    Ok(records)
}
fn single_part_record<'a>(root: &'a XmlNode, name: &str, error: &str) -> Result<&'a XmlNode, String> {
    let records = part_records(root, name)?;
    match records.as_slice() {
        [record] => Ok(*record),
        _ => Err(error.into()),
    }
}
fn text(node: &XmlNode, out: &mut String) {
    match node { XmlNode::Text { text } | XmlNode::CData { text } => out.push_str(text), _ => for child in children(node) { text(child, out); } }
}
fn safe_member(name: &str) -> Result<(), String> {
    if name.is_empty() || name.starts_with('/') || name.contains('\\') || name.contains(':') || name.split('/').any(|part| part == ".." || part == "." || part.is_empty()) { Err("layout.idml.member-path".into()) } else { Ok(()) }
}
fn read_xml(entries: &BTreeMap<String, Vec<u8>>, name: &str) -> Result<XmlNode, String> {
    safe_member(name)?;
    let bytes = entries.get(name).ok_or_else(|| format!("layout.idml.missing-member:{name}"))?;
    let source = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    let doc = xml_document_from_text(source)?;
    if doc.doctype.is_some() { return Err("layout.idml.doctype".into()); }
    doc.root.ok_or_else(|| "layout.idml.missing-root".into())
}
fn numbers(value: &str, count: usize) -> Result<Vec<f64>, String> {
    let values = value.split_whitespace().map(str::parse::<f64>).collect::<Result<Vec<_>, _>>().map_err(|_| "layout.idml.numeric-value")?;
    if values.len() != count || values.iter().any(|value| !value.is_finite()) { return Err("layout.idml.numeric-value".into()); }
    Ok(values)
}
fn matrix(node: &XmlNode) -> Result<[f64; 6], String> { let values = numbers(attr(node, "ItemTransform").unwrap_or("1 0 0 1 0 0"), 6)?; Ok([values[0], values[1], values[2], values[3], values[4], values[5]]) }
fn point(matrix: [f64; 6], x: f64, y: f64) -> (f64, f64) { (matrix[0]*x + matrix[2]*y + matrix[4], matrix[1]*x + matrix[3]*y + matrix[5]) }
fn geometry(node: &XmlNode) -> Result<(LayoutBounds, f64, f64), String> {
    let m = matrix(node)?;
    let (left, top, right, bottom) = if let Some(value) = attr(node, "GeometricBounds") { let v = numbers(value, 4)?; (v[1], v[0], v[3], v[2]) } else {
        let points = nodes(node, "PathPointType")?;
        if points.len() != 4 { return Err("layout.idml.non-rectangular-path".into()); }
        for node in &points {let anchor=attr(node,"Anchor").ok_or("layout.idml.path-anchor")?;let expected=numbers(anchor,2)?;for key in ["LeftDirection","RightDirection"]{if let Some(value)=attr(node,key){if numbers(value,2)?!=expected{return Err("layout.idml.curved-path".into());}}}}
        let points = points.iter().map(|node| numbers(attr(node, "Anchor").ok_or("layout.idml.path-anchor")?, 2)).collect::<Result<Vec<_>,_>>()?;
        let left = points.iter().map(|p|p[0]).fold(f64::INFINITY,f64::min);
        let top = points.iter().map(|p|p[1]).fold(f64::INFINITY,f64::min);
        let right = points.iter().map(|p|p[0]).fold(f64::NEG_INFINITY,f64::max);
        let bottom = points.iter().map(|p|p[1]).fold(f64::NEG_INFINITY,f64::max);
        if points.iter().any(|p| (p[0]!=left && p[0]!=right)||(p[1]!=top && p[1]!=bottom)) { return Err("layout.idml.non-rectangular-path".into()); }
        (left,top,right,bottom)
    };
    let sx = m[0].hypot(m[1]); let sy = m[2].hypot(m[3]);
    if sx <= 0.0 || sy <= 0.0 || (m[0]*m[2]+m[1]*m[3]).abs() > 1e-8*sx*sy || m[0]*m[3]-m[1]*m[2] <= 0.0 { return Err("layout.idml.skew-or-reflection".into()); }
    let (cx,cy) = point(m,(left+right)/2.0,(top+bottom)/2.0);
    Ok((LayoutBounds { x:cx-(right-left)*sx*0.5, y:cy-(bottom-top)*sy*0.5, width:(right-left)*sx, height:(bottom-top)*sy, rotation:m[1].atan2(m[0]) },cx,cy))
}
fn identity(node: &XmlNode) -> Result<String, String> { attr(node,"Self").filter(|id|!id.is_empty()).map(str::to_string).ok_or_else(||"layout.idml.missing-identity".into()) }
fn paint_colors(entries:&BTreeMap<String,Vec<u8>>,root:&XmlNode)->Result<BTreeMap<String,[f32;4]>,String>{
    let mut colors=BTreeMap::from([("Color/Black".into(),[0.0,0.0,0.0,1.0])]);
    for reference in nodes(root,"Graphic")?{let Some(source)=attr(reference,"src")else{continue};let part=read_xml(entries,source)?;for color in nodes(&part,"Color")?{if attr(color,"Space")!=Some("RGB"){continue;}let values=numbers(attr(color,"ColorValue").ok_or("layout.idml.color-value")?,3)?;if values.iter().any(|value|*value<0.0||*value>255.0){return Err("layout.idml.color-value".into());}colors.insert(identity(color)?,[values[0]as f32/255.0,values[1]as f32/255.0,values[2]as f32/255.0,1.0]);}}
    Ok(colors)
}
fn opacity(node:&XmlNode,scope:&str)->Result<f32,String>{let Some(setting)=children(node).iter().find(|child|local(child)==scope)else{return Ok(1.0)};let Some(blend)=nodes(setting,"BlendingSetting")?.first().copied()else{return Ok(1.0)};if attr(blend,"BlendMode").is_some_and(|mode|mode!="Normal"){return Err("layout.idml.blend-mode".into());}let value=attr(blend,"Opacity").unwrap_or("100").parse::<f32>().map_err(|_|"layout.idml.opacity")?;if !value.is_finite()||!(0.0..=100.0).contains(&value){return Err("layout.idml.opacity".into());}Ok(value/100.0)}
fn transparency(name:&str,alpha:f32)->XmlNode{element(name,Vec::new(),vec![element("BlendingSetting",vec![("BlendMode","Normal".into()),("Opacity",(alpha*100.0).to_string())],Vec::new())])}
fn paint(node:&XmlNode,key:&str,colors:&BTreeMap<String,[f32;4]>)->Result<Option<[f32;4]>,String>{match attr(node,key){None|Some("Swatch/None")|Some("$ID/None")=>Ok(None),Some(id)=>{let mut color=colors.get(id).copied().ok_or_else(||format!("layout.idml.unsupported-color:{id}"))?;color[3]*=opacity(node,"TransparencySetting")?*opacity(node,if key=="FillColor"{"FillTransparencySetting"}else{"StrokeTransparencySetting"})?;Ok(Some(color))}}}
pub(super) fn frame_colors(frame:&Frame)->Result<Vec<XmlNode>,String>{let mut out=Vec::new();if let Frame::Rect{id,fill,stroke,..}=frame{for (name,color) in [("fill",fill),("stroke",stroke)]{if let Some(color)=color{if color.iter().any(|channel|!channel.is_finite()||*channel<0.0||*channel>1.0){return Err("layout.idml.paint-alpha".into());}out.push(element("Color",vec![("Self",format!("Color/{id}-{name}")),("Name",format!("{id}-{name}")),("Model","Process".into()),("Space","RGB".into()),("ColorValue",format!("{} {} {}",color[0]*255.0,color[1]*255.0,color[2]*255.0))],Vec::new()));}}}Ok(out)}
pub(super) fn frame_node(doc:&LayoutSnapshot,frame:&Frame)->Result<XmlNode,String>{
    let b=frame.bounds();let(sin,cos)=b.rotation.sin_cos();let tx=b.x+b.width*0.5-cos*b.width*0.5+sin*b.height*0.5;let ty=b.y+b.height*0.5-sin*b.width*0.5-cos*b.height*0.5;
    let mut attrs=vec![("Self",frame.id().into()),("ItemLayer",frame.layer_id().into()),("ItemTransform",format!("{cos} {sin} {} {cos} {tx} {ty}",-sin)),("Locked",frame.locked().to_string()),("Visible",frame.visible().to_string())];
    let name=match frame{
        Frame::Text{story_id,thread_next,..}=>{attrs.push(("FillColor","Swatch/None".into()));attrs.push(("StrokeColor","Swatch/None".into()));attrs.push(("ParentStory",story_id.clone()));attrs.push(("PreviousTextFrame",doc.pages.iter().flat_map(|page|&page.frames).chain(doc.parent_pages.iter().flat_map(|page|&page.frames)).find_map(|candidate|match candidate{Frame::Text{id,thread_next:Some(next),..}if next==frame.id()=>Some(id.clone()),_=>None}).unwrap_or_else(||"n".into())));attrs.push(("NextTextFrame",thread_next.clone().unwrap_or_else(||"n".into())));"TextFrame"},
        Frame::Rect{id,fill,stroke,..}=>{frame_colors(frame)?;attrs.push(("FillColor",fill.map_or_else(||"Swatch/None".into(),|_|format!("Color/{id}-fill"))));attrs.push(("StrokeColor",stroke.map_or_else(||"Swatch/None".into(),|_|format!("Color/{id}-stroke"))));"Rectangle"},
        Frame::Image{..}=>{attrs.push(("ContentType","GraphicType".into()));attrs.push(("FillColor","Swatch/None".into()));attrs.push(("StrokeColor","Swatch/None".into()));"Rectangle"},
        Frame::Card{..}=>{attrs.push(("ContentType","GraphicType".into()));attrs.push(("FillColor","Swatch/None".into()));attrs.push(("StrokeColor","Swatch/None".into()));"Rectangle"},
    };let mut content=vec![path_geometry(b.width,b.height)];content.extend(text_styles::frame_preferences(frame)?);if let Frame::Rect{fill,stroke,..}=frame{if let Some(fill)=fill{content.push(transparency("FillTransparencySetting",fill[3]));}if let Some(stroke)=stroke{content.push(transparency("StrokeTransparencySetting",stroke[3]));}}Ok(element(name,attrs,content))
}
/// 🧺️ The page label carrying the layout groups.
const GROUPS_LABEL: &str = "semio:groups";
/// 🪪️ The layout id of a `Group` element.
const GROUP_ID_LABEL: &str = "semio:group-id";
/// 🪆️ The layout group enclosing a `Group` element, empty for none.
const GROUP_PARENT_LABEL: &str = "semio:group-parent";
mod groups {
//! 🧺️ Page groups of an imported spread: the layout label when the file carries it, else its native groups.
use super::*;
use semio_s_artifact_layout_layout_model::FrameGroup;

fn composed(a:[f64;6],b:[f64;6])->[f64;6]{[a[0]*b[0]+a[2]*b[1],a[1]*b[0]+a[3]*b[1],a[0]*b[2]+a[2]*b[3],a[1]*b[2]+a[3]*b[3],a[0]*b[4]+a[2]*b[5]+a[4],a[1]*b[4]+a[3]*b[5]+a[5]]}

/// 🪆️ Lists the page items of one spread item in paint order, giving each grouped item its spread transform.
pub(super) fn flatten(node:&XmlNode,outer:[f64;6],parent:Option<&str>,seen:&mut HashSet<String>,items:&mut Vec<(XmlNode,Option<String>)>,groups:&mut Vec<FrameGroup>,depth:usize)->Result<(),String>{
    if depth>64{return Err("layout.idml.group-depth".into());}
    if local(node)=="Group"{
        let element=identity(node)?;if !seen.insert(format!("group:{element}")){return Err("layout.idml.duplicate-identity".into());}
        let own=children(node).iter().find(|child|local(child)=="Properties");
        let labelled=|key:&str|->Result<Option<String>,String>{Ok(match own{Some(own)=>nodes(own,"KeyValuePair")?.into_iter().find(|pair|attr(pair,"Key")==Some(key)).and_then(|pair|attr(pair,"Value")).map(str::to_string),None=>None})};
        let id=labelled(GROUP_ID_LABEL)?.filter(|id|!id.is_empty()).unwrap_or(element);
        let enclosing=match labelled(GROUP_PARENT_LABEL)?{Some(written)=>Some(written).filter(|written|!written.is_empty()),None=>parent.map(str::to_string)};
        let transform=composed(outer,matrix(node)?);
        groups.push(FrameGroup{id:id.clone(),name:attr(node,"Name").filter(|name|!name.starts_with("$ID/")).unwrap_or("").to_string(),parent_id:enclosing,frame_ids:Vec::new()});
        for child in children(node).iter().filter(|node|matches!(local(node),"Rectangle"|"TextFrame"|"Polygon"|"Oval"|"Group")){flatten(child,transform,Some(&id),seen,items,groups,depth+1)?;}
        return Ok(());
    }
    let mut item=node.clone();
    if parent.is_some(){
        let value=composed(outer,matrix(node)?).iter().map(f64::to_string).collect::<Vec<_>>().join(" ");
        if let XmlNode::Element{attrs,..}=&mut item{match attrs.iter_mut().find(|attr|attr.name=="ItemTransform"){Some(attr)=>attr.value=value,None=>attrs.push(XmlAttr{name:"ItemTransform".into(),value})}}
    }
    items.push((item,parent.map(str::to_string)));
    Ok(())
}

/// ✂️ Drops the members the page does not hold and every group left empty.
fn pruned(mut groups:Vec<FrameGroup>,page:&Page)->Vec<FrameGroup>{
    for group in &mut groups{group.frame_ids.retain(|id|page.frames.iter().any(|frame|frame.id()==id));group.frame_ids.sort();}
    loop{
        let parents:HashSet<String>=groups.iter().filter_map(|group|group.parent_id.clone()).collect();
        let before=groups.len();
        groups.retain(|group|!group.frame_ids.is_empty()||parents.contains(&group.id));
        if groups.len()==before{break;}
    }
    groups.sort_by(|a,b|a.id.cmp(&b.id));
    groups
}

/// 📥️ Assigns the groups of every page of one spread, reporting what a label names that the page cannot hold.
pub(super) fn import(pages:&mut [Page],first:usize,labelled:&BTreeMap<usize,String>,native:&[FrameGroup],members:&[(usize,String,String)],diagnostics:&mut Vec<InterchangeDiagnostic>){
    for (at,page) in pages.iter_mut().enumerate().skip(first){
        let mut source=match labelled.get(&at){
            Some(label)=>match semio_framework_pack_json::from_json_str::<Vec<FrameGroup>>(label,semio_framework_pack_json::JsonMemberPolicy::Reject){
                Ok(groups)=>groups,
                Err(_)=>{diagnostics.push(diagnostic("layout.idml.groups-dropped",&page.id));Vec::new()}
            },
            None=>Vec::new(),
        };
        let reported=!source.is_empty();
        for group in native{
            let frame_ids:Vec<String>=members.iter().filter(|(page,id,_)|*page==at&&*id==group.id).map(|(_,_,frame)|frame.clone()).collect();
            if !source.iter().any(|held|held.id==group.id){source.push(FrameGroup{frame_ids,..group.clone()});}
        }
        let listed:usize=source.iter().map(|group|group.frame_ids.len()).sum();
        let groups=pruned(source,page);
        if reported&&groups.iter().map(|group|group.frame_ids.len()).sum::<usize>()!=listed{diagnostics.push(diagnostic("layout.idml.groups-pruned",&page.id));}
        if semio_s_artifact_layout_layout_model::validation::validate_page_groups(&groups,&page.frames).is_err(){diagnostics.push(diagnostic("layout.idml.groups-dropped",&page.id));continue;}
        page.groups=groups;
    }
}
}
pub(crate) fn import(bytes: &[u8], name: &str, control: &mut InterchangeControl<'_>) -> Result<InterchangeResult<LayoutSnapshot>, String> {
    let archive = semio_s_artifact_stdio_idml::IdmlPackage::decode(bytes).map_err(|error|error.replacen("stdio.idml.","layout.idml.",1))?.into_archive();
    if archive.entries.len() > MAX_INTERCHANGE_ITEMS { return Err("layout.idml.member-limit".into()); }
    let stored_mimetype=archive.entries.first().is_some_and(|entry|entry.name=="mimetype"&&entry.metadata.compression_method==0);
    let mut entries = BTreeMap::new(); let mut total=0usize;
    for entry in archive.entries {
        if entry.name.ends_with('/')&&entry.data.is_empty(){safe_member(entry.name.trim_end_matches('/'))?;continue;}
        safe_member(&entry.name)?;
        total=total.checked_add(entry.data.len()).ok_or("layout.interchange.byte-limit")?;
        if total>MAX_INTERCHANGE_CONTENT_BYTES { return Err("layout.interchange.byte-limit".into()); }
        if entries.insert(entry.name,entry.data).is_some(){return Err("layout.idml.duplicate-member".into());}
    }
    if !stored_mimetype||entries.get("mimetype").map(Vec::as_slice)!=Some(MIME.as_bytes()) {return Err("layout.idml.mimetype".into());}
    let root=read_xml(&entries,"designmap.xml")?;
    if local(&root)!="Document" {return Err("layout.idml.designmap".into());}
    let version=attr(&root,"DOMVersion").ok_or("layout.idml.dom-version")?;
    let mut doc=document(name); let mut seen=HashSet::new();
    let mut diagnostics=vec![diagnostic("layout.idml.subset",&format!("IDML DOMVersion {version}: editable rectangular pages/frames and Unicode stories. Embedded PNG/JPEG, one-page parent templates, paragraph/character typography and RGB paint are mapped. Nonrectangular paths, cropping/effects, color profiles, nested masters and threaded master overrides require review."))];
    let colors=paint_colors(&entries,&root)?;
    text_styles::import_styles(&mut doc,&entries,&root,&colors)?;
    let layers=nodes(&root,"Layer")?;
    let mut refs=Vec::new();
    for node in nodes(&root,"Story")? { if let Some(src)=attr(node,"src") {refs.push(src.to_string());} }
    for src in refs {
        let part=read_xml(&entries,&src)?;
        let stories = part_records(&part, "Story")?;
        if stories.is_empty() { return Err("layout.idml.story".into()); }
        for story in stories {
            let id=identity(story)?; if !seen.insert(format!("story:{id}")){return Err("layout.idml.duplicate-identity".into());}
            let imported=text_styles::import_story(story,&mut doc,&colors)?;doc.stories.push(imported);
        }
    }
    parents::import(&mut doc,&entries,&root,&layers,&colors,&mut seen)?;
    for reference in nodes(&root,"MasterSpread")?{let Some(src)=attr(reference,"src")else{continue};if !nodes(&read_xml(&entries,src)?,"Group")?.is_empty(){diagnostics.push(diagnostic("layout.idml.unsupported-item","Group on a master spread: its frames are not imported"));break;}}
    let spreads=nodes(&root,"Spread")?;
    for (si,reference) in spreads.iter().enumerate() {
        checkpoint(control,si,spreads.len())?;
        let src=attr(reference,"src").ok_or("layout.idml.spread-reference")?;
        let part=read_xml(&entries,src)?;
        let spread=single_part_record(&part,"Spread","layout.idml.spread")?;
        let spread_id=identity(spread)?;let mut labelled=BTreeMap::new();let mut page_ids=Vec::new();let first=doc.pages.len();let mut origins=Vec::new();let mut recovered_overrides=HashSet::new();
        for source in nodes(spread,"Page")? {
            if doc.pages.len()>=MAX_INTERCHANGE_PAGES{return Err("layout.interchange.page-limit".into());}
            let id=identity(source)?; if !seen.insert(format!("page:{id}")){return Err("layout.idml.duplicate-identity".into());}
            let (b,_,_)=geometry(source)?;check_dimensions(b.width,b.height)?;
            if b.rotation.abs()>1e-8{return Err("layout.idml.rotated-page".into());}
            let mut page=page(id.clone(),b.width,b.height);page.parent_page_id=attr(source,"AppliedMaster").filter(|id|*id!="n").map(str::to_string);if page.parent_page_id.as_ref().is_some_and(|id|!doc.parent_pages.iter().any(|parent|&parent.id==id)){return Err("layout.idml.missing-master".into());}page.name=attr(source,"Name").unwrap_or(&id).into();if let Some(value)=nodes(source,"KeyValuePair")?.into_iter().find(|node|attr(node,"Key")==Some(GROUPS_LABEL)).and_then(|node|attr(node,"Value")){labelled.insert(doc.pages.len(),value.to_string());}page.spread_id=spread_id.clone();
            if let Some(margin)=children(source).iter().find(|node|local(node)=="MarginPreference"){let scalar=|key:&str|->Result<f64,String>{let number=attr(margin,key).unwrap_or("0").parse::<f64>().map_err(|_|"layout.idml.page-margin")?;if !number.is_finite(){return Err("layout.idml.page-margin".into());}Ok(number)};page.margins=PageMargins{top:scalar("Top")?,right:scalar("Right")?,bottom:scalar("Bottom")?,left:scalar("Left")?};page.columns=PageColumns{count:attr(margin,"ColumnCount").unwrap_or("1").parse().map_err(|_|"layout.idml.page-columns")?,gutter:scalar("ColumnGutter")?};}
            if !layers.is_empty(){page.layers=layers.iter().map(|node|Ok(Layer{id:format!("{}:{}",id,identity(node)?),name:attr(node,"Name").unwrap_or("Layer").into(),visible:attr(node,"Visible")!=Some("false"),locked:attr(node,"Locked")==Some("true"),object_ids:Vec::new()})).collect::<Result<Vec<_>,String>>()?;page.layer_ids=page.layers.iter().map(|layer|layer.id.clone()).collect();}
            overrides::read_page(&doc,&mut page,source,attr(spread,"ShowMasterItems")!=Some("false"))?;origins.push((b.x,b.y,b.width,b.height));page_ids.push(id);doc.pages.push(page);
        }
        let mut items=Vec::new();let mut native=Vec::new();let mut members=Vec::new();
        for source in children(spread).iter().filter(|node|matches!(local(node),"Rectangle"|"TextFrame"|"Polygon"|"Oval"|"Group")) {groups::flatten(source,[1.0,0.0,0.0,1.0,0.0,0.0],None,&mut seen,&mut items,&mut native,0)?;}
        for (source,group) in &items {
            if matches!(local(source),"Oval"|"Polygon"){diagnostics.push(diagnostic("layout.idml.unsupported-item",local(source)));continue;}
            let (mut b,cx,cy)=match geometry(source){Ok(value)=>value,Err(error)=>{diagnostics.push(diagnostic("layout.idml.geometry",&error));continue;}};
            let index=origins.iter().position(|&(x,y,w,h)|cx>=x&&cx<=x+w&&cy>=y&&cy<=y+h).ok_or("layout.idml.pasteboard-item")?;
            let image=nodes(source,"Image")?.first().copied();let image_link=image.map(|source|assets::import(&mut doc,source)).transpose()?;
            let page=&mut doc.pages[first+index];b.x-=origins[index].0;b.y-=origins[index].1;
            let id=identity(source)?;if !seen.insert(format!("frame:{id}")){return Err("layout.idml.duplicate-identity".into());}
            let layer=attr(source,"ItemLayer").and_then(|id|page.layers.iter().position(|layer|layer.id==format!("{}:{id}",page.id))).unwrap_or(0);
            let layer_id=page.layers[layer].id.clone();let locked=Some(attr(source,"Locked")==Some("true"));let visible=Some(attr(source,"Visible")!=Some("false"));
            let frame=if let Some(link_id)=image_link{Frame::Image{id:id.clone(),layer_id,bounds:b,link_id,locked,visible}}else if local(source)=="TextFrame" {
                let story_id=attr(source,"ParentStory").ok_or("layout.idml.parent-story")?.to_string();if !doc.stories.iter().any(|story|story.id==story_id){return Err("layout.idml.missing-story".into());}
                let(columns,inset,wrap_mode,vertical_align)=text_styles::read_frame_preferences(source)?;Frame::Text{id:id.clone(),layer_id,bounds:b,story_id,thread_next:attr(source,"NextTextFrame").filter(|id|*id!="n").map(str::to_string),columns,inset,wrap_mode,locked,visible,vertical_align}
            }else{
                Frame::Rect{id:id.clone(),layer_id,bounds:b,fill:paint(source,"FillColor",&colors)?,stroke:paint(source,"StrokeColor",&colors)?,locked,visible}
            };
            if let Some(parent)=page.parent_page_id.as_ref().and_then(|id|doc.parent_pages.iter().find(|parent|&parent.id==id)){if let Some(source_id)=overrides::recover(page,parent,source,&frame)?{if !recovered_overrides.insert((page.id.clone(),source_id)){return Err("layout.idml.duplicate-override-copy".into());}continue;}}if let Some(group)=group{members.push((first+index,group.clone(),id.clone()));}page.layers[layer].object_ids.push(id);page.frames.push(frame);
        }
        groups::import(&mut doc.pages,first,&labelled,&native,&members,&mut diagnostics);
        guides::import(spread,&mut doc.pages[first..],&origins)?;
        doc.spreads.push(Spread{id:spread_id,name:spread_name(spread,si)?,page_ids});
    }
    for frames in doc.pages.iter().map(|page|&page.frames).chain(doc.parent_pages.iter().map(|page|&page.frames)){for frame in frames {if let Frame::Text{thread_next:Some(next),..}=frame{if !doc.pages.iter().flat_map(|page|&page.frames).chain(doc.parent_pages.iter().flat_map(|page|&page.frames)).any(|frame|frame.id()==next){return Err("layout.idml.missing-thread-frame".into());}}}}
    let thread_map=doc.pages.iter().flat_map(|page|&page.frames).chain(doc.parent_pages.iter().flat_map(|page|&page.frames)).filter_map(|frame|match frame{Frame::Text{id,thread_next,..}=>Some((id.as_str(),thread_next.as_deref())),_=>None}).collect::<BTreeMap<_,_>>();
    for start in thread_map.keys(){let mut visited=HashSet::new();let mut current=Some(*start);while let Some(id)=current{if !visited.insert(id){return Err("layout.idml.thread-cycle".into());}current=thread_map.get(id).copied().flatten();}}
    Ok(InterchangeResult{value:doc,fidelity:"editable-subset",diagnostics})
}
pub(super) fn element(name:&str,attrs:Vec<(&str,String)>,children:Vec<XmlNode>)->XmlNode{XmlNode::Element{name:name.into(),attrs:attrs.into_iter().map(|(name,value)|XmlAttr{name:name.into(),value}).collect(),children}}
fn member(archive:&mut ZipSnapshot,name:&str,node:XmlNode)->Result<(),String>{let doc=XmlDocument{root:Some(node),..XmlDocument::default()};let data=xml_document_to_text_checked(&doc)?.into_bytes();archive.entries.push(ZipEntry{name:name.into(),data,..ZipEntry::default()});Ok(())}
pub(super) fn package(name:&str,node:XmlNode)->XmlNode{element(&format!("idPkg:{name}"),vec![("xmlns:idPkg",NS.into()),("DOMVersion","8.0".into())],vec![node])}
/// 🃏️ Embeds the picture of a card frame into its rectangle.
pub(super) fn attach_card(doc:&LayoutSnapshot,frame:&Frame,drawings:&crate::card_scene::CardDrawings,node:&mut XmlNode)->Result<(),String>{
    let Some((png,width,height,scale))=crate::card_scene::card_picture(doc,frame,drawings)? else{return Ok(())};
    let b=frame.bounds();let id=frame.id();let format="$ID/Portable Network Graphics (PNG)";let ppi=72.0*scale;let size=[f64::from(width)/scale,f64::from(height)/scale];
    let bounds=element("GraphicBounds",vec![("Left","0".into()),("Top","0".into()),("Right",size[0].to_string()),("Bottom",size[1].to_string())],Vec::new());
    let contents=element("Contents",Vec::new(),vec![XmlNode::Text{text:semio_framework_io_base64::base64_standard_encode(&png).into()}]);
    let link=element("Link",vec![("Self",format!("{id}-link")),("LinkResourceURI",format!("file:{id}.png")),("LinkResourceFormat",format.into()),("StoredState","Embedded".into()),("LinkClassID","35906".into()),("LinkClientID","257".into()),("CanEmbed","true".into()),("CanUnembed","true".into())],Vec::new());
    let image=element("Image",vec![("Self",format!("{id}-graphic")),("ImageTypeName",format.into()),("ActualPpi",format!("{ppi} {ppi}")),("EffectivePpi",format!("{} {}",f64::from(width)*72.0/b.width,f64::from(height)*72.0/b.height)),("ItemTransform",format!("{} 0 0 {} 0 0",b.width/size[0],b.height/size[1])),("Visible","true".into())],vec![element("Properties",Vec::new(),vec![contents,bounds]),link]);
    let XmlNode::Element{children,..}=node else{return Err("layout.idml.card-frame".into())};children.push(image);Ok(())
}
pub(super) fn frame_node_at(doc:&LayoutSnapshot,frame:&Frame,x:f64)->Result<XmlNode,String>{let mut node=frame_node(doc,frame)?;let mut transform=matrix(&node)?;transform[4]+=x;if let XmlNode::Element{attrs,..}=&mut node{if let Some(attr)=attrs.iter_mut().find(|attr|attr.name=="ItemTransform"){attr.value=transform.iter().map(f64::to_string).collect::<Vec<_>>().join(" ");}}Ok(node)}
pub(super) fn page_node_at(page:&Page,x:f64)->XmlNode{let mut node=page_node(page);if let XmlNode::Element{attrs,..}=&mut node{if let Some(attr)=attrs.iter_mut().find(|attr|attr.name=="ItemTransform"){attr.value=format!("1 0 0 1 {x} 0");}}node}
pub(super) fn spread_properties(spread:&Spread)->XmlNode{element("Properties",Vec::new(),vec![element("Label",Vec::new(),vec![element("KeyValuePair",vec![("Key","semio:spread-name".into()),("Value",spread.name.clone())],Vec::new())])])}
fn spread_name(node:&XmlNode,index:usize)->Result<String,String>{Ok(nodes(node,"KeyValuePair")?.iter().find(|node|attr(node,"Key")==Some("semio:spread-name")).and_then(|node|attr(node,"Value")).map(str::to_string).unwrap_or_else(||format!("Spread {}",index+1)))}
pub(super) fn validate_spread_page(doc:&LayoutSnapshot,page:&Page)->Result<(),String>{let spread=doc.spreads.iter().find(|spread|spread.id==page.spread_id).ok_or("layout.idml.missing-spread")?;if spread.page_ids.iter().filter(|id|*id==&page.id).count()!=1{return Err("layout.idml.spread-membership".into());}Ok(())}
pub(super) fn page_node(page:&Page)->XmlNode{element("Page",vec![("Self",page.id.clone()),("Name",page.name.clone()),("GeometricBounds",format!("0 0 {} {}",page.height,page.width)),("ItemTransform","1 0 0 1 0 0".into()),("AppliedMaster",page.parent_page_id.clone().unwrap_or_else(||"n".into())),("MasterPageTransform","1 0 0 1 0 0".into()),("OverrideList",page.overrides.iter().map(|item|item.object_id.as_str()).collect::<Vec<_>>().join(" "))],std::iter::once(element("MarginPreference",vec![("Top",page.margins.top.to_string()),("Right",page.margins.right.to_string()),("Bottom",page.margins.bottom.to_string()),("Left",page.margins.left.to_string()),("ColumnCount",page.columns.count.to_string()),("ColumnGutter",page.columns.gutter.to_string())],Vec::new())).chain(group_label(page)).collect())}
/// 🧺️ The groups IDML cannot express as `Group` elements travel as a label of their page.
fn group_label(page:&Page)->Option<XmlNode>{
    let labelled:Vec<_>=page.groups.iter().filter(|group|!expressible(page,&group.id)).cloned().collect();
    (!labelled.is_empty()).then(||element("Properties",Vec::new(),vec![element("Label",Vec::new(),vec![key_value(GROUPS_LABEL,semio_framework_pack_json::to_json_string(&labelled))])]))
}
fn key_value(key:&str,value:String)->XmlNode{element("KeyValuePair",vec![("Key",key.into()),("Value",value)],Vec::new())}
/// 📏️ The paint-order positions of the group's first and last frame and how many frames it holds.
fn span(page:&Page,id:&str)->Option<(usize,usize,usize)>{
    page.frames.iter().enumerate().filter(|(_,frame)|semio_s_artifact_layout_layout_model::groups::holds_frame(&page.groups,id,frame.id())).fold(None,|held,(at,_)|Some(held.map_or((at,at,1),|(first,_,count)|(first,at,count+1))))
}
/// 🧱️ Whether IDML can hold the group as an element: at least two members of one layer that are neighbours in the paint order.
pub(super) fn expressible(page:&Page,id:&str)->bool{
    let Some((first,last,count))=span(page,id) else{return false};
    let units=page.groups.iter().find(|group|group.id==id).map_or(0,|group|group.frame_ids.len())+page.groups.iter().filter(|group|group.parent_id.as_deref()==Some(id)).count();
    units>=2&&last-first+1==count&&page.frames[first..=last].iter().all(|frame|frame.layer_id()==page.frames[first].layer_id())
}
/// 🪆️ The `Group` elements that open before the frame, outermost first, without their members.
pub(super) fn group_openings(page:&Page,at:usize)->Vec<XmlNode>{
    let mut opening:Vec<_>=page.groups.iter().filter(|group|expressible(page,&group.id)).filter_map(|group|span(page,&group.id).filter(|span|span.0==at).map(|span|(span.2,group))).collect();
    opening.sort_by(|a,b|b.0.cmp(&a.0));
    opening.into_iter().map(|(_,group)|element("Group",vec![("Self",format!("{}:{}",page.id,group.id)),("Name",group.name.clone()),("ItemTransform","1 0 0 1 0 0".into())],vec![element("Properties",Vec::new(),vec![element("Label",Vec::new(),vec![key_value(GROUP_ID_LABEL,group.id.clone()),key_value(GROUP_PARENT_LABEL,group.parent_id.clone().unwrap_or_default())])])])).collect()
}
/// 🔚️ How many `Group` elements close after the frame.
pub(super) fn group_closings(page:&Page,at:usize)->usize{
    page.groups.iter().filter(|group|expressible(page,&group.id)&&span(page,&group.id).is_some_and(|span|span.1==at)).count()
}
/// 🧺️ Puts the written frame nodes of a page, in paint order, into their `Group` elements.
fn grouped(page:&Page,nodes:Vec<XmlNode>)->Vec<XmlNode>{
    let mut open:Vec<XmlNode>=Vec::new();let mut items=Vec::new();
    for(at,node)in nodes.into_iter().enumerate(){
        open.extend(group_openings(page,at));
        match open.last_mut(){Some(XmlNode::Element{children,..})=>children.push(node),_=>items.push(node)}
        for _ in 0..group_closings(page,at){
            let Some(closed)=open.pop() else{break};
            match open.last_mut(){Some(XmlNode::Element{children,..})=>children.push(closed),_=>items.push(closed)}
        }
    }
    items
}
pub(super) fn path_geometry(width:f64,height:f64)->XmlNode{
    let points=[[0.0,0.0],[width,0.0],[width,height],[0.0,height]].into_iter().map(|[x,y]|{let p=format!("{x} {y}");element("PathPointType",vec![("Anchor",p.clone()),("LeftDirection",p.clone()),("RightDirection",p)],Vec::new())}).collect();
    element("Properties",Vec::new(),vec![element("PathGeometry",Vec::new(),vec![element("GeometryPathType",vec![("PathOpen","false".into())],vec![element("PathPointArray",Vec::new(),points)])])])
}
pub(crate) fn export(doc:&LayoutSnapshot,control:&mut InterchangeControl<'_>)->Result<InterchangeResult<Vec<u8>>,String>{
    let mut archive=ZipSnapshot::default();let mut mime=ZipEntry{name:"mimetype".into(),data:MIME.as_bytes().to_vec(),..ZipEntry::default()};mime.metadata.compression_method=0;archive.entries.push(mime);
    let mut design=Vec::new();let mut seen_layers=HashSet::new();
    for source in doc.pages.iter().map(|page|&page.layers).chain(doc.parent_pages.iter().map(|page|&page.layers)){for layer in source{if seen_layers.insert(layer.id.as_str()){design.push(element("Layer",vec![("Self",layer.id.clone()),("Name",layer.name.clone()),("Visible",layer.visible.to_string()),("Locked",layer.locked.to_string())],Vec::new()));}}}
    for (index,story) in doc.stories.iter().enumerate(){
        let source=format!("Stories/Story_{index}.xml");design.push(element("idPkg:Story",vec![("src",source.clone())],Vec::new()));
        let mut content=Vec::new();let mut cursor=0;while cursor<story.content.len(){let(end,node)=text_styles::story_fragment(story,cursor)?;content.push(node);cursor=end;}
        let node=element("Story",vec![("Self",story.id.clone())],content);
        member(&mut archive,&source,package("Story",node))?;
    }
    for (index,parent) in doc.parent_pages.iter().enumerate(){let source=format!("MasterSpreads/MasterSpread_{index}.xml");design.push(element("idPkg:MasterSpread",vec![("src",source.clone())],Vec::new()));member(&mut archive,&source,parents::node(doc,parent)?)?;}
    for page in &doc.pages{validate_spread_page(doc,page)?;}
    for(index,spread)in doc.spreads.iter().enumerate(){checkpoint(control,index,doc.spreads.len())?;let source=format!("Spreads/Spread_{index}.xml");design.push(element("idPkg:Spread",vec![("src",source.clone())],Vec::new()));let mut items=vec![spread_properties(spread)];let mut x=0.0;
        for(position,id)in spread.page_ids.iter().enumerate(){let page=doc.pages.iter().find(|page|&page.id==id&&page.spread_id==spread.id).ok_or("layout.idml.spread-membership")?;items.push(page_node_at(page,x));for index in 0..page.overrides.len(){items.push(overrides::node(doc,page,index,x,&Default::default())?);}let mut frames=Vec::with_capacity(page.frames.len());for frame in &page.frames{let mut node=frame_node_at(doc,frame,x)?;if matches!(frame,Frame::Image{..}){assets::attach(doc,frame,&mut node)?;}attach_card(doc,frame,&Default::default(),&mut node)?;frames.push(node);}items.extend(grouped(page,frames));for index in 0..page.guides.len(){items.extend(guides::nodes_for(page,index,x,position)?);}x+=page.width;}
        member(&mut archive,&source,package("Spread",element("Spread",vec![("Self",spread.id.clone()),("PageCount",spread.page_ids.len().to_string())],items)))?;
    }
    let mut paragraphs=vec![element("ParagraphStyle",vec![("Self","ParagraphStyle/$ID/NormalParagraphStyle".into()),("Name","$ID/NormalParagraphStyle".into())],Vec::new())];
    for style in &doc.paragraph_styles{paragraphs.push(text_styles::paragraph_node(style)?);}
    let mut characters=vec![element("CharacterStyle",vec![("Self","CharacterStyle/$ID/[No character style]".into()),("Name","$ID/[No character style]".into())],Vec::new())];
    for style in &doc.character_styles{characters.push(text_styles::character_node(style)?);}
    member(&mut archive,"Resources/Styles.xml",element("idPkg:Styles",vec![("xmlns:idPkg",NS.into()),("DOMVersion","8.0".into())],vec![element("RootParagraphStyleGroup",vec![("Self","root-paragraph".into())],paragraphs),element("RootCharacterStyleGroup",vec![("Self","root-character".into())],characters)]))?;
    let mut graphic=vec![element("Swatch",vec![("Self","Swatch/None".into()),("Name","$ID/None".into())],Vec::new()),element("Color",vec![("Self","Color/Black".into()),("Name","Black".into()),("Model","Process".into()),("Space","RGB".into()),("ColorValue","0 0 0".into())],Vec::new())];
    for frame in doc.pages.iter().flat_map(|page|&page.frames).chain(doc.parent_pages.iter().flat_map(|page|&page.frames)){graphic.extend(frame_colors(frame)?);}
    for style in &doc.character_styles{if let Some(color)=text_styles::character_color(style)?{graphic.push(color);}}
    member(&mut archive,"Resources/Graphic.xml",element("idPkg:Graphic",vec![("xmlns:idPkg",NS.into()),("DOMVersion","8.0".into())],graphic))?;
    design.push(element("idPkg:Graphic",vec![("src","Resources/Graphic.xml".into())],Vec::new()));
    design.push(element("idPkg:Styles",vec![("src","Resources/Styles.xml".into())],Vec::new()));
    member(&mut archive,"designmap.xml",element("Document",vec![("xmlns:idPkg",NS.into()),("DOMVersion","8.0".into()),("Self","d".into()),("Name",doc.name.clone())],design))?;
    member(&mut archive,"META-INF/container.xml",element("container",vec![("version","1.0".into()),("xmlns","urn:oasis:names:tc:opendocument:xmlns:container".into())],vec![element("rootfiles",Vec::new(),vec![element("rootfile",vec![("full-path","designmap.xml".into()),("media-type","text/xml".into())],Vec::new())])]))?;
    let value=semio_s_artifact_stdio_idml::IdmlPackage::from_archive(archive)?.encode()?;
    Ok(InterchangeResult{value,fidelity:"editable-subset",diagnostics:vec![crate::interchange::loss("layout.idml.subset", None)]})
}
