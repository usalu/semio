//! 📐️ Measures the authorized CAS, workspace and supported Rust-image volumes.

use super::{number,read_limit,Observation,Volume,POLICY,SCHEMA};
use semio_framework_agent_sessions as session_store;
use semio_framework_filesystem_workspace::Workspace;
use semio_framework_repo_cas_status::{disk_admission_laws,disk_admission_partition};
use semio_framework_repo_preflight::physical::{platform,volume};
use semio_framework_repo_preflight::disk_admission::{Rule,hard_bytes};
use serde_json::Value;
use std::{io,path::{Path,PathBuf}};
#[cfg(target_os="linux")]
use semio_framework_repo_cache_status::{directory_partition_space,supports_directory_partition,DirectoryPartitionSpace,DIRECTORY_PARTITION_SCHEMA};
#[cfg(target_os="linux")]
use std::time::{Duration,Instant};


const LIBRARY:&str="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const STORAGE:&str="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage";

fn document(source:&Workspace,path:&str)->Option<Value> {
    let bytes=source.read_opened_record(path,read_limit(),&||false).ok()??;
    serde_json::from_slice(&bytes).ok()
}

fn field<'a>(document:&'a Value,pointer:&str)->Option<&'a str>{
    document.pointer(pointer)?.as_str()
}

fn absent(path:&Path)->bool{
    path.symlink_metadata().is_err_and(|error| error.kind()==io::ErrorKind::NotFound)
}

fn rule(base:&Value,variation:&Value)->Rule {
    let setting=|key|variation.get(key).unwrap_or(&base[key]).as_f64().unwrap_or_default() as u64;
    Rule{bytes:setting("bytes"),percent:setting("percent")}
}

pub(super) fn hard_mark(platform:&str,total:u64,image:bool,overrides:Option<&Value>)->u64 {
    let rules=if image { &POLICY["images"] } else { POLICY["platforms"].get(platform).unwrap_or(&POLICY["platforms"]["linux"]) };
    let alignment=number(&POLICY,"alignBytes");
    let overrides=overrides.filter(|value|session_store::validates(value,&SCHEMA["$defs"]["Override"],&SCHEMA)).unwrap_or(&Value::Null);
    let adjusted=if image { &overrides["images"] } else { overrides };
    hard_bytes(total,alignment,rule(&rules["hard"],&Value::Null),
        rule(&rules["hard"],&adjusted["hard"]),rule(&rules["soft"],&adjusted["soft"]))
}

pub(super) struct Scope {
    cas:PathBuf,
    workspace:PathBuf,
    image:PathBuf,
    mount:String,
    anchor:String,
    shards:String,
    backing:String,
    budget:PathBuf,
    budget_name:String,
    maximum_depth:usize,

}

