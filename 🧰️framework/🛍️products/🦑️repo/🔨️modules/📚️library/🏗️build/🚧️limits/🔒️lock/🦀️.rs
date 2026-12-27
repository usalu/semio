//! 🔒️ Compares physical Cargo manifests to their recorded lock without running Cargo.

use super::{inventory,policy,toml::{self,Value}};
use serde_json::{Value as Json,json};
use std::{collections::{HashMap,HashSet},fs,path::Path,rc::Rc};

#[path="🔢️requirements/🦀️.rs"]
mod requirements;

const SECTIONS:&[&str]=&["dependencies","dev-dependencies","build-dependencies"];

pub(super) use super::rust_syntax::paths::relative_join as join;

fn parent(file:&str)->&str {file.rsplit_once('/').map_or(".",|(parent,_)|if parent.is_empty(){"."}else{parent})}
fn lock_rule(key:&str)->&'static str {policy()["lock"][key].as_str().unwrap()}
fn regen(workspace:&str)->String {lock_rule("command").replace("{workspace}",workspace)}

pub(super) fn parse_file(root:&Path,file:&str,cancelled:&dyn Fn()->bool)->Result<Value,String> {
    let read=inventory::read_file(root,file,policy()["limits"]["maximumFileBytes"].as_u64().unwrap());
    let data=read.ok_or_else(||"Physical Cargo input unavailable".to_owned())?;
    toml::parse(&String::from_utf8_lossy(&data),cancelled).map_err(|error|error.to_string())
}

pub(super) fn finding(code:&str,file:&str,item:&str,detail:Json)->Json {
    json!({"kind":"lock","code":code,"file":file,"item":item,"subject":format!("{file} {item}"),"status":"over","detail":detail})
}

#[derive(Default)]
struct Lock { packages:HashMap<String,Vec<Value>> }

#[derive(Default)]
struct Fact { section:String,requirement:Option<String>,required:bool }

struct Check<'a> {
    root:&'a Path,cancelled:&'a dyn Fn()->bool,findings:Vec<Json>,reported:HashSet<String>,
    parsed:HashMap<String,Option<Rc<Value>>>,locks:HashMap<String,Option<Rc<Lock>>>,
    members:HashMap<String,Rc<Vec<String>>>,checked:HashSet<String>,duplicated:HashSet<String>,
}

