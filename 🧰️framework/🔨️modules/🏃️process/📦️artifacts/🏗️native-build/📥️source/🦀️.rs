//! 📥️ Measures cfg-selected authored inputs without compiling the crate. Compiler dep-info qualifies generated inputs separately.

use super::rust_syntax::{generation,paths::relative_join as join,tokens as syntax};
use std::{collections::{HashMap,HashSet},rc::Rc};
use syntax::{Kind,Token,string_value,token_pairs,tokens};

#[path="🎛️cfg/🦀️.rs"]
mod cfg;

#[derive(Clone,Copy)]
enum Base { File, Manifest, Generated }

fn directory(path:&str)->&str {path.rsplit_once('/').map_or(".",|(directory,_)|directory)}

fn path(base:&str,part:&str)->Option<String>{
    if part.starts_with(['/', '\\'])||part.contains(['\\', ':','\0']){return None;}
    let path=join(base,part);
    (!matches!(path.as_str(),"."|"..")&&!path.starts_with("../")).then_some(path)
}

struct Mount {path:String,base:String}
struct Reference {path:String,manifest_relative:bool,embedded:bool}
struct Selected {lines:usize,mounts:Vec<Mount>,references:Vec<Reference>}

fn symbol(text:&str)->&str {text.strip_prefix("r#").unwrap_or(text)}

