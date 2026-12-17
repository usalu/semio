//! 📔️ Projects measured native compiler history under existing machine image custody.

use crate::GraphStoreBackend;
use semio_framework_repo_cache_store::GraphReservationError;
use semio_framework_capacity_run_request::unit_ceiling;
use semio_framework_filesystem_workspace::Workspace;
use semio_framework_schema_validator::{JsonBufferBounds,JsonValue,parse_bounded_buffer};
use std::{ffi::OsString,path::Path,sync::LazyLock,time::Instant};

const CEILING:&str="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🧬️schema/🔣️.json";
const LEARNED_PEAKS:&str="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📒️learned-peaks/🧬️schema/🔣️.json";
const SOURCE:&str="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🧬️schema/🔣️.json";
const STORAGE:&str=include_str!("../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🧬️schema/🔣️.json");
static BACKENDS:LazyLock<JsonValue>=LazyLock::new(||parse_bounded_buffer(STORAGE,JsonBufferBounds::for_bytes(STORAGE.len()),&||false).expect("native storage backend contract"));

fn backend(root:&Path,env:&dyn Fn(&str)->Option<String>,stop:&dyn Fn()->bool)->Option<GraphStoreBackend>{
    let source=Workspace::new(root).ok()?;
    let actual=source.read_opened_record(SOURCE,STORAGE.len(),stop).ok()??;
    if actual!=STORAGE.as_bytes(){return None;}
    let protocol=&BACKENDS["definitions"]["Protocol"]["const"];
    let setting=|key:&str|protocol["environment"][key].as_str().and_then(env).filter(|value|!value.is_empty());
    if setting("require").is_some()||setting("prefer").is_some(){return None;}
    select_backend(setting("backend").as_deref())
}

fn select_backend(explicit:Option<&str>)->Option<GraphStoreBackend>{
    match explicit.unwrap_or("directory-partition") { "directory-partition"=>Some(GraphStoreBackend::Directory), _=>None }
}

fn one(image:&Workspace,file:&str,unit:&str,stop:&dyn Fn()->bool)->Option<u64>{
    let maximum=unit_ceiling::maximum_history_bytes();
    let facts=image.entry_facts(file,stop).ok()??;
    let length=usize::try_from(facts.byte_length()).ok()?;
    if facts.directory || facts.link_count()!=1 || facts.byte_length()>maximum{return None;}
    let mut bytes=Vec::with_capacity(length);
    let status=image.observe_entry_bytes(file,maximum,&facts,stop,&mut |chunk|bytes.extend_from_slice(chunk)).ok()?;
    if status!=semio_framework_filesystem_workspace::IndexedRead::Observed{return None;}
    unit_ceiling::peak_megabytes(&bytes,unit,stop).ok().flatten()
}

/// 📒️ Reads the matching local peak through the already published compiler image's custody.
pub fn observe_repository_compiler_peak(root:&Path,budget:&Path,env:&dyn Fn(&str)->Option<String>,unit:&str,
    deadline:Instant,cancelled:&dyn Fn()->bool,progress:&dyn Fn(&str),
)->Result<Option<u64>,GraphReservationError>{
    let Some(backend)=backend(root,env,cancelled) else {return Ok(None);};
    let files=unit_ceiling::history_files();
    super::request::read_compiler_partition(budget,backend,deadline,cancelled,progress,|image,stop|{
        let peak=files.iter().filter_map(|file|one(image,file,unit,stop)).max();
        if stop(){return Err(GraphReservationError::Cancelled);}
        Ok(peak)
    })
}

/// 🧮️ Requires the checked-out unit registry to match the compiled compiler admission contract.
pub fn compiler_registry_holds(root:&Path)->bool{
    let Ok(workspace)=Workspace::new(root) else {return false;};
    let read=|path:&str|workspace.read_opened_record(path,semio_framework_filesystem_workspace::MAXIMUM_FILE_BYTES,&||false).ok().flatten();
    matches!((read(CEILING),read(LEARNED_PEAKS)),(Some(ceiling),Some(learned_peaks)) if unit_ceiling::registry_matches(&ceiling,&learned_peaks))
}

/// 🚪️ Serves the finite unit observation wire on the explicitly selected installed tool.
pub fn compiler_peak_worker(args:&[OsString],observe:impl FnOnce(&str)->Option<Result<Option<u64>,semio_framework_capacity_run_request::Error>>)->i32{
    let [_,unit]=args else{return 2;};
    let Some(unit)=unit.to_str().filter(|unit|unit_ceiling::grant(unit).is_some()) else{return 75;};
    let selected=std::env::var_os("SEMIO_TOOL_REPO").and_then(|path|std::fs::canonicalize(path).ok());
    let executable=std::env::current_exe().and_then(std::fs::canonicalize).ok();
    if selected.is_none() || selected!=executable{return 75;}
    match observe(unit){
        Some(Ok(peak))=>{
            let value=peak.map_or_else(||"null".to_owned(),|peak|peak.to_string());
            println!("{{\"peakMegabytes\":{value},\"version\":1}}");
            0
        },
        Some(Err(semio_framework_capacity_run_request::Error::Cancelled))=>130,
        Some(Err(_))=>2,
        None=>75,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn directory_backend_selection_matches_contract() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🧪️tests/🧭️selection/🧫️fixtures/🔣️.json")).unwrap();
        for row in cases["rows"].as_array().unwrap() {
            let selection = &row["selection"];
            if selection["require"].is_array() || selection["prefer"].is_array() || selection["platform"].as_str().is_none_or(|value| !["darwin", "linux", "win32"].contains(&value)) { continue; }
            let selected = select_backend(selection["backend"].as_str());
            assert_eq!(selected.map(|_| "directory-partition"), row["expect"].as_str(), "{}", row["id"]);
        }
    }
}
