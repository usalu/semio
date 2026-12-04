//! 🧱️ Canonical WIT interface text and exported names for compiler-free actions.

use super::{basename,check,end,keyword,lex,package_name,UNAVAILABLE};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap,HashMap,HashSet};

struct Reference<'a>{package:String,interface:&'a str,imports:Vec<&'a str>}
struct Item<'a>{keyword:&'a str,name:&'a str,text:String,names:Vec<&'a str>,references:Vec<Reference<'a>>}

fn reference<'a>(tokens:&[&'a str])->Option<Reference<'a>> {
    let index=tokens.windows(4).position(|row|package_name(row[0])&&row[1]==":"&&package_name(row[2])&&row[3]=="/")?;
    let package=format!("{}:{}",tokens[index],tokens[index+2]);
    let interface=tokens.get(index+4).copied().unwrap_or_default();
    let mut at=index+5;
    if tokens.get(at).is_some_and(|item|item.starts_with('@')) { at+=1; }
    let mut imports=Vec::new();
    if tokens.get(at..at+2)==Some(&[".","{"]) {
        at+=2;
        while let Some(&token)=tokens.get(at).filter(|token|**token!="}") {
            if token!="," { imports.push(token); }
            at+=if tokens.get(at+1)==Some(&"as") {3} else {1};
        }
    }
    Some(Reference{package,interface,imports})
}

fn items<'a>(tokens:&[&'a str],depth:usize,remaining:&mut usize,cancelled:&dyn Fn()->bool)->Result<Vec<Item<'a>>,i32> {
    if depth==0 { return Err(UNAVAILABLE); }
    let mut items=Vec::new();
    let mut at=0;
    while at<tokens.len() {
        check(cancelled)?;
        let head=keyword(tokens,at,cancelled)?;
        let verb=tokens.get(head).copied().unwrap_or_default();
        let stop=end(tokens,head,verb,cancelled)?;
        let slice=&tokens[at..stop];
        let named=|at:usize|tokens.get(at).copied().unwrap_or_default().trim_start_matches('%');
        let function=tokens.get(head+1..head+3)==Some(&[":","func"]);
        let name=if matches!(verb,"use"|"include"|"package") {""}
            else if function {named(head)}
            else if matches!(verb,"type"|"record"|"variant"|"enum"|"flags"|"resource"|"interface"|"world"|"import"|"export") {
                if head+1<stop {named(head+1)} else {""}
            } else {""};
        let mut names=Vec::new();
        let mut references=Vec::new();
        let text=if matches!(verb,"interface"|"world") {
            if let Some(first)=(head-at..slice.len()).find(|index|slice[*index]=="{") {
                let last=slice.iter().rposition(|token|*token=="}").unwrap_or(0);
                let body=if last>first {&slice[first+1..last]} else {&[]};
                let inner=self::items(body,depth-1,remaining,cancelled)?;
                for item in &inner {
                    if !item.name.is_empty()&&!matches!(item.keyword,"use"|"import"|"export"|"include") { names.push(item.name); }
                }
                let mut ordered=inner.iter().map(|item|item.text.as_str()).collect::<Vec<_>>();
                ordered.sort_unstable();
                let body=ordered.join(" ");
                references=inner.into_iter().flat_map(|item|item.references).collect();
                format!("{} {{ {body} }}",slice[..first].join(" "))
            } else {slice.join(" ")}
        }else{slice.join(" ")};
        if matches!(verb,"use"|"include"|"import"|"export") {
            if let Some(reference)=reference(slice) { references.push(reference); }
        }
        *remaining=remaining.checked_sub(text.len()).ok_or(UNAVAILABLE)?;
        items.push(Item{keyword:verb,name,text,names,references});
        at=stop;
    }
    Ok(items)
}

#[derive(Serialize)]
struct Export<'a>{kind:&'a str,names:Vec<&'a str>}
#[derive(Serialize)]
struct Artifact<'a>{package:Option<&'a str>,items:BTreeMap<&'a str,Export<'a>>}