impl Scope {
    pub(super) fn from_source(source:&Path,workspace:&Path,cas:PathBuf,env:&dyn Fn(&str)->Option<String>)->Option<Self> {
        if cfg!(windows) {return None;}
        let author=Workspace::new(source).ok()?;
        for (path,expected) in disk_admission_laws(){
            let bytes=author.read_opened_record(&format!("{LIBRARY}/🏗️build/🗄️cas/{path}"),expected.len(),&||false).ok()??;
            if bytes!=expected{return None;}
        }
        let cache=|name|document(&author,&format!("{LIBRARY}/⚡️caching/💾️storage/{name}"));
        let storage=|name|document(&author,&format!("{STORAGE}/{name}"));
        let budget=cache("🔒️enforcement/📦️budget/🔣️policy.json")?;
        let ledger=cache("🧾️ledger/🔣️policy.json")?;
        let machine=cache("🧾️ledger/🎚️machine/🔣️policy.json")?;
        let protocol=storage("🧬️schema/🔣️.json")?;
        let directories_path=format!("{STORAGE}/📁️directory/🧬️schema/🔣️.json");
        let directories=document(&author,&directories_path)?;
        #[cfg(target_os="linux")]
        if author.read_opened_record(&directories_path,DIRECTORY_PARTITION_SCHEMA.len(),&||false).ok()??!=DIRECTORY_PARTITION_SCHEMA.as_bytes(){return None;}
        let shards=storage("🍎️image/🧩️shard/🧬️schema/🔣️.json")?;
        let backends=storage("🔌️backends/🧬️schema/🔣️.json")?;
        let selection=backends.pointer("/definitions/Protocol/const/environment")?;
        if selection.as_object()?.values().any(|key|key.as_str().and_then(env).is_some_and(|value|!value.is_empty())){return None;}
        let backend=backends.pointer("/definitions/Protocol/const/backends")?.as_array()?.iter()
            .find(|row|row["id"]=="mounted-image"&&row["platforms"].as_array().is_some_and(|platforms|platforms.iter().any(|name|name==platform())));
        let backing=backend.and_then(|row|row["backingFilename"].as_str()).unwrap_or_default().to_owned();
        let mount=field(&protocol,"/definitions/ImageProtocol/const/mountDirectory")?.to_owned();
        let anchor=field(&directories,"/definitions/Protocol/const/anchor")?.to_owned();
        let shard_file=field(&shards,"/definitions/Protocol/const/ledgerFile")?.to_owned();
        let path=field(&budget,"/partitions/rust/directory")?;
        let cache_root=field(&ledger,"/roots/repository/directory")?;
        let budget_name=machine["file"].as_str()?.to_owned();
        for name in [path,cache_root,&mount,&anchor,&shard_file,&budget_name]{semio_framework_filesystem_workspace::validate_relative(name).ok()?;}
        if !backing.is_empty(){semio_framework_filesystem_workspace::validate_relative(&backing).ok()?;}
        if !cas.is_absolute()||!workspace.is_absolute(){return None;}
        let image=machine_state::path(workspace,path.split('/'),env);
        let maximum_depth=directories.pointer("/definitions/Protocol/const/maximumDepth")?.as_u64()?.try_into().ok()?;
        Some(Self {cas,workspace:workspace.into(),image,mount,anchor,shards:shard_file,backing,budget:workspace.join(cache_root),budget_name,maximum_depth})
    }

    fn overrides(&self)->Result<Value,()> {
        if absent(&self.budget.join(&self.budget_name)){return Ok(Value::Null);}
        let root=Workspace::new(&self.budget).map_err(|_|())?;
        let Some(bytes)=root.read_opened_record(&self.budget_name,read_limit(),&||false).map_err(|_|())? else {return Err(());};
        let text=std::str::from_utf8(&bytes).map_err(|_|())?;
        Ok(serde_json::from_str::<Value>(text).ok().and_then(|row|row.get("diskWatermarks").cloned()).unwrap_or_default())
    }

    #[cfg(target_os="linux")]
    fn declared(&self,directory:&Path,cancelled:&dyn Fn()->bool,progress:&mut dyn FnMut(u64))->Result<DirectoryPartitionSpace,()>{
        let limits=&semio_framework_repo_fleet_status_readers::host_capacity::SCHEMA["definitions"]["Limits"]["const"];
        let until=Instant::now()+Duration::from_millis(number(limits,"commandTimeoutMilliseconds"));
        directory_partition_space(directory,until,cancelled,progress).map_err(|_|())
    }