impl Check<'_> {
    fn read(&mut self,file:&str)->Option<Rc<Value>> {
        if let Some(known)=self.parsed.get(file){return known.clone();}
        let result=match parse_file(self.root,file,self.cancelled){
            Ok(value)=>Some(Rc::new(value)),
            Err(error)=>{
                if !(self.cancelled)()&&inventory::relative(file).is_some()&&self.root.join(file).exists()&&self.reported.insert(file.into()){
                    let reason=error.lines().next().unwrap_or_default().chars().take(160).collect::<String>();
                    self.findings.push(finding("manifest",file,file,json!({"reason":reason,"command":regen(parent(file))})));
                }
                None
            }
        };
        self.parsed.insert(file.into(),result.clone());result
    }

    fn lock(&mut self,path:&str)->Option<Rc<Lock>> {
        if let Some(known)=self.locks.get(path){return known.clone();}
        let lock=parse_file(self.root,path,self.cancelled).ok().map(|value|{
            let mut stored=Lock::default();
            for row in value["package"].items(){
                let key=row["name"].text().unwrap_or("undefined");
                stored.packages.entry(key.into()).or_default().push(row.clone());
            }
            Rc::new(stored)
        });
        self.locks.insert(path.into(),lock.clone());lock
    }

    fn members(&mut self,workspace:&str,manifest:&Value)->Rc<Vec<String>> {
        if let Some(found)=self.members.get(workspace){return found.clone();}
        let space=&manifest["workspace"];
        let excluded:HashSet<_>=space["exclude"].items().iter().filter_map(Value::text).map(|name|join(workspace,name)).collect();
        let maximum=policy()["lock"]["maximumMembers"].as_u64().unwrap() as usize;
        let mut members=Vec::new();
        let mut add=|directory:String|{
            if members.len()<maximum&&!excluded.contains(&directory)&&inventory::relative(&directory).is_some()
                &&self.root.join(join(&directory,lock_rule("manifest"))).exists(){members.push(directory);}
            members.len()>=maximum
        };
        'entries:for entry in space["members"].items().iter().filter_map(Value::text){
            if (self.cancelled)(){break;}
            if let Some((prefix,tail))=entry.split_once('*') {
                let base=join(workspace,prefix);
                if !inventory::physical_directory(self.root,&base){continue;}
                for child in fs::read_dir(self.root.join(&base)).into_iter().flatten().filter_map(Result::ok){
                    if (self.cancelled)(){break 'entries;}
                    let name=child.file_name();
                    let Some(name)=name.to_str().filter(|name|!matches!(*name,"target"|"node_modules"))else{continue};
                    if child.file_type().is_ok_and(|kind|kind.is_dir())&&add(join(&base,&format!("{name}{tail}"))){break 'entries;}
                }
            }else if add(join(workspace,entry)){break;}
        }
        let entries=Rc::new(members);
        self.members.insert(workspace.into(),entries.clone());entries
    }

    fn workspace(&mut self,file:&str,manifest:&Value)->String {
        let directory=parent(file);
        if manifest["workspace"].table().is_some(){return directory.into();}
        if let Some(explicit)=manifest["package"]["workspace"].text(){return join(directory,explicit);}
        let mut candidate=parent(directory);
        loop{
            if (self.cancelled)(){break;}
            let path=join(candidate,lock_rule("manifest"));
            if path!=file&&self.root.join(&path).exists(){
                if let Some(holder)=self.read(&path).filter(|holder|holder["workspace"].table().is_some()){
                    if self.members(candidate,&holder).iter().any(|name|name==directory){return candidate.into();}
                }
            }
            if candidate=="."{break;}candidate=parent(candidate);
        }
        directory.into()
    }

    fn duplicates(&mut self,file:&str,holder:&Value) {
        if !self.duplicated.insert(file.to_owned()){return;}
        let mut seen=HashSet::new();
        for entry in holder["workspace"]["members"].items().iter().filter_map(Value::text){
            if !seen.insert(join(parent(file),entry)){self.findings.push(finding("member-duplicate",file,entry,json!({})));}
        }
    }

    fn check(&mut self,file:&str,manifest:&Value,workspace:&str,holder:&Value,home:&str,held:bool) {
        let package=&manifest["package"];
        let maximum=policy()["lock"]["maximumMembers"].as_u64().unwrap() as usize;
        if package.table().is_none()||(self.cancelled)()||self.checked.len()>=maximum||!self.checked.insert(format!("{workspace}|{file}")){return;}
        let lock_file=join(workspace,lock_rule("lock"));
        let command=regen(workspace);
        let owner=self.read(&join(workspace,lock_rule("manifest")));
        let member=parent(file)==workspace||owner.as_ref().is_some_and(|owner|owner["workspace"].table().is_some()&&self.members(workspace,owner).iter().any(|name|name==parent(file)));
        let Some(lock)=self.lock(&lock_file)else{
            if !workspace.split('/').any(|part|part==lock_rule("untracked"))&&self.reported.insert(lock_file.clone()){self.findings.push(finding("missing",file,workspace,json!({"lock":lock_file,"command":command})));}
            return;
        };
        let space=&holder["workspace"];
        let name=package["name"].text().unwrap_or("undefined");
        let version=if package["version"]["workspace"].flag(){space["package"]["version"].text()}else{package["version"].text()};
        let mut entries=lock.packages.get(name).into_iter().flatten().filter(|row|row["source"].absent());
        let first=entries.next();
        let Some(entry)=first.filter(|row|row["version"].text()==version).or_else(||entries.find(|row|row["version"].text()==version)).or(first)else{
            if member||held{self.findings.push(finding("member",file,name,json!({"version":version.unwrap_or("?"),"lock":lock_file,"command":command})));}return;
        };
        if let Some(version)=version.filter(|&version|entry["version"].text()!=Some(version)){
            self.findings.push(finding("version",file,name,json!({"version":version,"locked":entry["version"].text().unwrap_or("undefined"),"lock":lock_file,"command":command})));return;
        }
        let mut wanted=HashMap::<String,Fact>::new();
        let mut paths=Vec::<(String,String,String)>::new();
        let targets=std::iter::once(("".to_owned(),manifest)).chain(manifest["target"].entries().map(|(key,value)|(format!("target.{key}."),value)));
        for (prefix,owner) in targets {
            for &section in SECTIONS {
                for (key,spec) in owner[section].entries(){
                    let base=if spec["workspace"].flag(){&space["dependencies"][key]}else{&Value::Absent};
                    let missing=spec["workspace"].flag()&&base.absent();
                    if missing{
                        self.findings.push(finding("workspace-dependency",file,&format!("{name} -> {key}"),json!({"dependency":key,"workspace":join(home,lock_rule("manifest"))})));
                    }
                    let fetch=|property:&str|if spec[property].absent(){&base[property]}else{&spec[property]};
                    let actual=fetch("package").text().unwrap_or(key);
                    let requirement=if missing||!fetch("path").absent()||!fetch("git").absent(){None}
                        else{fetch("version").text().or_else(||spec.text()).or_else(||base.text()).map(str::to_owned)};
                    if let Some(path)=fetch("path").text(){
                        paths.push((actual.to_owned(),path.to_owned(),if spec["path"].absent(){home.to_owned()}else{parent(file).to_owned()}));
                    }
                    let required=wanted.get(actual).is_some_and(|fact|fact.required)||section!="dev-dependencies"&&!fetch("optional").flag();
                    wanted.insert(actual.into(),Fact{section:format!("{prefix}{section}"),requirement,required});
                }
            }
        }
        let listed:HashMap<_,_>=entry["dependencies"].items().iter().filter_map(Value::text).map(|row|(row.split(' ').next().unwrap_or_default(),row)).collect();
        for (dependency,fact) in &wanted {
            let item=format!("{name} -> {dependency}");
            let Some(chosen)=listed.get(dependency.as_str())else{
                if member||fact.required{self.findings.push(finding("dependency",file,&item,json!({"package":name,"dependency":dependency,"section":fact.section,"lock":lock_file,"command":command})));}continue;
            };
            let Some(requirement)=&fact.requirement else{continue};
            let version=chosen.split(' ').nth(1).filter(|value|!value.is_empty()&&!value.starts_with('('));
            let versions:Vec<_>=if let Some(version)=version{vec![version]}else{lock.packages.get(dependency).into_iter().flatten().map(|row|row["version"].text().unwrap_or("undefined")).collect()};
            if !versions.is_empty()&&!versions.iter().any(|version|requirements::satisfies(version,requirement)){
                self.findings.push(finding("requirement",file,&item,json!({"package":name,"dependency":dependency,"requirement":requirement,"locked":versions.join(", "),"lock":lock_file,"command":command})));
            }
        }
        for dependency in listed.keys().filter(|&key|!wanted.contains_key(*key)) {
            self.findings.push(finding("stale",file,&format!("{name} -> {dependency}"),json!({"package":name,"dependency":dependency,"lock":lock_file,"command":command})));
        }
        for (dependency,path,from) in paths {
            let target=join(&from,&path);
            if target==".."||target.starts_with("../"){continue;}
            let nested_file=join(&target,lock_rule("manifest"));
            let Some(nested)=self.read(&nested_file)else{
                if !self.root.join(&nested_file).exists(){
                    self.findings.push(finding("path",file,&format!("{name} -> {dependency}"),json!({"package":name,"dependency":dependency,"path":path,"target":nested_file})));
                }
                continue;
            };
            let nested_home=self.workspace(&nested_file,&nested);
            let nested_holder=if nested["workspace"].table().is_some(){nested.clone()}else{self.read(&join(&nested_home,lock_rule("manifest"))).unwrap_or_else(||Rc::new(Value::Absent))};
            self.check(&nested_file,&nested,workspace,&nested_holder,&nested_home,member||wanted.get(&dependency).is_some_and(|fact|fact.required));
        }
    }
}

