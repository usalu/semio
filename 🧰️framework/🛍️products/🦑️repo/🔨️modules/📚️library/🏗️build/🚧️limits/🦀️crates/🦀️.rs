//! 🦀️ Resolves Cargo entries and checks their authored source closures.

use super::{cargo_locks::{join,parse_file},inventory,policy,rust_closure,toml::Value};
use serde_json::Value as Json;
use std::{collections::{HashMap,HashSet},fs,path::Path,sync::LazyLock};

const TARGETS:&[&str]=&["test","example","bench"];
static CACHE_POLICY:LazyLock<Json>=LazyLock::new(||serde_json::from_str(include_str!("../../../⚡️caching/🔣️policy.json")).unwrap());

fn rules()->&'static Json {&policy()["crate"]}
fn maximum()->usize {rules()["maximumCrates"].as_u64().unwrap() as usize}
fn parent(file:&str)->&str {file.rsplit_once('/').map_or(".",|(parent,_)|parent)}

fn features(parsed:&Value)->Vec<String>{
    let mut pending:Vec<&str>=parsed["default"].items().iter().filter_map(Value::text).collect();
    let mut active=HashSet::new();
    while let Some(name)=pending.pop(){
        if parsed[name].absent()||!active.insert(name){continue;}
        pending.extend(parsed[name].items().iter().filter_map(Value::text).filter(|word|!word.contains([':', '/'])));
    }
    active.remove("default");
    let mut active:Vec<_>=active.into_iter().map(str::to_owned).collect();active.sort();active
}

pub(super) struct Crate {
    pub name:String,
    pub manifest:String,
    pub dependencies:usize,
    pub own:Own,
    entries:Vec<Entry>,
    pub features:Vec<String>,
}

#[derive(Clone)]
struct Entry {kind:&'static str,path:String,target:String,unit_kind:&'static str}

/// 🛡️ The limits a crate tightens for itself in `[package.metadata.semio.rust-source-boundary]`; a missing key leaves the repository boundary.
#[derive(Clone,Copy,Default)]
pub(super) struct Own {pub files:Option<u64>,pub bytes:Option<u64>,pub lines:Option<u64>}

pub(super) struct SourcePeak {
    pub kind:&'static str,
    pub value:u64,
    pub limit:u64,
    pub entry:String,
    pub set:&'static str,
    pub files:Option<usize>,
    pub largest:Option<String>,
}

pub(super) struct Closure {
    pub lines:usize,
    pub files:Vec<(String,usize)>,
    pub source:Vec<SourcePeak>,
    members:HashSet<String>,
}

