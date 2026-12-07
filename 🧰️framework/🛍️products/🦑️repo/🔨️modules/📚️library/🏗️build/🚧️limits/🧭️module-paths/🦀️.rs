//! 🧭️ Reads the `#[path]` mounts of Rust sources and names those whose file exists at no candidate path, without a compiler.

use crate::{self as inventory,policy,rust_source::{close,token},rust_syntax::{paths::relative_join as join,tokens::{Kind,string_value,tokens}}};
use serde_json::Value;
use std::{collections::{BTreeSet,HashMap},path::Path};

struct Mount {module:String,path:String,line:usize,inline:Vec<String>}

fn parent(path:&str)->&str {path.rsplit_once('/').map_or(".",|(parent,_)|parent)}

fn mentions(source:&str)->bool {
    source.match_indices('#').any(|(at,_)|{
        let rest=source[at+1..].trim_start();
        rest.strip_prefix('[').map(str::trim_start).and_then(|rest|rest.strip_prefix("path"))
            .is_some_and(|rest|!rest.starts_with(|value:char|value.is_alphanumeric()||value=='_'))
    })
}

fn mounts(source:&str)->Vec<Mount> {
    let list=tokens(source);
    let mut found=Vec::new();
    let mut stack:Vec<(usize,String)>=Vec::new();
    let mut at=0;
    while at<list.len(){
        while stack.last().is_some_and(|(end,_)|*end<at){stack.pop();}
        let mut path:Option<String>=None;
        let mut line=0;
        if token(&list,at)=="#"&&token(&list,at+1)=="["{
            while token(&list,at)=="#"&&token(&list,at+1)=="["{
                let end=close(&list,at+1);
                if token(&list,at+2)=="path"&&token(&list,at+3)=="="&&end==at+5&&list[at+4].kind==Kind::String{
                    path=string_value(&list[at+4]);line=list[at+4].line;
                }
                at=end+1;
            }
            let mut head=at;
            if token(&list,head)=="pub"{head=if token(&list,head+1)=="("{close(&list,head+1)+1}else{head+1};}
            if token(&list,head)!="mod"{continue;}
            at=head;
        }else if token(&list,at)!="mod"||at>0&&token(&list,at-1)=="::"{at+=1;continue;}
        let Some(name)=list.get(at+1).filter(|value|value.kind==Kind::Identifier)else{at+=1;continue;};
        match token(&list,at+2){
            ";"=>{
                if let Some(path)=path{found.push(Mount{module:name.text.to_owned(),path,line,inline:stack.iter().map(|(_,part)|part.clone()).collect()});}
                at+=3;
            }
            "{"=>{stack.push((close(&list,at+2),path.unwrap_or_else(||name.text.to_owned())));at+=3;}
            _=>at+=1,
        }
    }
    found
}

fn candidates(file:&str,mount:&Mount)->Option<Vec<String>> {
    if mount.path.starts_with(['/','\\'])||mount.path.contains(['\\',':','\0']){return None;}
    let directory=parent(file);
    let name=file.rsplit('/').next().unwrap_or(file);
    let stem=name.strip_suffix(".rs").unwrap_or(name);
    let inline=|base:&str|mount.inline.iter().fold(base.to_owned(),|path,part|join(&path,part));
    let bases=if mount.inline.is_empty(){vec![directory.to_owned()]}else{vec![inline(directory),inline(&join(directory,stem))]};
    let mut found:Vec<String>=Vec::new();
    for base in bases {
        let path=join(&base,&mount.path);
        if !found.contains(&path){found.push(path);}
    }
    (!found.iter().any(|path|path=="."||path==".."||path.starts_with("../"))).then_some(found)
}

fn packaged(root:&Path,directory:&str)->bool {
    let maximum=policy()["limits"]["maximumFileBytes"].as_u64().unwrap_or_default();
    policy()["crate"]["manifestFolders"].as_array().into_iter().flatten().any(|folder|{
        let base=folder.as_array().into_iter().flatten().filter_map(Value::as_str).fold(directory.to_owned(),|path,part|join(&path,part));
        let manifest=join(&base,policy()["lock"]["manifest"].as_str().unwrap_or_default());
        inventory::read_file(root,&manifest,maximum).is_some_and(|bytes|String::from_utf8_lossy(&bytes).lines().any(|line|line.starts_with("[package]")))
    })
}

fn owner(root:&Path,directory:&str,memo:&mut HashMap<String,Option<String>>)->Option<String> {
    if let Some(known)=memo.get(directory){return known.clone();}
    let found=if packaged(root,directory){Some(directory.to_owned())}else if matches!(directory,"."|""){None}else{owner(root,parent(directory),memo)};
    memo.insert(directory.to_owned(),found.clone());
    found
}

/// 🧭️ The Rust files to read for mount paths: the admitted ones plus every Rust file of the crate that owns one, because a moved file breaks the mounts of files nobody wrote.
pub fn scope(root:&Path,files:&[String],cancelled:&dyn Fn()->bool)->Vec<String> {
    let mut scan:BTreeSet<String>=files.iter().filter(|file|file.ends_with(".rs")).cloned().collect();
    let mut memo=HashMap::new();
    let owners:BTreeSet<String>=scan.iter().filter_map(|file|owner(root,parent(file),&mut memo)).filter(|one|one!=".").collect();
    let maximum=policy()["consistency"]["maximumFiles"].as_u64().unwrap_or_default() as usize;
    let listed=policy()["limits"]["maximumFiles"].as_u64().unwrap_or_default() as usize;
    for directory in owners {
        if cancelled(){break;}
        let Ok(found)=inventory::collect(root,&[directory.as_str()],listed,cancelled)else{continue};
        for file in found.files {
            if scan.len()>=maximum{return scan.into_iter().collect();}
            if file.ends_with(".rs"){scan.insert(file);}
        }
    }
    scan.into_iter().collect()
}

/// 🧾️ Identifies a missing Rust module mount and its audited candidate paths.
pub struct MissingMount {
    pub file: String,
    pub path: String,
    pub line: usize,
    pub module: String,
    pub candidates: String,
}

/// 🔬️ Names every `#[path]` mount of the given Rust files whose file exists at none of its candidates.
pub fn check(root:&Path,files:&[String],cancelled:&dyn Fn()->bool)->Option<Vec<MissingMount>> {
    let maximum=policy()["limits"]["maximumFileBytes"].as_u64()?;
    let mut rows=Vec::new();
    for file in files {
        if cancelled(){return None;}
        let Some(bytes)=inventory::read_file(root,file,maximum)else{continue};
        let source=String::from_utf8_lossy(&bytes);
        if !mentions(&source){continue;}
        for mount in mounts(&source){
            let Some(found)=candidates(file,&mount)else{continue};
            if found.iter().any(|path|root.join(path).is_file()){continue;}
            rows.push(MissingMount { file: file.clone(), path: mount.path, line: mount.line,
                module: mount.module, candidates: found.join(" | ") });
        }
    }
    Some(rows)
}
