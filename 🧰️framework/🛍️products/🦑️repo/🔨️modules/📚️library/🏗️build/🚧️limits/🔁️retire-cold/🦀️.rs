//! 🔁️ Applies the authored Mutations contract and checks ownership in physical Rust leaves.

use super::{cargo_locks,inventory,policy,rust_source::{self,Aggregate,Leaves},rust_syntax::tokens};
use serde_json::{Value,json};
use std::{collections::{BTreeSet,HashMap,HashSet},fs,path::Path};

fn parent(file:&str)->&str {file.rsplit_once('/').map_or(".",|(parent,_)|parent)}
fn words(value:&Value)->impl Iterator<Item=&str> {value.as_array().into_iter().flatten().filter_map(Value::as_str)}
fn field(value:&Value)->&str {value.as_str().unwrap_or_default()}
fn maximum_file()->u64 {policy()["limits"]["maximumFileBytes"].as_u64().unwrap()}

pub(super) struct Source<'a> {
    root:&'a Path,contract:Option<Value>,visited:HashSet<String>,leaves:HashMap<String,Leaves>,
    pub aggregates:Vec<(String,Aggregate)>,
}

impl<'a> Source<'a> {
    pub(super) fn new(root:&'a Path)->Self {
        let contract=inventory::read_file(root,field(&policy()["derive"]["contract"]),maximum_file())
            .and_then(|bytes|serde_json::from_slice::<Value>(&bytes).ok()).filter(|row|row["version"]==1&&row["hotValues"].is_array());
        Self{root,contract,visited:HashSet::new(),leaves:HashMap::new(),aggregates:Vec::new()}
    }

    pub(super) fn scan(&mut self,path:&str,text:&str,report:&mut dyn FnMut(Value),cancelled:&dyn Fn()->bool)->Option<()> {
        if cancelled(){return None;}
        if !self.visited.insert(path.into()){return Some(());}
        let rules=&policy()["derive"];
        let derive=field(&rules["derive"]);
        if !text.contains(derive){return Some(());}
        let tokens=tokens::tokens(text);
        for aggregate in rust_source::aggregates(&tokens,derive,field(&rules["attribute"])){
            if cancelled(){return None;}
            self.describe(path,&aggregate,report,cancelled)?;
            self.aggregates.push((path.into(),aggregate));
        }
        Some(())
    }

    pub(super) fn ancestors(&mut self,files:&[String],report:&mut dyn FnMut(Value),cancelled:&dyn Fn()->bool)->Option<()> {
        let Some(name)=self.contract.as_ref().and_then(|row|row["aggregateSource"].as_str()).map(str::to_owned)else{return Some(())};
        for file in files.iter().filter(|file|file.ends_with(".rs")){
            let mut directory=parent(file);
            while directory!="."&& !directory.is_empty(){
                if cancelled(){return None;}
                let selected=cargo_locks::join(directory,&name);
                if !self.visited.contains(&selected){
                    if let Some(bytes)=inventory::read_file(self.root,&selected,maximum_file()){
                        self.scan(&selected,&String::from_utf8_lossy(&bytes),report,cancelled)?;
                    }else{self.visited.insert(selected);}
                }
                directory=parent(directory);
            }
        }
        Some(())
    }

    fn describe(&mut self,file:&str,item:&Aggregate,report:&mut dyn FnMut(Value),cancelled:&dyn Fn()->bool)->Option<()> {
        let found=|code:&str,detail:Value|json!({"kind":"derive","code":code,"file":file,"item":item.name,"line":item.line,
            "subject":format!("{file} {}",item.name),"status":"over","detail":detail});
        if item.kind!="enum"{report(found("enum-only",json!({"kind":item.kind})));return Some(());}
        let owns=|name:&str|item.keys.contains(name);
        let missing:Vec<_>=words(&policy()["derive"]["required"]).filter(|key|!owns(key)).collect();
        if !missing.is_empty(){report(found("attribute-missing",json!({"keys":missing.join(", ")})));}
        if owns("reference")!=owns("reference_diff"){
            let present=if owns("reference"){"reference"}else{"reference_diff"};
            report(found("reference-pair",json!({"present":present})));
        }
        if owns("group")&&owns("grouped"){report(found("exclusive",json!({"keys":"group, grouped"})));}
        let clashes:Vec<_>=["retained","retire_cold"].into_iter().filter(|key|owns(key)).collect();
        if owns("grouped")&&!clashes.is_empty(){report(found("grouped-conflict",json!({"keys":clashes.join(", ")})));}
        if let Some(contract)=&self.contract {
            let setting=field(&contract["setting"]);
            if !owns("grouped")&&!owns(setting){
                if !self.leaves.contains_key(file){self.leaves.insert(file.into(),hot_leaves(self.root,file,contract,cancelled)?);}
                let leaves=&self.leaves[file];
                if !leaves.is_empty(){
                    let names=leaves.keys().map(String::as_str).collect::<Vec<_>>().join(", ");
                    let values=leaves.values().flatten().map(String::as_str).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>().join(", ");
                    report(found("retire-cold-missing",json!({"setting":setting,"leaves":names,"values":values})));
                }
            }
        }
        Some(())
    }
}

fn hot_leaves(root:&Path,file:&str,contract:&Value,cancelled:&dyn Fn()->bool)->Option<Leaves>{
    let directory=parent(file);
    let mut pending=vec![directory.to_owned()];
    let excluded:HashSet<_>=words(&contract["excludedSegments"]).chain(words(&policy()["excludedSegments"])).collect();
    let hot:HashSet<_>=words(&contract["hotValues"]).collect();
    let keywords:Vec<_>=words(&policy()["derive"]["typeKeywords"]).collect();
    let maximum=contract["maximumFiles"].as_u64().unwrap_or(0);
    let mut seen=0;
    let mut leaves=Leaves::new();
    while let Some(folder)=pending.pop(){
        if cancelled(){return None;}
        for entry in fs::read_dir(root.join(&folder)).into_iter().flatten().filter_map(Result::ok){
            if cancelled(){return None;}
            if seen>=maximum{return Some(leaves);}
            let name=entry.file_name();let Some(name)=name.to_str().filter(|name|!excluded.contains(name))else{continue};
            let path=cargo_locks::join(&folder,name);
            let Ok(kind)=entry.file_type()else{continue};
            if kind.is_dir(){if inventory::physical_directory(root,&path){pending.push(path);}continue;}
            if !kind.is_file()||!name.ends_with(".rs")||path==file{continue;}
            seen+=1;
            let Some(bytes)=inventory::read_file(root,&path,maximum_file())else{continue};
            let text=String::from_utf8_lossy(&bytes);
            if !hot.iter().any(|name|text.contains(name)){continue;}
            let tokens=tokens::tokens(&text);
            let values=rust_source::hot_types(&tokens,&hot,&keywords);
            if !values.is_empty(){
                let relative=if directory=="."{path.as_str()}else{path.strip_prefix(directory).and_then(|path|path.strip_prefix('/')).unwrap_or(&path)};
                let leaf=relative.split('/').next().unwrap_or_default();
                leaves.entry(leaf.to_owned()).or_default().extend(values.into_iter().map(str::to_owned));
            }
        }
    }
    Some(leaves)
}
