//! 📐️ Measures the authorized CAS and workspace volumes, plain directory partitions included.

use super::{number,read_limit,Observation,Volume,POLICY,SCHEMA};
use semio_framework_agent_sessions as session_store;
use semio_framework_filesystem_workspace::Workspace;
use semio_framework_repo_cas_status::{disk_admission_laws,DiskAdmissionPartition};
use semio_framework_repo_preflight::physical::platform;
use semio_framework_repo_preflight::disk_admission::{Rule,hard_bytes};
use serde_json::Value;
use std::{io,path::{Path,PathBuf}};
#[cfg(any(target_os="linux",target_os="macos",windows))]
use semio_framework_repo_cache_status::{directory_partition_space,supports_directory_partition,DirectoryPartitionSpace,DIRECTORY_PARTITION_SCHEMA};
#[cfg(any(target_os="linux",target_os="macos",windows))]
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

#[cfg(not(windows))]
fn host_partition(path:&Path,now:u64)->Result<Option<DiskAdmissionPartition>,()>{
    semio_framework_repo_cas_status::disk_admission_partition(path,now).map_err(|_|())
}

#[cfg(windows)]
fn host_partition(path:&Path,_now:u64)->Result<Option<DiskAdmissionPartition>,()>{
    for ancestor in path.ancestors() {
        match ancestor.symlink_metadata() {
            Err(error) if error.kind()==io::ErrorKind::NotFound=>continue,
            Err(_)=>return Err(()),
            Ok(_)=>{}
        }
        let held=Workspace::new(ancestor).map_err(|_|())?;
        let identity=held.root_identity().map_err(|_|())?;
        let facts=semio_framework_repo_preflight::physical::volume(ancestor).map_err(|_|())?;
        if facts.total_bytes==0 || facts.available_bytes>facts.total_bytes
            || Workspace::new(ancestor).and_then(|current|current.root_identity()).ok()!=Some(identity)
        {
            return Err(());
        }
        return Ok(Some(DiskAdmissionPartition {
            mount:ancestor.display().to_string(), total_bytes:facts.total_bytes, free_bytes:facts.available_bytes,
        }));
    }
    Err(())
}

fn host_volume(partition: DiskAdmissionPartition, platform: &str, overrides: &Value) -> Volume {
    let minimum = hard_mark(platform, partition.total_bytes, Some(overrides));
    Volume { name: partition.mount, free: partition.free_bytes, minimum }
}

pub(super) fn host_room(
    roots: [&Path; 3],
    platform: &str,
    overrides: &Value,
    mut partition: impl FnMut(&Path) -> Result<Option<DiskAdmissionPartition>, ()>,
) -> Option<Volume> {
    let mut measure = |path| Some(host_volume(partition(path).ok()??, platform, overrides));
    let [cas, workspace, machine] = roots;
    limiting_volume([measure(cas)?, measure(workspace)?, measure(machine)?])
}

fn rule(base:&Value,variation:&Value)->Rule {
    let setting=|key|variation.get(key).unwrap_or(&base[key]).as_f64().unwrap_or_default() as u64;
    Rule{bytes:setting("bytes"),percent:setting("percent")}
}

pub(super) fn limiting_volume(volumes:impl IntoIterator<Item=Volume>)->Option<Volume>{
    volumes.into_iter().min_by_key(|volume| i128::from(volume.free)-i128::from(volume.minimum))
}

pub(super) fn hard_mark(platform:&str,total:u64,overrides:Option<&Value>)->u64 {
    let rules=POLICY["platforms"].get(platform).unwrap_or(&POLICY["platforms"]["linux"]);
    let alignment=number(&POLICY,"alignBytes");
    let overrides=overrides.filter(|value|session_store::validates(value,&SCHEMA["$defs"]["Override"],&SCHEMA)).unwrap_or(&Value::Null);
    hard_bytes(total,alignment,rule(&rules["hard"],&Value::Null),
        rule(&rules["hard"],&overrides["hard"]),rule(&rules["soft"],&overrides["soft"]))
}

pub(super) struct Scope {
    cas:PathBuf,
    workspace:PathBuf,
    mount:String,
    anchor:String,
    budget:PathBuf,
    budget_name:String,
    maximum_depth:usize,

}

