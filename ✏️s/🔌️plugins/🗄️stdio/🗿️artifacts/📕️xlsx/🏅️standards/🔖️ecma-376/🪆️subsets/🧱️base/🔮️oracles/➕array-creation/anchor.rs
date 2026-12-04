//! 🔭 ZIP and quick-xml witness for the physical array-anchor leaf.
use super::*;
use quick_xml::{events::{BytesStart,Event},reader::Reader,XmlVersion};
use semio_s_plugin_stdio_document_test_oracle::ooxml::{read_parts,write_parts};

#[derive(Debug)]
struct Node{start:usize,end:usize,open_end:usize,close_start:usize,name:Option<String>,namespace:Option<String>,attrs:Vec<(String,String)>,children:Vec<Node>,empty:bool,text:bool}
fn local(name:&str)->&str{name.rsplit(':').next().unwrap_or(name)}
fn qualified(parent:&str,local:&str)->String{parent.rsplit_once(':').map_or_else(||local.to_owned(),|(prefix,_)|format!("{prefix}:{local}"))}
fn attrs(start:&BytesStart<'_>)->Result<Vec<(String,String)>,String>{
    start.attributes().map(|attribute|{let a=attribute.map_err(|error|error.to_string())?;Ok((a.key.as_ref().to_owned(),a.normalized_value(XmlVersion::Explicit1_0).map_err(|error|error.to_string())?.to_string()))}).collect()
}
fn element(reader:&mut Reader<&[u8]>,start:BytesStart<'_>,begin:usize,empty:bool,inherited:&[(String,String)])->Result<Node,String>{
    let name=start.name().as_ref().to_owned();let attrs=attrs(&start)?;
    let mut scope=inherited.to_vec();for (key,value) in &attrs{if let Some(prefix)=if key=="xmlns"{Some("")}else{key.strip_prefix("xmlns:")}{scope.retain(|(old,_)|old!=prefix);scope.push((prefix.to_owned(),value.clone()));}}
    let prefix=name.split_once(':').map_or("",|(prefix,_)|prefix);let namespace=scope.iter().rev().find(|(key,_)|key==prefix).map(|(_,value)|value.clone());
    let open_end=reader.buffer_position() as usize;
    if empty{return Ok(Node{start:begin,end:open_end,open_end,close_start:open_end,name:Some(name),namespace,attrs,children:Vec::new(),empty:true,text:false});}
    let mut children:Vec<Node>=Vec::new();
    loop{let at=reader.buffer_position() as usize;let event=reader.read_event().map_err(|error|error.to_string())?;let end=reader.buffer_position() as usize;
        match event{
            Event::End(_)=>return Ok(Node{start:begin,end,open_end,close_start:at,name:Some(name),namespace,attrs,children,empty:false,text:false}),
            Event::Start(child)=>children.push(element(reader,child,at,false,&scope)?),Event::Empty(child)=>children.push(element(reader,child,at,true,&scope)?),
            Event::Text(_)|Event::GeneralRef(_)=>{if let Some(previous)=children.last_mut().filter(|previous|previous.text&&previous.end==at){previous.end=end;}else{children.push(Node{start:at,end,open_end:at,close_start:end,name:None,namespace:None,attrs:Vec::new(),children:Vec::new(),empty:false,text:true});}},
            Event::CData(_)|Event::Comment(_)|Event::PI(_)=>children.push(Node{start:at,end,open_end:at,close_start:end,name:None,namespace:None,attrs:Vec::new(),children:Vec::new(),empty:false,text:false}),
            Event::Eof=>return Err("unclosed worksheet element".into()),_=>return Err("invalid worksheet element event".into()),
        }
    }
}
fn root(text:&str)->Result<Node,String>{let mut reader=Reader::from_str(text);loop{let at=reader.buffer_position() as usize;match reader.read_event().map_err(|error|error.to_string())?{Event::Start(start)=>return element(&mut reader,start,at,false,&[]),Event::Empty(start)=>return element(&mut reader,start,at,true,&[]),Event::Eof=>return Err("worksheet root absent".into()),_=>{}}}}
fn attr<'a>(node:&'a Node,name:&str)->Option<&'a str>{node.attrs.iter().find(|(key,_)|key==name).map(|(_,value)|value.as_str())}
fn is_element(node:&Node,name:&str,namespace:&str)->bool{node.name.as_deref().is_some_and(|value|local(value)==name)&&node.namespace.as_deref()==Some(namespace)}
fn coordinate(text:&str)->Result<(u32,u32),String>{let split=text.find(|ch:char|!ch.is_ascii_alphabetic()).ok_or("invalid cell reference")?;let mut col=0u32;for ch in text[..split].bytes(){col=col.checked_mul(26).and_then(|n|n.checked_add(u32::from(ch.to_ascii_uppercase()-b'A'+1))).ok_or("invalid cell column")?;}let row=text[split..].parse::<u32>().map_err(|_|"invalid cell row")?;if row==0||row>1_048_576||col==0||col>16_384{return Err("cell reference outside worksheet".into());}Ok((row,col-1))}
fn column(mut value:u32)->String{value+=1;let mut result=String::new();while value>0{value-=1;result.insert(0,(b'A'+(value%26) as u8) as char);value/=26;}result}
fn integer(params:&Json,key:&str)->Result<u32,String>{match number(params,key){Some(value) if value>=0.0&&value.fract()==0.0&&value<=u32::MAX as f64=>Ok(value as u32),_=>Err(format!("invalid {key}"))}}
fn index(params:&Json,key:&str)->Result<usize,String>{let value=integer(params,key)?;usize::try_from(value).map_err(|_|format!("invalid {key}"))}
fn bounds(params:&Json)->Result<(u32,u32,u32,u32),String>{let (r1,c1,r2,c2)=(integer(params,"firstRow")?,integer(params,"firstCol")?,integer(params,"lastRow")?,integer(params,"lastCol")?);if r1==0||r2>1_048_576||c2>16_383||r1>r2||c1>c2{return Err("invalid array rectangle".into());}Ok((r1,c1,r2,c2))}
fn ordered_position(parent:&Node,namespace:&str,kind:&str,target:u32,row:u32)->Result<(Option<usize>,usize),String>{
    let mut previous=None;let mut after=0usize;
    for (index,node) in parent.children.iter().enumerate(){if !is_element(node,kind,namespace){continue;}
        let explicit=attr(node,"r");let value=match (kind,explicit){("row",Some(value))=>value.parse::<u32>().map_err(|_|"invalid row reference")?,("c",Some(value))=>{let (cell_row,col)=coordinate(value)?;if cell_row!=row{return Err("cell row changed".into());}col},(_,None)=>previous.map_or(if kind=="row"{1}else{0},|n:u32|n.saturating_add(1)),_=>return Err("invalid position".into())};
        if value>=target{if value==target{return Ok((Some(index),index));}if explicit.is_none()&&value!=target.saturating_add(1){return Err("insertion would move an implicit successor".into());}return Ok((None,index));}
        previous=Some(value);after=index+1;
    }Ok((None,after))
}
fn intersects(a:(u32,u32,u32,u32),b:(u32,u32,u32,u32))->bool{a.0<=b.2&&b.0<=a.2&&a.1<=b.3&&b.1<=a.3}
fn check_merges(node:&Node,namespace:&str,b:(u32,u32,u32,u32))->Result<(),String>{
    if is_element(node,"mergeCell",namespace){let value=attr(node,"ref").ok_or("merged range absent")?;let (first,last)=value.split_once(':').unwrap_or((value,value));let a=coordinate(first)?;let z=coordinate(last)?;if intersects(b,(a.0,a.1,z.0,z.1)){return Err("array rectangle overlaps merged cells".into());}}
    for child in &node.children{check_merges(child,namespace,b)?;}Ok(())
}
fn check_cells(data:&Node,namespace:&str,b:(u32,u32,u32,u32))->Result<(),String>{
    let mut previous_row=None;
    for row in &data.children{if !is_element(row,"row",namespace){continue;}
        let current=match attr(row,"r"){Some(value)=>value.parse::<u32>().map_err(|_|"invalid row reference")?,None=>previous_row.map_or(1,|value:u32|value.saturating_add(1))};
        if current==0||current>1_048_576{return Err("invalid row reference".into());}previous_row=Some(current);let mut previous_col=None;
        for cell in &row.children{if !is_element(cell,"c",namespace){continue;}
            let col=match attr(cell,"r"){Some(value)=>{let (cell_row,col)=coordinate(value)?;if cell_row!=current{return Err("cell row changed".into());}col},None=>previous_col.map_or(0,|value:u32|value.saturating_add(1))};
            if col>16_383{return Err("cell column outside worksheet".into());}previous_col=Some(col);
            if (b.0..=b.2).contains(&current)&&(b.1..=b.3).contains(&col){return Err("array rectangle contains an occupied cell".into());}
        }
    }Ok(())
}
fn insert(xml:&str,parent:&Node,index:usize,fragment:&str)->Result<String,String>{
    if index>parent.children.len(){return Err("anchor insertion index outside parent".into());}
    if parent.empty{if index!=0{return Err("anchor insertion index outside empty parent".into());}let name=parent.name.as_deref().ok_or("anchor parent missing")?;let opening=&xml[parent.start..parent.end];let slash=opening.rfind('/').ok_or("invalid empty element")?;let mut out=String::with_capacity(xml.len()+fragment.len()+name.len()+4);out.push_str(&xml[..parent.start]);out.push_str(&opening[..slash]);out.push('>');out.push_str(fragment);out.push_str("</");out.push_str(name);out.push('>');out.push_str(&xml[parent.end..]);return Ok(out);}
    let at=parent.children.get(index).map_or(parent.close_start,|node|node.start);let mut out=String::with_capacity(xml.len()+fragment.len());out.push_str(&xml[..at]);out.push_str(fragment);out.push_str(&xml[at..]);Ok(out)
}
fn escaped(text:&str)->String{quick_xml::escape::escape(text).into_owned()}
fn anchor_fragment(parent_name:&str,b:(u32,u32,u32,u32),formula:&str)->String{
    let (r1,c1,r2,c2)=b;let cell=format!("{}{r1}",column(c1));let range=if (r1,c1)==(r2,c2){cell.clone()}else{format!("{cell}:{}{r2}",column(c2))};let c=qualified(parent_name,"c");let f=qualified(&c,"f");format!("<{c} r=\"{cell}\"><{f} t=\"array\" ref=\"{range}\">{}</{f}></{c}>",escaped(formula))
}
pub(super) fn worksheet(xml:&str,params:&Json)->Result<String,String>{
    let address=params.get("worksheet").ok_or("array anchor needs worksheet")?;let namespace=address.str("namespaceUri");let path=address.array("nodePath");let document=root(xml)?;let mut data=&document;
    for step in path{let Json::Number(value)=step else{return Err("invalid worksheet path".into())};if value<0.0||value.fract()!=0.0{return Err("invalid worksheet path".into());}data=data.children.get(value as usize).ok_or("worksheet path missing")?;}
    if !is_element(&data,"sheetData",&namespace){return Err("worksheet sheetData changed".into());}
    let b=bounds(params)?;let child=index(params,"childIndex")?;let row_index=match params.get("rowIndex"){None|Some(Json::Null)=>None,Some(Json::Number(value)) if *value>=0.0&&value.fract()==0.0=>Some(*value as usize),_=>return Err("invalid row index".into())};
    match params.get("formula"){
        Some(Json::String(formula))=>{
            if formula.trim().is_empty(){return Err("invalid array formula".into());}
            check_merges(&document,&namespace,b)?;check_cells(data,&namespace,b)?;
            let (existing,row_site)=ordered_position(data,&namespace,"row",b.0,b.0)?;
            if let Some(row_index)=row_index{
                if existing!=Some(row_index){return Err("array anchor insertion row changed".into());}let row=data.children.get(row_index).ok_or("array anchor row absent")?;
                let (occupied,site)=ordered_position(row,&namespace,"c",b.1,b.0)?;if occupied.is_some()||site!=child{return Err("array anchor insertion site changed".into());}
                insert(xml,row,child,&anchor_fragment(row.name.as_deref().ok_or("row name absent")?,b,formula))
            }else{
                if existing.is_some()||row_site!=child{return Err("array anchor insertion site changed".into());}
                let row=qualified(data.name.as_deref().ok_or("sheetData name absent")?,"row");let fragment=format!("<{row} r=\"{}\">{}</{row}>",b.0,anchor_fragment(&row,b,formula));insert(xml,data,child,&fragment)
            }
        },
        None|Some(Json::Null)=>{
            let (found,_)=ordered_position(data,&namespace,"row",b.0,b.0)?;
            if found!=Some(row_index.unwrap_or(child)){return Err("array anchor row changed".into());}
            let (row,remove)=if let Some(row_index)=row_index{let row=data.children.get(row_index).ok_or("array anchor row absent")?;(row,row.children.get(child).ok_or("array anchor cell absent")?)}else{let row=data.children.get(child).ok_or("array anchor row absent")?;if row.attrs.as_slice()!=[("r".into(),b.0.to_string())]||row.children.len()!=1||row.name.as_deref()!=Some(qualified(data.name.as_deref().ok_or("sheetData name absent")?,"row").as_str()){return Err("array anchor row has changes".into());}(row,row)};
            if !is_element(row,"row",&namespace){return Err("array anchor row changed".into());}
            let cell=if row_index.is_some(){remove}else{&row.children[0]};let cell_ref=format!("{}{}",column(b.1),b.0);let range=if (b.0,b.1)==(b.2,b.3){cell_ref.clone()}else{format!("{cell_ref}:{}{}",column(b.3),b.2)};
            if !is_element(cell,"c",&namespace)||cell.name.as_deref()!=Some(qualified(row.name.as_deref().ok_or("row name absent")?,"c").as_str())||cell.attrs.as_slice()!=[("r".into(),cell_ref)]||cell.children.len()!=1{return Err("array anchor cell changed".into());}
            let formula=&cell.children[0];if !is_element(formula,"f",&namespace)||formula.name.as_deref()!=Some(qualified(cell.name.as_deref().ok_or("cell name absent")?,"f").as_str())||formula.attrs.as_slice()!=[("t".into(),"array".into()),("ref".into(),range)]||formula.children.len()!=1||!formula.children[0].text{return Err("array anchor formula changed".into());}
            let mut out=String::with_capacity(xml.len()-(remove.end-remove.start));out.push_str(&xml[..remove.start]);out.push_str(&xml[remove.end..]);Ok(out)
        },
        _=>Err("invalid array formula".into()),
    }
}
/// 🪡 Applies only the addressed physical XML anchor; no other OPC part is rebuilt.
pub fn apply(input:&[u8],params:&Json)->Result<Vec<u8>,String>{
    let address=params.get("worksheet").ok_or("array anchor needs worksheet")?;let path=address.str("partPath");let b=bounds(params)?;
    let revision=params.str("resultRevision");if revision.len()!=16||!revision.bytes().all(|byte|byte.is_ascii_digit()||(b'a'..=b'f').contains(&byte)){return Err("invalid array anchor result revision".into());}
    let vacancy=Json::Object(vec![("worksheet".into(),address.clone()),("row".into(),Json::Number(b.0 as f64)),("column".into(),Json::Number(b.1 as f64))]);
    cell_address::addressed_vacancy(input,&vacancy)?;
    let groups=cell_address::array_groups(input,&path)?;
    if params.get("formula").is_some_and(|value|matches!(value,Json::String(_))){if groups.iter().any(|&(r1,c1,r2,c2)|intersects(b,(r1+1,c1,r2+1,c2))){return Err("array rectangle overlaps an array group".into());}}
    else if !groups.contains(&(b.0-1,b.1,b.2-1,b.3)){return Err("array anchor identity changed".into());}
    let mut parts=read_parts(input)?;let (_,part)=parts.iter_mut().find(|(name,_)|*name==path).ok_or("array anchor part absent")?;
    let text=std::str::from_utf8(part).map_err(|error|error.to_string())?;*part=worksheet(text,params)?.into_bytes();write_parts(&parts)
}
/// ↩️ Restores the original part only after checking the exact independent forward XML.
pub fn undo(original:&[u8],mutated:&[u8],params:&Json)->Result<Vec<u8>,String>{
    let path=params.get("worksheet").ok_or("array anchor needs worksheet")?.str("partPath");let expected=read_parts(&apply(original,params)?)?;let before=read_parts(original)?;let mut after=read_parts(mutated)?;
    let expected_part=&expected.iter().find(|(name,_)|*name==path).ok_or("expected worksheet absent")?.1;let original_part=&before.iter().find(|(name,_)|*name==path).ok_or("original worksheet absent")?.1;
    let part=&mut after.iter_mut().find(|(name,_)|*name==path).ok_or("mutated worksheet absent")?.1;if part!=expected_part{return Err("array anchor changed before undo".into());}*part=original_part.clone();write_parts(&after)
}
