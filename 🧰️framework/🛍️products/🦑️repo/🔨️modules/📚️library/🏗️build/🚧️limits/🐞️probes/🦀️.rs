//! 🐞️ Checks Rust diagnostic macros against the owned binary and test exemptions.

use super::{cargo_locks,inventory,policy,rust_source::{close,token,visible},rust_syntax::tokens::{self,Kind,Token}};
use std::{collections::HashMap,path::Path};

pub(super) fn whitespace(value:char)->bool {
    matches!(value,'\u{0009}'..='\u{000d}'|'\u{0020}'|'\u{00a0}'|'\u{1680}'|'\u{2000}'..='\u{200a}'|'\u{2028}'|'\u{2029}'|'\u{202f}'|'\u{205f}'|'\u{3000}'|'\u{feff}')
}
fn words(key:&str)->impl Iterator<Item=&str> {policy()["probes"][key].as_array().into_iter().flatten().filter_map(serde_json::Value::as_str)}

fn test_spans(tokens:&[Token<'_>])->Vec<(usize,usize)> {
    let mut spans=Vec::new();
    for (index,one) in tokens.iter().enumerate(){
        if one.text!="#"||token(tokens,index+1)!="["{continue;}
        let end=close(tokens,index+1);
        if end<index+2{continue;}
        let name=tokens[index+2..end].iter().map(|one|one.text).collect::<String>();
        if !words("testAttributes").any(|attribute|attribute==name){continue;}
        let mut stop=visible(tokens,end+1);
        while stop<tokens.len(){
            match token(tokens,stop){
                "{"=>{stop=close(tokens,stop);break;},";"=>break,
                "("|"["=>stop=close(tokens,stop)+1,_=>stop+=1,
            }
        }
        spans.push((end+1,stop));
    }
    spans
}

fn plain_main(text:&str)->bool {
    text.match_indices("fn").any(|(at,_)|{
        let word=|value:u8|value.is_ascii_alphanumeric()||value==b'_';
        if at>0&&word(text.as_bytes()[at-1]){return false;}
        let rest=&text[at+2..];
        let cleaned=rest.trim_start_matches(whitespace);
        if rest.len()==cleaned.len(){return false;}
        cleaned.strip_prefix("main").is_some_and(|rest|rest.trim_start_matches(whitespace).starts_with('('))
    })
}

fn binary(root:&Path,path:&str,source:&str,cache:&mut HashMap<String,bool>)->bool {
    let policy=&policy()["probes"];
    let segments:Vec<_>=path.split('/').collect();
    if words("allowPaths").any(|prefix|path.starts_with(prefix))||segments.last().is_some_and(|&last|policy["buildFile"]==last)
        ||words("binarySegments").any(|word|segments.contains(&word))||plain_main(source){return true;}
    let test=policy["testSegment"].as_str().unwrap();
    if segments.contains(&test)&&!words("supportSegments").any(|word|segments.contains(&word)){return true;}
    let suffix=words("manifest").collect::<Vec<_>>().join("/");
    let maximum=super::policy()["limits"]["maximumFileBytes"].as_u64().unwrap();
    let mut folder=path;
    while let Some((parent,_))=folder.rsplit_once('/'){
        if let Some(&answer)=cache.get(parent){return answer;}
        let path=cargo_locks::join(parent,&suffix);
        if root.join(&path).exists(){
            let answer=inventory::read_file(root,&path,maximum).is_some_and(|bytes|{
                String::from_utf8_lossy(&bytes).lines().any(|line|line.starts_with("[[bin]]")
                    ||line.strip_prefix("role").is_some_and(|line|line.trim_start_matches(whitespace).strip_prefix('=').is_some_and(|line|line.trim_start_matches(whitespace).starts_with("\"tool\""))))
            });
            cache.insert(parent.into(),answer);return answer;
        }
        folder=parent;
    }
    false
}

pub(super) fn macros(root:&Path,path:&str,source:&str,cache:&mut HashMap<String,bool>,emit:&mut dyn FnMut(usize,&str),cancelled:&dyn Fn()->bool)->Option<()> {
    let regular:Vec<_>=words("macros").collect();let always:Vec<_>=words("alwaysMacros").collect();
    if !regular.iter().chain(&always).any(|word|source.contains(word)){return Some(());}
    let tokens=tokens::tokens(source);let tests=test_spans(&tokens);let lines:Vec<_>=source.split('\n').collect();
    let mut load_binary=None;
    let gate=policy()["probes"]["gateLines"].as_u64().unwrap_or_default() as usize;
    for (at,value) in tokens.iter().enumerate(){
        if at%4096==0&&cancelled(){return None;}
        if value.kind!=Kind::Identifier||token(&tokens,at+1)!="!"||!matches!(token(&tokens,at+2),"("|"["|"{"){continue;}
        if !always.contains(&value.text){
            if !regular.contains(&value.text)||tests.iter().any(|&(from,stop)|at>=from&&at<=stop)
                ||lines[value.line.saturating_sub(1+gate)..value.line.min(lines.len())].iter().any(|line|words("gates").any(|marker|line.contains(marker))) {continue;}
            if *load_binary.get_or_insert_with(||binary(root,path,source,cache)){continue;}
        }
        emit(value.line,value.text);
    }
    Some(())
}