fn read(root:&Path,manifest:&str,cancelled:&dyn Fn()->bool)->Option<Crate>{
    let parsed=parse_file(root,manifest,cancelled).ok()?;
    let package=&parsed["package"];
    let name=package["name"].text()?.to_owned();
    if name.is_empty(){return None;}
    let directory=parent(manifest);
    let at=|path:&str|join(directory,path);
    let mut entries=Vec::<Entry>::new();
    let add=|entries:&mut Vec<Entry>,kind,path:String,target:&str,unit_kind|{
        if !entries.iter().any(|entry|entry.kind==kind&&entry.target==target&&entry.path==path)
            &&inventory::relative(&path).is_some()&&root.join(&path).exists(){
            entries.push(Entry{kind,path,target:target.to_owned(),unit_kind});
        }
    };
    let lib=&parsed["lib"];
    let library_name=name.replace('-',"_");
    let proc_macro=lib["proc-macro"].flag()||lib["crate-type"].items().iter().any(|kind|kind.text()==Some("proc-macro"));
    let library_kind=if proc_macro{"proc-macro"}else{"library"};
    add(&mut entries,"lib",at(lib["path"].text().unwrap_or(rules()["libraryPath"].as_str()?)),lib["name"].text().unwrap_or(&library_name),library_kind);
    for bin in parsed["bin"].items(){
        if let Some(path)=bin["path"].text(){add(&mut entries,"bin",at(path),bin["name"].text().unwrap_or(&name),"binary");}
    }
    let default_bin=at(rules()["binaryPath"].as_str()?);
    if !entries.iter().any(|entry|entry.kind=="bin"&&entry.path==default_bin){add(&mut entries,"bin",default_bin,&name,"binary");}
    if !matches!(package["build"],Value::Flag(false)){
        add(&mut entries,"build",at(package["build"].text().unwrap_or(rules()["buildPath"].as_str()?)),"build-script-build","build-script");
    }
    if !matches!(lib["test"],Value::Flag(false)){
        if let Some(mut library)=entries.iter().find(|entry|entry.kind=="lib").cloned(){
            library.kind="lib-test";
            library.unit_kind=if proc_macro{"proc-macro"}else{"test"};
            entries.push(library);
        }
    }
    let max_entries=rules()["maximumEntries"].as_u64()? as usize;
    for &kind in TARGETS {
        let unit_kind=if kind=="example"{"binary"}else{"test"};
        for target in parsed[kind].items(){
            if let (Some(path),Some(name))=(target["path"].text(),target["name"].text()){add(&mut entries,kind,at(path),name,unit_kind);}
        }
        let folder=at(rules()["targetFolders"][kind].as_str()?);
        if !inventory::physical_directory(root,&folder){continue;}
        let mut paths=Vec::new();
        for entry in fs::read_dir(root.join(&folder)).into_iter().flatten().filter_map(Result::ok){
            if cancelled(){return None;}
            let name=entry.file_name();
            let Some(name)=name.to_str()else{continue;};
            let Ok(file_type)=entry.file_type()else{continue;};
            let path=if file_type.is_file()&&name.ends_with(".rs"){join(&folder,name)}
                else if file_type.is_dir(){join(&folder,&format!("{name}/main.rs"))}else{continue};
            let index=paths.partition_point(|(known,_):&(String,String)|known.encode_utf16().cmp(name.encode_utf16()).is_lt());
            if index<max_entries{
                paths.insert(index,(name.to_owned(),path));
                paths.truncate(max_entries);
            }
        }
        for (name,path) in paths{
            if !entries.iter().any(|entry|entry.kind==kind&&entry.path==path){
                add(&mut entries,kind,path,name.strip_suffix(".rs").unwrap_or(&name),unit_kind);
            }
        }
    }
    let dependencies=parsed["dependencies"].entries().count()+parsed["build-dependencies"].entries().count();
    let table=&package["metadata"]["semio"]["rust-source-boundary"];
    let own=Own{files:table["maxSourceFiles"].whole(),bytes:table["maxSourceBytes"].whole(),lines:table["maxActiveLines"].whole()};
    Some(Crate{name,manifest:manifest.to_owned(),own,entries,features:features(&parsed["features"]),dependencies})
}

pub(super) struct Crates<'a>{
    root:&'a Path,cancelled:&'a dyn Fn()->bool,loaded:HashMap<String,Option<std::rc::Rc<Crate>>>,
}
pub(super) type Found=std::rc::Rc<Crate>;

impl<'a> Crates<'a>{
    pub(super) fn new(root:&'a Path,cancelled:&'a dyn Fn()->bool)->Self{Self{root,cancelled,loaded:HashMap::new()}}

    pub(super) fn read(&mut self,manifest:&str)->Option<Found>{
        self.loaded.entry(manifest.into()).or_insert_with(||read(self.root,manifest,self.cancelled).map(std::rc::Rc::new)).clone()
    }

    pub(super) fn owners(&mut self,path:&str,maximum:usize)->Option<Vec<Found>>{
        let mut found=Vec::new();let mut seen=HashSet::new();
        let mut directory=path;
        loop {
            if (self.cancelled)(){return None;}
            for parts in rules()["manifestFolders"].as_array()?{
                let base=parts.as_array()?.iter().filter_map(Json::as_str).fold(directory.to_owned(),|path,part|join(&path,part));
                let manifest=join(&base,"Cargo.toml");
                if seen.insert(manifest.clone())&&self.root.join(&manifest).exists(){
                    if let Some(value)=self.read(&manifest){found.push(value);}
                }
            }
            if matches!(directory,"" | ".")||found.len()>=maximum{break;}
            directory=parent(directory);
        }
        Some(found)
    }
}

fn strings(value:&Json)->impl Iterator<Item=&str> {value.as_array().into_iter().flatten().filter_map(Json::as_str)}