fn include_arg(tokens:&[Token<'_>],pairs:&[Option<usize>],from:usize,to:usize,depth:usize)->Option<(Base,String)>{
    if depth>64{return None;}
    if from+1==to {return Some((Base::File,string_value(tokens.get(from)?)?));}
    let name=symbol(cfg::token(tokens,from));
    if cfg::token(tokens,from+1)!="!"||pairs.get(from+2).copied().flatten()?.checked_add(1)?!=to{return None;}
    if name=="env"&&to==from+5{
        let base=match string_value(&tokens[from+3]).as_deref(){
            Some("CARGO_MANIFEST_DIR")=>Base::Manifest,
            Some("OUT_DIR")=>Base::Generated,
            _=>return None,
        };
        return Some((base,String::new()));
    }
    if name!="concat"{return None;}
    let parts=cfg::ranges(tokens,pairs,from+3,to-1);
    if parts.is_empty(){return None;}
    let mut result=String::new();let mut base=Base::File;
    for (index,(start,end)) in parts.into_iter().enumerate(){
        let (part,path)=include_arg(tokens,pairs,start,end,depth+1)?;
        match part {
            Base::File=>{},
            _ if index==0=>base=part,
            _=>return None,
        }
        result.push_str(&path);
    }
    Some((base,result))
}

fn references(source:&str,tokens:&[Token<'_>],pairs:&[Option<usize>],port:&Reader<'_>)->Option<Vec<Reference>>{
    if !source.contains("include"){return Some(Vec::new());}
    let generated=if source.contains("quote"){generation::inspect_rust_generated_token_outputs(source).ok()?}else{Vec::new()};
    let templates:Vec<_>=tokens.iter().enumerate().filter_map(|(at,token)|{
        if token.text!="macro_rules"||cfg::token(tokens,at+1)!="!"{return None;}
        let close=pairs.get(at+3).copied().flatten()?;
        Some((at+3,close,symbol(cfg::token(tokens,at+2))))
    }).collect();
    let mut result=Vec::new();
    for (at,value) in tokens.iter().enumerate(){
        if at%1024==0&&(port.cancelled)(){return None;}
        let name=symbol(value.text);
        if !matches!(name,"include"|"include_str"|"include_bytes")||cfg::token(tokens,at+1)!="!"{continue;}
        if generated.iter().any(|output|output.start<=value.start&&value.end<=output.end){continue;}
        if name!="include"&&templates.iter().any(|&(first,last,name)|first<at&&at<last
            &&tokens.iter().enumerate().skip(last+1).any(|(at,value)|symbol(value.text)==name&&cfg::token(tokens,at+1)=="!")){return None;}
        if tokens.iter().enumerate().take(at).any(|(open,token)|token.text=="["&&pairs[open].is_some_and(|close|close>at)
            &&(cfg::token(tokens,open.wrapping_sub(1))=="#"||cfg::token(tokens,open.wrapping_sub(1))=="!"&&cfg::token(tokens,open.wrapping_sub(2))=="#")
            &&cfg::token(tokens,open+1)!="doc"){return None;}
        let close=pairs.get(at+2).copied().flatten()?;
        let (base,path)=include_arg(tokens,pairs,at+3,close-usize::from(cfg::token(tokens,close-1)==","),0)?;
        let manifest_relative=matches!(base,Base::Manifest);
        let path=match base{
            Base::File=>path,
            Base::Manifest=>path.strip_prefix('/')?.to_owned(),
            Base::Generated if port.defer_compiler_generated=>{
                let relative=path.strip_prefix('/')?;
                if relative.len()>255||!relative.split('/').all(|segment|{
                    !matches!(segment,""|"."|"..")&&segment.bytes().all(|byte|byte.is_ascii_alphanumeric()||matches!(byte,b'.'|b'_'|b'-'))
                }){return None;}
                continue;
            }
            Base::Generated=>return None,
        };
        if path.is_empty(){return None;}
        result.push(Reference{path,manifest_relative,embedded:name!="include"});
    }
    Some(result)
}

fn mounts(tokens:&[Token<'_>],pairs:&[Option<usize>],cancelled:&dyn Fn()->bool)->Option<Vec<Mount>>{
    let mut result=Vec::new();
    let mut scopes=vec![(0,tokens.len(),String::new(),true)];
    while let Some((mut index,end,base,file_scope))=scopes.pop(){
        while index<end {
            if cancelled(){return None;}
            if cfg::token(tokens,index)=="#"&&cfg::token(tokens,index+1)=="!"&&cfg::token(tokens,index+2)=="["{
                index=pairs[index+2]?+1;continue;
            }
            let (next,attrs)=cfg::attrs(tokens,pairs,index);
            let at=cfg::visible(tokens,pairs,next);
            if cfg::token(tokens,at)=="mod"&&tokens.get(at+1).is_some_and(|token|token.kind==Kind::Identifier){
                let name=tokens[at+1].text.strip_prefix("r#").unwrap_or(tokens[at+1].text);
                let mut explicit=None;
                for (from,to) in attrs {
                    if cfg::token(tokens,from)!="path"{continue;}
                    if explicit.is_some()||to!=from+3||cfg::token(tokens,from+1)!="="{return None;}
                    explicit=Some(string_value(&tokens[from+2])?);
                }
                let boundary=at+2;
                match cfg::token(tokens,boundary){
                    "{"=>{
                        let close=pairs[boundary]?;
                        scopes.push((boundary+1,close,join(&base,explicit.as_deref().unwrap_or(name)),false));
                        index=close+1;continue;
                    }
                    ";"=>{
                        let mode=if file_scope{"f"}else{"m"};
                        let name=if let Some(part)=explicit{format!("{mode}:{part}")}else{format!("d:{name}")};
                        result.push(Mount{path:name,base:base.clone()});
                        index=boundary+1;continue;
                    }
                    _=>{}
                }
            }
            index=at;
            while index<end&&!matches!(tokens[index].text,";"|"{"){index=pairs[index].filter(|&close|close>index).unwrap_or(index)+1;}
            if index<end{index=pairs[index].unwrap_or(index)+1;}
        }
    }
    Some(result)
}

pub(super) struct Reader<'a> {
    pub read:&'a dyn Fn(&str)->Option<Vec<u8>>,
    pub cancelled:&'a dyn Fn()->bool,
    pub manifest:&'a str,
    pub maximum_files:usize,
    pub maximum_bytes:u64,
    pub defer_compiler_generated:bool,
}

/// 📄️ One file of a closure: its active lines (0 for embedded data), its physical bytes and whether it is data reached by `include_str!`/`include_bytes!` rather than authored source.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct Row {pub lines:usize,pub bytes:usize,pub embedded:bool}

struct Walk<'a,'b>{
    port:&'a Reader<'b>, cfg:&'a [&'a str],
    seen:HashSet<(String,String,bool)>, files:HashMap<String,Row>,
    byte_count:u64, cache:HashMap<String,Option<Rc<Vec<u8>>>>, cached:usize,
}
impl Walk<'_,'_>{
    fn read(&mut self,path:&str)->Option<Rc<Vec<u8>>>{
        if let Some(already)=self.cache.get(path){return already.clone();}
        if (self.port.cancelled)(){return None;}
        let data=(self.port.read)(path).map(Rc::new);
        let bytes=data.as_ref().map_or(0,|data|data.len());
        let retained=self.cached+bytes+path.len();
        if retained<=16*1024*1024 {self.cached=retained;self.cache.insert(path.to_owned(),data.clone());}
        data
    }

    fn visit(&mut self,file:String,base:String,embedded:bool,depth:usize)->Option<()>{
        if (self.port.cancelled)()||depth>128{return None;}
        if !self.seen.insert((file.clone(),base.clone(),embedded)){return Some(());}
        if self.seen.len()>self.port.maximum_files{return None;}
        let bytes=self.read(&file)?;
        self.byte_count=self.byte_count.checked_add(bytes.len() as u64)?;
        if self.byte_count>self.port.maximum_bytes{return None;}
        if embedded {self.files.entry(file).or_insert(Row{lines:0,bytes:bytes.len(),embedded:true});return Some(());}
        let selected={
            let text=String::from_utf8_lossy(&bytes);
            let selected=cfg::select(text.strip_prefix('\u{feff}').unwrap_or(&text),self.cfg,self.port.cancelled)?;
            let tokens=tokens(&selected);let pairs=token_pairs(&tokens);
            if tokens.iter().zip(&pairs).any(|(token,pair)|matches!(token.text,"("|")"|"["|"]"|"{"|"}")&&pair.is_none()){return None;}
            let lines=if selected.trim().is_empty(){0}else{selected.bytes().filter(|&byte|byte==b'\n').count()+1};
            Selected{lines,mounts:mounts(&tokens,&pairs,self.port.cancelled)?,references:references(&selected,&tokens,&pairs,self.port)?}
        };
        let size=bytes.len();
        drop(bytes);
        self.files.insert(file.clone(),Row{lines:selected.lines,bytes:size,embedded:false});
        for reference in selected.references{
            let parent=if reference.manifest_relative{self.port.manifest}else{directory(&file)};
            let child=path(parent,&reference.path)?;
            let child_base=directory(&child).to_owned();
            self.visit(child,child_base,reference.embedded,depth+1)?;
        }
        for mount in selected.mounts{
            let (_,name)=mount.path.split_once(':')?;
            let inline=join(&base,&mount.base);
            let (child,child_base)=match mount.path.as_bytes()[0]{
                b'd'=>{
                    let flat=path(&inline,&format!("{name}.rs"))?;
                    let nested=path(&inline,&format!("{name}/mod.rs"))?;
                    match (self.read(&flat).is_some(),self.read(&nested).is_some()){
                        (true,false)=>(flat,join(&inline,name)),(false,true)=>(nested,join(&inline,name)),_=>return None,
                    }
                }
                mode=>{
                    let child=path(if mode==b'f'{directory(&file)}else{&inline},name)?;
                    let child_base=directory(&child).to_owned();
                    (child,child_base)
                }
            };
            self.visit(child,child_base,false,depth+1)?;
        }
        Some(())
    }
}

/// 📏️ Reads the authored closure for one compilation entry and cfg snapshot.
pub(super) fn measure(file:&str,known:&[&str],port:&Reader<'_>)->Option<HashMap<String,Row>>{
    let mut walk=Walk{port,cfg:known,seen:HashSet::new(),files:HashMap::new(),byte_count:0,cache:HashMap::new(),cached:0};
    walk.visit(file.to_owned(),directory(file).to_owned(),false,0)?;
    Some(walk.files)
}
