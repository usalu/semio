//! 🧾️ Bounded source admission: size limit and literal DOCTYPE entities, expanded before XML parsing so no parser ever expands them.
use std::collections::BTreeMap;
pub const SOURCE_BYTES:usize=16_777_216;
pub const ENTITIES:usize=64;
pub const ENTITY_BYTES:usize=1_048_576;
pub const ELEMENTS:usize=100_000;
pub const DEPTH:usize=256;
pub const CSS_BYTES:usize=1_048_576;
pub const CSS_RULES:usize=4096;
pub const IMAGE_PIXELS:u64=16_777_216;
/// ⏭️ Skips whitespace, processing instructions and comments before the document type or root.
fn prolog(source:&str)->usize {
    let mut at=0;
    loop {
        let rest=&source[at..];
        let trimmed=rest.trim_start_matches(|ch:char|ch.is_whitespace()||ch=='\u{feff}');
        if trimmed.len()<rest.len(){at+=rest.len()-trimmed.len();continue;}
        let close=if rest.starts_with("<?"){"?>"}else if rest.starts_with("<!--"){"-->"}else{return at;};
        let Some(end)=rest.find(close) else{return at;};at+=end+close.len();
    }
}
/// ✂️ The end of one `<!…>` construct and the range of its internal subset, honouring quotes and comments.
fn declaration(source:&str)->Option<(usize,Option<(usize,usize)>)> {
    let bytes=source.as_bytes();let (mut at,mut open,mut close,mut quote)=(2,None,None,None);
    while at<bytes.len() {
        let byte=bytes[at];
        match quote {
            Some(mark)=>if byte==mark{quote=None;},
            None=>match byte {
                b'"'|b'\''=>quote=Some(byte),
                b'<' if source[at..].starts_with("<!--")=>{at+=source[at..].find("-->")?+3;continue;},
                b'[' if open.is_none()=>open=Some(at+1),
                b']' if open.is_some()=>close=Some(at),
                b'>' if open.is_none()||close.is_some()=>return Some((at+1,open.zip(close))),
                _=>{}
            }
        }
        at+=1;
    }
    None
}
fn name_start(ch:char)->bool {ch.is_ascii_alphabetic()||ch=='_'}
fn name_part(ch:char)->bool {ch.is_ascii_alphanumeric()||matches!(ch,'_'|'.'|'-')}
fn entity(declaration:&str)->Result<(String,String),String> {
    let refused=||"drawing.import.only-literal-svg-entities-are-supported".to_owned();
    let body=declaration.strip_prefix("<!ENTITY").and_then(|body|body.strip_suffix('>')).ok_or_else(refused)?;
    if !body.starts_with(char::is_whitespace){return Err(refused());}
    let body=body.trim();let split=body.find(char::is_whitespace).ok_or_else(refused)?;let (name,value)=(&body[..split],body[split..].trim_start());
    if !name.starts_with(name_start)||!name.chars().all(name_part){return Err(refused());}
    let value=value.strip_prefix('"').and_then(|value|value.strip_suffix('"')).or_else(||value.strip_prefix('\'').and_then(|value|value.strip_suffix('\''))).ok_or_else(refused)?;
    if value.contains(['&','<','%','"']){return Err(refused());}
    Ok((name.into(),value.into()))
}
fn entities(subset:&str)->Result<BTreeMap<String,String>,String> {
    let mut found=BTreeMap::new();let mut at=0;
    while let Some(next)=subset[at..].find('<') {
        at+=next;
        if subset[at..].starts_with("<!--"){let Some(end)=subset[at..].find("-->") else{break;};at+=end+3;continue;}
        let Some((end,_))=subset[at..].get(1..).filter(|_|subset[at..].starts_with("<!")).and_then(|_|declaration(&subset[at..])) else{at+=1;continue;};
        if subset[at..].starts_with("<!ENTITY"){let (name,value)=entity(&subset[at..at+end])?;found.entry(name).or_insert(value);if found.len()>ENTITIES{return Err("drawing.import.svg-declares-too-many-entities".into());}}
        at+=end;
    }
    Ok(found)
}
/// 🛡️ Returns the source without its document type, with its literal entities expanded within bounds.
pub fn admit_svg_source(source:&str)->Result<String,String> {
    if source.len()>SOURCE_BYTES{return Err("drawing.import.svg-source-exceeds-the-size-limit".into());}
    let start=prolog(source);
    if !source[start..].starts_with("<!DOCTYPE"){return Ok(source.into());}
    let (end,subset)=declaration(&source[start..]).ok_or("drawing.import.unclosed-svg-document-type-declaration")?;
    let found=match subset {Some((from,to))=>entities(&source[start+from..start+to])?,None=>BTreeMap::new()};
    let mut result=source[..start].to_owned();let mut rest=&source[start+end..];let mut added=0;
    while let Some(next)=rest.find('&') {
        result.push_str(&rest[..next]);rest=&rest[next..];
        let value=rest.find(';').and_then(|close|found.get(&rest[1..close]).map(|value|(close,value)));
        match value {
            Some((close,value))=>{added+=value.len();if added>ENTITY_BYTES{return Err("drawing.import.svg-entity-expansion-exceeds-the-limit".into());}result.push_str(value);rest=&rest[close+1..];},
            None=>{result.push('&');rest=&rest[1..];}
        }
    }
    result.push_str(rest);Ok(result)
}