/// 🧭️ Visits the closure of every selected entry under the cfg sets it is measured under (library, binaries and build script under the host, wasm32 and browser, every test-like entry under the host with cfg `test`), the order and sets of the TypeScript `limitsMeasureCrateV1`.
pub(super) fn walk(root:&Path,value:&Crate,kinds:Option<&[&str]>,defer_compiler_generated:bool,cancelled:&dyn Fn()->bool,visit:&mut dyn FnMut(&str,&str,&'static str,&HashMap<String,rust_closure::Row>))->Option<()>{
    walk_entries(root,value,kinds,defer_compiler_generated,cancelled,&mut |entry,set,files|visit(entry.kind,&entry.path,set,files))
}

fn walk_entries(root:&Path,value:&Crate,kinds:Option<&[&str]>,defer_compiler_generated:bool,cancelled:&dyn Fn()->bool,visit:&mut dyn FnMut(&Entry,&'static str,&HashMap<String,rust_closure::Row>))->Option<()>{
    let platform=match std::env::consts::OS{"macos"=>"darwin","windows"=>"win32",other=>other};
    let architecture=match std::env::consts::ARCH{"aarch64"=>"arm64","x86_64"=>"x64",other=>other};
    let settings=&rules()["cfg"];
    let features:Vec<_>=value.features.iter().map(|name|format!("feature={name}")).collect();
    let host:Vec<_>=strings(&settings["common"]).chain(strings(&settings["platforms"][platform]))
        .chain(strings(&settings["architectures"][architecture])).chain(features.iter().map(String::as_str)).collect();
    let wasm:Vec<_>=strings(&settings["wasm"]).chain(features.iter().map(String::as_str)).collect();
    let browser:Vec<_>=strings(&settings["browser"]).chain(features.iter().map(String::as_str)).collect();
    let test:Vec<_>=host.iter().copied().chain(std::iter::once("test")).collect();
    let max_bytes=policy()["limits"]["maximumFileBytes"].as_u64()?;
    let physical=|path:&str|inventory::read_file(root,path,max_bytes);
    let reader=rust_closure::Reader{read:&physical,cancelled,manifest:parent(&value.manifest),maximum_files:16384,maximum_bytes:128*1024*1024,defer_compiler_generated};
    for entry in value.entries.iter().filter(|entry|kinds.is_none_or(|kinds|kinds.contains(&entry.kind))).take(rules()["maximumEntries"].as_u64()? as usize){
        let normal=[("host",host.as_slice()),("wasm32",wasm.as_slice()),("browser",browser.as_slice())];let tests=[("host",test.as_slice())];
        let sets:&[_]=if matches!(entry.kind,"lib"|"bin"|"build"){&normal}else{&tests};
        for &(set,cfg) in sets{
            if cancelled(){return None;}
            let Some(files)=rust_closure::measure(&entry.path,cfg,&reader)else{continue};
            visit(entry,set,&files);
        }
    }
    Some(())
}

fn source_limits(crate_:&Crate,entry:&Entry)->[u64;3]{
    let policy=&CACHE_POLICY["storage"]["sourceBoundary"];
    let mut matching=policy["unitLimits"].as_array().into_iter().flatten().filter(|unit|{
        unit["manifest"].as_str()==Some(crate_.manifest.as_str())
            &&unit["packageName"].as_str()==Some(crate_.name.as_str())
            &&unit["target"].as_str()==Some(entry.target.as_str())
            &&unit["kind"].as_str()==Some(entry.unit_kind)
    });
    let ceiling=matching.next().unwrap_or(policy);
    assert!(matching.next().is_none(),"Ambiguous authored Cargo compiler unit Source boundary");
    [("maxSourceFiles",crate_.own.files),("maxSourceBytes",crate_.own.bytes),("maxActiveLines",crate_.own.lines)]
        .map(|(key,own)|ceiling[key].as_u64().unwrap().min(own.unwrap_or(u64::MAX)))
}

fn measure(root:&Path,value:&Crate,cancelled:&dyn Fn()->bool)->Option<Closure>{
    let mut result:Option<Closure>=None;
    let mut members=HashSet::new();
    let mut source:[Option<SourcePeak>;3]=[None,None,None];
    let detail_limit=rules()["largestFiles"].as_u64()? as usize;
    walk_entries(root,value,None,true,cancelled,&mut |entry,set,files|{
        let unit=if entry.kind=="lib-test"{format!("{} (test)",entry.path)}else{entry.path.clone()};
        let lines:usize=files.values().map(|row|row.lines).sum();
        let authored=files.values().filter(|row|!row.embedded);
        let counts=[authored.clone().count() as u64,authored.map(|row|row.bytes as u64).sum(),lines as u64];
        let ceilings=source_limits(value,entry);
        let by_size=|bytes:bool|{
            let mut rows:Vec<_>=files.iter().filter(|(_,row)|!bytes||!row.embedded)
                .map(|(path,row)|(path.clone(),if bytes{row.bytes}else{row.lines})).collect();
            rows.sort_by(|(a,x),(b,y)|y.cmp(x).then_with(||a.encode_utf16().cmp(b.encode_utf16())));
            rows
        };
        members.extend(files.keys().cloned());
        if result.as_ref().is_none_or(|value|value.lines<lines){
            result=Some(Closure{lines,files:by_size(false),source:Vec::new(),members:HashSet::new()});
        }
        for (index,kind) in ["source-files","source-bytes","crate"].into_iter().enumerate(){
            let (value,limit)=(counts[index],ceilings[index]);
            if source[index].as_ref().is_some_and(|previous|u128::from(value)*u128::from(previous.limit)<=u128::from(previous.value)*u128::from(limit)){continue;}
            let largest=(index>0).then(||by_size(index==1).into_iter().take(detail_limit)
                .map(|(path,count)|format!("{path} ({count})")).collect::<Vec<_>>().join(", "));
            source[index]=Some(SourcePeak{kind,value,limit,entry:unit.clone(),set,files:(index==2).then_some(files.len()),largest});
        }
    })?;
    let mut result=result?;result.members=members;result.source=source.into_iter().flatten().collect();Some(result)
}

struct Wanted {bare:Found,whole:bool,files:HashSet<String>,scopes:HashSet<String>}
impl Wanted {fn new(bare:Found)->Self{Self{bare,whole:false,files:HashSet::new(),scopes:HashSet::new()}}}

pub(super) type Page=(Vec<(Found,Closure)>,usize,usize);

/// 📄️ Measures one deterministic page of Cargo owners for an admitted limits inventory.
pub(super) fn page(root:&Path,inventory:&inventory::Inventory,crates:&mut Crates<'_>,page:usize,cancelled:&dyn Fn()->bool,progress:&mut dyn FnMut(usize,usize))->Option<Page>{
    let sources:HashSet<_>=inventory.files.iter().filter(|file|file.ends_with(".rs")).map(String::as_str).collect();
    let mut wanted=HashMap::<String,Wanted>::new();
    for manifest in &inventory.manifests{
        if cancelled(){return None;}
        if let Some(bare)=crates.read(manifest){wanted.entry(manifest.clone()).or_insert_with(||Wanted::new(bare)).whole=true;}
    }
    for input in &inventory.inputs{
        if cancelled(){return None;}
        if !input.directory&&!sources.contains(input.path.as_str()){continue;}
        for bare in crates.owners(&input.path,maximum())?{
            let row=wanted.entry(bare.manifest.clone()).or_insert_with(||Wanted::new(bare));
            if input.directory{row.scopes.insert(input.path.clone());}else{row.files.insert(input.path.clone());}
        }
    }
    let mut ordered:Vec<_>=wanted.into_values().collect();ordered.sort_by(|a,b|a.bare.manifest.encode_utf16().cmp(b.bare.manifest.encode_utf16()));
    let per_page=maximum();let pages=ordered.len().div_ceil(per_page).max(1);let page=page.clamp(1,pages);
    let selected=ordered.into_iter().skip((page-1)*per_page).take(per_page);
    let mut found=Vec::new();let total=selected.len();
    for (at,row) in selected.enumerate() {
        if cancelled(){return None;}
        progress(at,total);
        let Some(closure)=measure(root,&row.bare,cancelled)else{continue};
        if row.whole||closure.members.iter().any(|file|row.files.contains(file)||sources.contains(file.as_str())
            &&row.scopes.iter().any(|scope|scope.is_empty()||file.strip_prefix(scope).is_some_and(|tail|tail.starts_with('/')))){
            found.push((row.bare,closure));
        }
    }
    (!cancelled()).then_some((found,page,pages))
}