/// 🔑️ Checks Cargo lock ownership and resolution without invoking the compiler.
pub(super) fn check(root:&Path,manifests:&[String],cancelled:&dyn Fn()->bool)->Option<Vec<Json>> {
    let mut state=Check{root,cancelled,findings:Vec::new(),reported:HashSet::new(),parsed:HashMap::new(),locks:HashMap::new(),members:HashMap::new(),checked:HashSet::new(),duplicated:HashSet::new()};
    let mut paths:Vec<_>=manifests.iter().collect();paths.sort_by(|a,b|a.encode_utf16().cmp(b.encode_utf16()));paths.dedup();
    for path in paths {
        if cancelled(){return None;}
        let Some(manifest)=state.read(path)else{continue};
        let workspace=state.workspace(path,&manifest);
        let own=manifest["workspace"].table().is_some();
        let holder=if own{Some(manifest.clone())}else{state.read(&join(&workspace,lock_rule("manifest")))};
        let holder_file=if own{path.clone()}else{join(&workspace,lock_rule("manifest"))};
        if let Some(space)=holder.as_deref(){state.duplicates(&holder_file,space);}
        state.check(path,&manifest,&workspace,holder.as_deref().unwrap_or(&Value::Absent),&workspace,false);
        if own{
            let members=state.members(&workspace,&manifest);
            for directory in members.iter(){
                if cancelled(){return None;}
                let path=join(directory,lock_rule("manifest"));
                if let Some(member)=state.read(&path){state.check(&path,&member,&workspace,&manifest,&workspace,false);}
            }
        }
    }
    (!cancelled()).then_some(state.findings)
}