pub(crate) fn execute(files:&[String],dependencies:&[Value],limits:&Value,cancelled:&dyn Fn()->bool) -> Result<(String,String,String),i32> {
    let number=|key:&str|limits[key].as_u64().unwrap() as usize;
    let mut remaining_tokens=number("maximumTokenCount");
    let mut remaining=number("maximumCanonicalBytes");
    let mut declaration=None;
    let mut items=Vec::new();
    let mut error=None;
    for file in files {
        let lexed=lex(file,cancelled,remaining_tokens)?;
        remaining_tokens-=lexed.tokens.len();
        if error.is_none() { error=lexed.error; }
        let tokens=if lexed.tokens.first()==Some(&"package") {
            let stop=lexed.tokens.iter().position(|token|*token==";").unwrap_or(lexed.tokens.len());
            declaration.get_or_insert_with(||lexed.tokens[1..stop].concat());
            &lexed.tokens[(stop+1).min(lexed.tokens.len())..]
        }else{&lexed.tokens};
        let balance=tokens.iter().fold(0,|depth,&token|match token{"{"=>depth+1,"}"=>depth-1,_=>depth});
        if balance!=0 && error.is_none() { error=Some("unbalanced braces".into()); }
        items.extend(self::items(tokens,number("maximumDepth"),&mut remaining,cancelled)?);
    }
    items.sort_by(|left,right|left.text.cmp(&right.text));
    let own=declaration.as_deref().map(basename);
    let mut artifacts=BTreeMap::new();
    for dependency in dependencies {
        if let Some(package)=dependency["package"].as_str() { artifacts.insert(basename(package),dependency); }
    }
    let mut diagnostics:Vec<_>=error.into_iter().collect();
    let mut diagnostic_bytes=diagnostics.iter().map(String::len).sum::<usize>();
    let mut diagnostic=|line:String|->Result<(),i32>{
        diagnostic_bytes+=line.len()+1;
        if diagnostic_bytes>number("maximumCanonicalBytes"){return Err(UNAVAILABLE);}
        diagnostics.push(line);
        Ok(())
    };
    let mut resolved=HashMap::<(&str,&str),HashSet<&str>>::new();
    let mut exported=BTreeMap::new();
    let mut text=declaration.as_ref().map_or_else(String::new,|name|format!("package {name} ;"));
    for mut item in items {
        check(cancelled)?;
        for reference in item.references {
            if own==Some(reference.package.as_str()) { continue; }
            check(cancelled)?;
            let Some((&package,artifact))=artifacts.get_key_value(reference.package.as_str()) else { continue; };
            let Some((interface,target))=artifact["items"].as_object().unwrap().get_key_value(reference.interface) else {
                diagnostic(format!("{} has no interface or world {}",reference.package,reference.interface))?;
                continue;
            };
            if reference.imports.is_empty(){continue;}
            let provided=resolved.entry((package,interface.as_str())).or_insert_with(||
                target["names"].as_array().unwrap().iter().filter_map(Value::as_str).collect());
            for name in reference.imports {
                check(cancelled)?;
                if !provided.contains(name.trim_start_matches('%')) {
                    diagnostic(format!("{}/{} defines no {name}",reference.package,reference.interface))?;
                }
            }
        }
        if matches!(item.keyword,"interface"|"world")&&!item.name.is_empty() {
            item.names.sort_unstable();
            exported.insert(item.name,Export{kind:item.keyword,names:item.names});
        }
        if !item.text.is_empty() {
            if !text.is_empty() { text.push('\n'); }
            text.push_str(&item.text);
        }
    }
    let artifact=serde_json::to_string(&Artifact{package:declaration.as_deref(),items:exported}).map_err(|_|2)?;
    Ok((text,artifact,diagnostics.join("\n")))
}