impl Scope {
    pub(super) fn from_source(source:&Path,workspace:&Path,cas:PathBuf,env:&dyn Fn(&str)->Option<String>)->Option<Self> {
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
        #[cfg(any(target_os="linux",target_os="macos",windows))]
        if author.read_opened_record(&directories_path,DIRECTORY_PARTITION_SCHEMA.len(),&||false).ok()??!=DIRECTORY_PARTITION_SCHEMA.as_bytes(){return None;}
        let backends=storage("🔌️backends/🧬️schema/🔣️.json")?;
        let selection=backends.pointer("/definitions/Protocol/const/environment")?;
        if selection.as_object()?.values().any(|key|key.as_str().and_then(env).is_some_and(|value|!value.is_empty())){return None;}
        let mount=field(&protocol,"/definitions/ImageProtocol/const/mountDirectory")?.to_owned();
        let anchor=field(&directories,"/definitions/Protocol/const/anchor")?.to_owned();
        let cache_root=field(&ledger,"/roots/repository/directory")?;
        let budget_name=machine["file"].as_str()?.to_owned();
        for name in [cache_root,&mount,&anchor,&budget_name]{semio_framework_filesystem_workspace::validate_relative(name).ok()?;}
        if !cas.is_absolute()||!workspace.is_absolute(){return None;}
        let maximum_depth=directories.pointer("/definitions/Protocol/const/maximumDepth")?.as_u64()?.try_into().ok()?;
        Some(Self {cas,workspace:workspace.into(),mount,anchor,budget:workspace.join(cache_root),budget_name,maximum_depth})
    }

    pub(super) fn host_room(&self, machine: Option<&Path>, now: u64, cancelled: &dyn Fn() -> bool) -> Option<Volume> {
        if cancelled() { return None; }
        let overrides = self.overrides().ok()?;
        host_room([&self.cas, &self.workspace, machine.unwrap_or(&self.budget)], platform(), &overrides, |path| {
            if cancelled() { return Err(()); }
            host_partition(path, now)
        })
    }

    fn overrides(&self)->Result<Value,()> {
        if absent(&self.budget.join(&self.budget_name)){return Ok(Value::Null);}
        let root=Workspace::new(&self.budget).map_err(|_|())?;
        let Some(bytes)=root.read_opened_record(&self.budget_name,read_limit(),&||false).map_err(|_|())? else {return Err(());};
        let text=std::str::from_utf8(&bytes).map_err(|_|())?;
        Ok(serde_json::from_str::<Value>(text).ok().and_then(|row|row.get("diskWatermarks").cloned()).unwrap_or_default())
    }

    #[cfg(any(target_os="linux",target_os="macos",windows))]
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

    pub(super) fn supports(&self)->bool {
        #[cfg(any(target_os="linux",target_os="macos",windows))]
        {
            let cas=self.partition(&self.cas);
            let workspace=self.partition(&self.workspace);
            if cas.is_some()||workspace.is_some() {
                return [cas,workspace].into_iter().flatten().all(supports_directory_partition)&&self.overrides().is_ok();
            }
        }
        !matches!(self.observe(&||false,&mut |_|{}),Observation::Retained)
    }

    pub(super) fn observe(&self,cancelled:&dyn Fn()->bool,progress:&mut dyn FnMut(u64))->Observation{
        let mut selected=|| -> Result<Observation,()> {
            let now=session_store::now();
            let overrides=self.overrides()?;
            let mut volumes=Vec::new();
            let mut directories=Vec::new();
            for path in [&self.cas,&self.workspace]{
                if cancelled(){return Err(());}
                let facts=host_partition(path,now)?;
                let has_host=facts.is_some();
                if let Some(host)=facts {
                    volumes.push(host_volume(host, platform(), &overrides));
                }
                if let Some(directory)=self.partition(path){
                    if !has_host{return Err(());}
                    if directories.contains(&directory){continue;}
                    directories.push(directory);
                    #[cfg(any(target_os="linux",target_os="macos",windows))]
                    {
                        let space=self.declared(directory,cancelled,progress)?;
                        if !space.attached{return Err(());}
                        let minimum=hard_mark(platform(),space.capacity_bytes,Some(&overrides));
                        volumes.push(Volume{name:directory.display().to_string(),free:space.free_bytes,minimum});
                    }
                    #[cfg(not(any(target_os="linux",target_os="macos",windows)))]
                    {return Err(());}
                }
            }
            Ok(limiting_volume(volumes).map_or(Observation::Unmeasurable, |host| Observation::Measured{host}))
        };
        selected().unwrap_or(Observation::Retained)
    }
}
