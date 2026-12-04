//! 📜️ Projects canonical C and C++ public header tokens.

const OPERATORS:&[&str]=&["<<=",">>=","...","->*","<=>","::","->","++","--","<<",">>","<=",">=","==","!=","&&","||","+=","-=","*=","/=","%=","&=","|=","^=","##",".*"];

fn literal_length(text:&str)->Option<usize>{
    let prefix=["u8","u","U","L",""].into_iter().find(|prefix|{
        text.strip_prefix(prefix).is_some_and(|rest|rest.starts_with(['"','\''])||rest.starts_with("R\""))
    })?;
    let rest=&text[prefix.len()..];
    if let Some(raw)=rest.strip_prefix("R\""){
        let open=raw.find('(')?;
        let tail=format!("){}\"",&raw[..open]);
        return raw[open..].find(&tail).map(|close|prefix.len()+2+open+close+tail.len());
    }
    let quote=rest.as_bytes()[0] as char;
    let mut escaped=false;
    for (index,ch) in rest.char_indices().skip(1){
        if !escaped&&(ch==quote||ch=='\n'){return Some(prefix.len()+index+ch.len_utf8());}
        escaped=!escaped&&ch=='\\';
    }
    Some(text.len())
}

fn word_length(text:&str)->usize{
    let word=|byte:u8|byte.is_ascii_alphanumeric()||byte==b'_'||byte==b'$';
    let bytes=text.as_bytes();
    let first=bytes[0];
    if first.is_ascii_alphabetic()||first==b'_'||first==b'$'{
        return bytes.iter().take(256).take_while(|byte|word(**byte)).count();
    }
    if first.is_ascii_digit()||first==b'.'&&bytes.get(1).is_some_and(u8::is_ascii_digit){
        return bytes.iter().take(256).take_while(|byte|word(**byte)&&**byte!=b'$'||**byte==b'.').count();
    }
    0
}

fn flush(line:&mut Vec<String>,output:&mut String){
    if line.is_empty(){return;}
    if !output.is_empty(){output.push('\n');}
    let joined=line.join(" ");
    if let Some(text)=joined.strip_prefix("# "){output.push('#');output.push_str(text);}else{output.push_str(&joined);}
    line.clear();
}

pub(super) fn normalize(source:&str,cancelled:&dyn Fn()->bool)->Result<String,i32>{
    let mut output=String::new();
    let mut line=Vec::<String>::new();
    let mut cursor=0;
    let mut next_check=0;
    let mut tokens=0;
    let maximum=super::limits("maximumTokenCount");
    while cursor<source.len(){
        if cursor>=next_check{if cancelled(){return Err(super::CANCELLED);}next_check=cursor+4096;}
        let text=&source[cursor..];
        let ch=text.chars().next().unwrap();
        if ch=='\n'{flush(&mut line,&mut output);cursor+=1;continue;}
        if matches!(ch,' '|'\t'|'\r'|'\x0c'|'\x0b'){cursor+=1;continue;}
        if text.starts_with("\\\n"){cursor+=2;continue;}
        if text.starts_with("//"){
            let end=text.as_bytes().iter().enumerate().find(|(i,byte)|**byte==b'\n'&&text.as_bytes()[i-1]!=b'\\');
            cursor+=end.map_or(text.len(),|(i,_)|i);continue;
        }
        if let Some(comment)=text.strip_prefix("/*"){cursor+=comment.find("*/").map_or(text.len(),|size|size+4);continue;}
        tokens+=1;
        if tokens>maximum{return Err(super::ACTION_UNSUPPORTED);}
        if ch=='<'&&line.len()==2&&line[0]=="#"&&matches!(line[1].as_str(),"include"|"import"){
            if let Some(end)=text.find('>').filter(|end|text.find('\n').is_none_or(|newline|*end<newline)){
                line.push(text[..=end].to_owned());cursor+=end+1;continue;
            }
        }
        if ch=='('&&line.len()==3&&line[0]=="#"&&line[1]=="define"
            &&source.as_bytes().get(cursor.wrapping_sub(1)).is_some_and(|byte|byte.is_ascii_alphabetic()||*byte==b'_'){
            line[2].push('(');cursor+=1;continue;
        }
        let word=word_length(text);
        let size=literal_length(text).unwrap_or_else(||if word!=0{word}else{
            OPERATORS.iter().find(|operator|text.starts_with(**operator)).map_or(ch.len_utf8(),|operator|operator.len())
        });
        line.push(text[..size].to_owned());cursor+=size;
    }
    flush(&mut line,&mut output);
    Ok(output)
}

#[test]
fn shared_header_surfaces(){
    let vectors:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
    for row in vectors["surfaces"].as_array().unwrap(){
        assert_eq!(normalize(row["source"].as_str().unwrap(),&||false),Ok(row["normalized"].as_str().unwrap().into()));
    }
    assert_eq!(normalize("header",&||true),Err(super::CANCELLED));
}
