//! 📜️ Reads complete records from the owned replica origin journal.

use super::{inventory,policy};
use serde_json::Value;
use std::{fs,io::{self,Read,Seek,SeekFrom},path::{Path,PathBuf},sync::LazyLock};

pub(super) static RULES:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("🔣️.json")).unwrap());

pub(super) struct Machine {pub origin:String,pub store:PathBuf}
pub(super) struct Change {pub path:String,pub at:u64}

pub(super) fn machine(root:&Path,env:&dyn Fn(&str)->Option<String>)->Option<Machine>{
    let rules=&RULES["store"];
    let file=rules["machineFile"].as_str()?;
    let data=inventory::read_file(root,file,1<<20)?;
    let value:Value=serde_json::from_slice(&data).ok()?;
    let origin=value["originId"].as_str()?;
    if origin.is_empty()||matches!(origin,"."|"..")||origin.contains(['/','\\',':','\0']){return None;}
    let store=env(rules["environment"].as_str()?).or_else(||value["storeRoot"].as_str().map(str::to_owned))?;
    if store.is_empty(){return None;}
    Some(Machine{origin:origin.into(),store:PathBuf::from(store)})
}

pub(super) fn origin(name:&str)->String{
    let mut origin=RULES["store"]["directory"].as_array().unwrap().iter().filter_map(Value::as_str).collect::<Vec<_>>();
    origin.push(name);origin.join("/")
}

#[derive(Clone,Default)]
pub(super) struct Cursor {position:Option<(u64,u64)>,initialized:bool}

fn segments(directory:&Path)->impl Iterator<Item=(u64,PathBuf)>{
    let extension=RULES["journal"]["extension"].as_str().unwrap();
    fs::read_dir(directory).into_iter().flatten().filter_map(Result::ok).filter_map(move |entry|{
        let name=entry.file_name();
        let name=name.to_str()?.strip_suffix(extension)?;
        if name.len()!=12||!name.bytes().all(|byte|byte.is_ascii_digit())||!entry.file_type().ok()?.is_file(){return None;}
        Some((name.parse().ok()?,entry.path()))
    })
}

fn watched(path:&str)->Option<String>{
    let rules=&policy()["watch"];
    let manifest=rules["manifest"].as_str()?;
    let path=inventory::relative(path)?;
    if path.rsplit('/').next()==Some(manifest)||rules["extensions"].as_array()?.iter().filter_map(Value::as_str).any(|extension|path.ends_with(extension)){
        return Some(path);
    }
    None
}

fn change(line:&[u8],origin:&str)->Option<Change>{
    let row:Value=serde_json::from_slice(line).ok()?;
    if row["operation"]=="delete"{return None;}
    let mut clock=row["hlc"].as_str()?.splitn(3,'-');
    let time=clock.next()?;
    let counter=clock.next()?;
    if clock.next()!=Some(origin)||time.is_empty()||counter.is_empty()||!time.bytes().chain(counter.bytes()).all(|byte|byte.is_ascii_digit()){return None;}
    Some(Change{path:watched(row["path"].as_str()?)?,at:time.parse().ok()?})
}

impl Cursor {
    /// 📖️ Advances only past complete records, retaining the offset when the writer is still appending a line.
    pub(super) fn read(&mut self,root:&Path,name:&str,maximum:usize)->io::Result<Vec<Change>>{
        let directory=format!("{}/{}",origin(name),RULES["journal"]["segmentsDirectory"].as_str().unwrap());
        let mut files:Vec<_>=if inventory::physical_directory(root,&directory){segments(&root.join(&directory)).collect()}else{Vec::new()};
        files.sort_by_key(|file|file.0);
        let mut events=Vec::new();let Some((newest,path))=files.last()else{
            self.initialized=true;
            return Ok(events);
        };
        let (start,offset)=match self.position {
            Some(position)=>position,
            None if self.initialized=>(files[0].0,0),
            None=>{
                let size=inventory::open_file(path,u64::MAX).and_then(|file|file.metadata().ok()).map_or(0,|metadata|metadata.len());
                self.position=Some((*newest,size));return Ok(events);
            }
        };
        let mut budget=RULES["journal"]["maximumBytesPerRead"].as_u64().unwrap();
        for (segment,path) in files.into_iter().filter(|(segment,_)|*segment>=start){
            let mut file=match inventory::open_file(&path,u64::MAX){Some(file)=>file,None=>continue};
            let from=if start==segment{offset}else{0};
            let size=file.metadata()?.len();
            if size<=from{self.position=Some((segment,from));continue;}
            file.seek(SeekFrom::Start(from))?;
            let mut bytes=Vec::new();
            file.take(budget.min(size-from)).read_to_end(&mut bytes)?;
            budget-=bytes.len() as u64;
            let mut length=0;
            for line in bytes.split_inclusive(|&byte|byte==b'\n'){
                if line.last()!=Some(&b'\n'){break;}
                length+=line.len();
                if let Some(event)=change(line,name){events.push(event);}
                if events.len()>=maximum{break;}
            }
            self.position=Some((segment,from+length as u64));
            if budget==0||length<bytes.len()||events.len()>=maximum{break;}
        }
        Ok(events)
    }
}