    fn partition<'a>(&self,path:&'a Path)->Option<&'a Path>{
        path.ancestors().take(self.maximum_depth.saturating_add(1)).find_map(|ancestor|{
            if ancestor.file_name().is_none_or(|name|name!=self.mount.as_str()){return None;}
            ancestor.parent().filter(|directory|!absent(&directory.join(&self.anchor)))
        })
    }

    fn image(&self,overrides:&Value,cancelled:&dyn Fn()->bool,progress:&mut dyn FnMut(u64))->Result<Option<Volume>,()> {
        let mount=self.image.join(&self.mount);
        if absent(&mount){return Ok(None);}
        if !absent(&self.image.join(&self.anchor)){
            #[cfg(target_os="linux")]
            {
                if !absent(&self.image.join(&self.shards)){return Err(());}
                let space=self.declared(&self.image,cancelled,progress)?;
                return Ok(space.attached.then(||Volume{name:"image rust".into(),free:space.free_bytes,
                    minimum:hard_mark(platform(),space.declared_bytes,true,Some(overrides))}));
            }
            #[cfg(not(target_os="linux"))]
            {let _=(cancelled,progress);return Err(());}
        }
        let root=Workspace::new(&self.image).map_err(|_|())?;
        let child=Workspace::new(&mount).map_err(|_|())?;
        let host=root.root_identity().map_err(|_|())?;
        let image=child.root_identity().map_err(|_|())?;
        if host.0==image.0{return Ok(None);}
        if self.backing.is_empty()||!absent(&self.image.join(&self.shards)){return Err(());}
        let (size,free)=root.with_indexed_entry(&self.backing,u64::MAX,&||false,|facts|{
            let size=facts.byte_length();
            let free=volume(&mount).map_err(|_|())?.available_bytes.min(size);
            Ok((size,free))
        }).map_err(|_|())??;
        let current=Workspace::new(&mount).map_err(|_|())?.root_identity().map_err(|_|())?;
        let current_host=Workspace::new(&self.image).map_err(|_|())?.root_identity().map_err(|_|())?;
        if host!=current_host{return Err(());}
        if image!=current||!absent(&self.image.join(&self.shards)){return Err(());}
        Ok(Some(Volume{name:"image rust".into(),free,minimum:hard_mark(platform(),size,true,Some(overrides))}))
    }

    pub(super) fn supports(&self)->bool {
        #[cfg(target_os="linux")]
        {
            let image=self.image.join(&self.anchor);
            let attached=!absent(&image);
            let cas=self.partition(&self.cas);
            let workspace=self.partition(&self.workspace);
            if attached||cas.is_some()||workspace.is_some() {
                if attached&&(!absent(&self.image.join(&self.shards))||!supports_directory_partition(&self.image)){return false;}
                return [cas,workspace].into_iter().flatten().all(supports_directory_partition)&&self.overrides().is_ok();
            }
        }
        !matches!(self.observe(&||false,&mut |_|{}),Observation::Retained)
    }

    pub(super) fn observe(&self,cancelled:&dyn Fn()->bool,progress:&mut dyn FnMut(u64))->Observation{
        let mut selected=|| -> Result<Observation,()> {
            let now=session_store::now();
            let raw=|path|disk_admission_partition(path,now).map_err(|_|());
            let cas=raw(&self.cas)?;
            let workspace=raw(&self.workspace)?;
            let distinct=cas.as_ref().zip(workspace.as_ref()).is_none_or(|(cas,workspace)|cas.mount!=workspace.mount);
            let measure=|path:&Path,facts:Option<semio_framework_repo_cas_status::DiskAdmissionPartition>|{
                #[allow(unused_mut)]
                let mut facts=facts;
                if cancelled(){return Err(());}
                if let Some(directory)=self.partition(path){
                    #[cfg(target_os="linux")]
                    {
                        let space=self.declared(directory,cancelled,progress)?;
                        let physical=facts.as_mut().ok_or(())?;
                        physical.total_bytes=space.capacity_bytes;
                        physical.free_bytes=space.free_bytes;
                    }
                    #[cfg(not(target_os="linux"))]
                    {let _=directory;return Err(());}
                }
                Ok(facts)
            };
            let cas=measure(&self.cas,cas)?;
            let workspace=if distinct{measure(&self.workspace,workspace)?}else{None};
            let partition=match(cas,workspace){
                (Some(cas),Some(workspace)) if workspace.free_bytes<cas.free_bytes=>workspace,
                (Some(cas),_)=>cas,
                (None,Some(workspace))=>workspace,
                _=>return Ok(Observation::Unmeasurable),
            };
            let overrides=self.overrides()?;
            let minimum=hard_mark(platform(),partition.total_bytes,false,Some(&overrides));
            let host=Volume{name:partition.mount,free:partition.free_bytes,minimum};
            Ok(Observation::Measured {host,rust_image:self.image(&overrides,cancelled,progress)?})
        };
        selected().unwrap_or(Observation::Retained)
    }
}
