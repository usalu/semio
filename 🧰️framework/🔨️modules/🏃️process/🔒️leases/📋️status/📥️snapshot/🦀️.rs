//! 📥️ Bounded, read-only observations of published lease state.

#[cfg(unix)]
#[path = "../../../../📁️filesystem/🛡️durability/📂️open/🦀️.rs"]
mod posix_open;

use super::{array, hash, number, text, Snapshot, Ticket, STANDING, STATUS};
use semio_framework_agent_sessions as session_store;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

const MAX_DOCUMENT: usize = 1 << 20;
const MAX_TAIL: usize = 16 << 20;
const MAX_ROWS: usize = 16_384;
const MAX_SCAN: usize = 65_536;
const IDENTITY: &str = include_str!("../../../🔖️identity/🧬️schema/🔣️.json");
type Environment<'a> = &'a dyn Fn(&str) -> Option<String>;

pub fn registry_root(env: Environment<'_>) -> PathBuf {
    if let Some(path) = env("SEMIO_LEASE_REGISTRY_DIRECTORY").filter(|path| !path.is_empty()) { return path.into(); }
    let home = env(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from).unwrap_or_default();
    let base = if cfg!(target_os="macos") { home.join("Library/Caches") }
    else if cfg!(windows) { env("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|| home.join("AppData/Local")) }
    else {env("XDG_CACHE_HOME").map(PathBuf::from).filter(|path| path.is_absolute()).unwrap_or_else(||home.join(".cache"))};
    base.join("semio/lease-registry")
}

pub fn folder(root: &Path, directory: &str) -> PathBuf { root.join(&hash(directory)[..24]) }

fn names(path: &Path, cancelled: &dyn Fn()->bool) -> Option<Vec<String>> {
    let list = match fs::read_dir(path) { Ok(list)=>list,Err(_)=>return Some(Vec::new()) };
    let mut names = Vec::new();
    for (count,entry) in list.enumerate() {
        if count>=MAX_SCAN || cancelled() { return None; }
        if let Ok(name) = entry.and_then(|entry| entry.file_name().into_string().map_err(|_| std::io::ErrorKind::InvalidData.into())) { names.push(name); }
    }
    names.sort_by(|a,b| a.encode_utf16().cmp(b.encode_utf16()));
    Some(names)
}

fn open(path: &Path) -> Option<(File,u64)> {
    let before=path.symlink_metadata().ok()?;
    if !before.is_file() || before.is_symlink() { return None; }
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(posix_open::physical_flags(false, true));
    }
    #[cfg(windows)] { use std::os::windows::fs::OpenOptionsExt; options.custom_flags(0x0020_0000); }
    let file=options.open(path).ok()?;
    let found=file.metadata().ok()?;
    #[cfg(windows)] {use std::os::windows::fs::MetadataExt;if found.file_attributes()&0x400!=0{return None;}}
    found.is_file().then_some((file,found.len()))
}

fn document_bytes_with_limit(path:&Path,maximum:usize)->Option<Vec<u8>>{
    let (file,size)=open(path)?;
    let length=usize::try_from(size).ok().filter(|length|*length<=maximum)?;
    let bound=length.checked_add(1)?;
    let mut bytes=Vec::with_capacity(bound);
    file.take(bound as u64).read_to_end(&mut bytes).ok()?;
    (bytes.len()==length).then_some(bytes)
}

fn document_bytes(path:&Path)->Option<Vec<u8>>{
    document_bytes_with_limit(path,MAX_DOCUMENT)
}

pub fn document(path:&Path)->Option<Value>{
    serde_json::from_slice(&document_bytes(path)?).ok()
}

/// 📏 Reads one regular publication within the caller's stricter byte limit.
pub fn bounded_document(path:&Path,maximum:usize)->Option<Value>{
    serde_json::from_slice(&bounded_document_bytes(path,maximum)?).ok()
}

/// 📜 Retains the distinction between an unreadable publication and bytes which fail its domain decoder.
pub fn bounded_document_bytes(path:&Path,maximum:usize)->Option<Vec<u8>>{
    document_bytes_with_limit(path,maximum.min(MAX_DOCUMENT))
}

pub fn agrees(bytes:&[u8],expected:&[u8],semantic:impl FnOnce(&Value)->bool)->bool{
    bytes==expected || serde_json::from_slice(bytes).is_ok_and(|document|semantic(&document))
}

pub fn matches_document(path:&Path,expected:&[u8],semantic:impl FnOnce(&Value)->bool)->bool{
    document_bytes(path).is_some_and(|bytes|agrees(&bytes,expected,semantic))
}

fn tail(path: &Path, cancelled: &dyn Fn()->bool) -> Option<(Vec<u8>,bool)> {
    let Some((mut file,size))=open(path) else{return Some((Vec::new(),false));};
    let cut=size.saturating_sub(MAX_TAIL as u64);
    file.seek(SeekFrom::Start(cut)).ok()?;
    let mut bytes=Vec::new();
    let mut buffer=[0;65536];
    let mut reader=file.take(size-cut);
    loop {
        if cancelled(){return None;}
        let length=reader.read(&mut buffer).ok()?;
        if length==0 {break;}
        bytes.extend_from_slice(&buffer[..length]);
    }
    if cut!=0 {
        let start=bytes.iter().position(|byte|*byte==b'\n').map_or(bytes.len(),|at|at+1);
        bytes.drain(..start);
    }
    Some((bytes,cut!=0))
}

pub fn directories(root: &Path, cancelled: &dyn Fn()->bool) -> Option<Vec<String>> {
    let mut found=Vec::new();
    for name in names(root,cancelled)? {
        if cancelled(){return None;}
        if let Some(row)=document(&root.join(name).join("directory.json")) {
            if let Some(path)=row["directory"].as_str() {found.push(path.to_owned());}
        }
    }
    Some(found)
}

fn registry_row(name: &str) -> bool {
    name.strip_suffix(".json").and_then(|name|name.split_once('-')).is_some_and(|(pid,start)| {
        !pid.is_empty()&&!start.is_empty()&&pid.bytes().chain(start.bytes()).all(|byte|byte.is_ascii_digit())
    })
}

pub fn alive(pid:u64,start:u64, starts:&mut HashMap<u64,Option<u64>>)->bool {
    static TOLERANCE:std::sync::LazyLock<u64>=std::sync::LazyLock::new(|| {
        let policy:Value=serde_json::from_str(IDENTITY).unwrap();
        number(&policy["definitions"]["Policy"]["const"]["toleranceMilliseconds"])
    });
    pid>0 && session_store::alive(pid) && (start==0 || starts.entry(pid).or_insert_with(||session_store::usage::process_start(pid)).is_none_or(|found|found.abs_diff(start)<=*TOLERANCE))
}

fn ticket_time(name:&str)->Option<u64>{
    let mut parts=name.splitn(3,'-');
    let stamp=parts.next()?;
    let serial=parts.next()?;
    let identifier=parts.next()?;
    let base36=|byte:u8|byte.is_ascii_digit()||byte.is_ascii_lowercase();
    (stamp.len()==10&&serial.len()==7&&!identifier.is_empty()&&identifier.len()<=64
        && stamp.bytes().chain(serial.bytes()).all(base36)
        && identifier.bytes().all(|byte|byte.is_ascii_alphanumeric()||matches!(byte,b'.'|b'_'|b'-')))
        .then(||u64::from_str_radix(stamp,36).ok()).flatten()
}

/// 🚧️ The writer version of a record this binary cannot interpret, judged against the compiled record version; unversioned or malformed records are not attributed to any writer.
pub fn foreign(version:&Value)->Option<u64>{
    version.as_u64().filter(|found|*found!=number(&STATUS["definitions"]["Protocol"]["const"]["recordVersion"]))
}

fn incompatible(found:BTreeMap<(&'static str,u64),u64>)->Vec<Value>{
    let supported=&STATUS["definitions"]["Protocol"]["const"]["recordVersion"];
    found.into_iter().map(|((kind,writer),count)|serde_json::json!({"kind":kind,"writerVersion":writer,"supportedVersion":supported,"count":count})).collect()
}

pub fn read(root:&Path,directory:&str,env:Environment<'_>,now:u64,limit:usize,cancelled:&dyn Fn()->bool)->Option<Snapshot>{
    let base=folder(root,directory);
    let mut entries=Vec::new();
    let mut requests=HashMap::new();
    let mut agents=HashMap::new();
    let mut starts=HashMap::new();
    let policy=&STANDING["definitions"]["Policy"]["const"];
    let sessions=session_store::registry(env);
    let mut registry_bytes=0u64;
    let mut foreigners=BTreeMap::new();
    for name in names(&base,cancelled)?.into_iter().filter(|name|registry_row(name)) {
        if cancelled()||entries.len()>=MAX_ROWS{return None;}
        let path=base.join(name);
        if let Ok(metadata)=path.symlink_metadata(){registry_bytes=registry_bytes.checked_add(metadata.len())?;}
        if registry_bytes>64<<20{return None;}
        let Some(row)=document(&path) else {continue;};
        let pid=number(&row["pid"]);
        let fresh=row["updatedAtMs"].is_number()&&now.saturating_sub(number(&row["updatedAtMs"]))<=300_000;
        if let Some((kind,writer))=[("registry",&row["version"]),("standing",&row["standing"]["version"])].into_iter().find_map(|(kind,version)|foreign(version).map(|writer|(kind,writer))){
            if fresh&&row["directory"]==directory&&alive(pid,number(&row["startMs"]),&mut starts){*foreigners.entry((kind,writer)).or_insert(0u64)+=1;}
            continue;
        }
        if row["version"]!=1||row["directory"]!=directory||!row["holds"].is_array()||!row["waits"].is_array()
            ||row["standing"]["version"]!=1||!row["updatedAtMs"].is_number()||now.saturating_sub(number(&row["updatedAtMs"]))>300_000
            ||!alive(pid,number(&row["startMs"]),&mut starts){continue;}
        if let Some(address)=row["session"].as_str(){
            if let Some(agent)=session_store::address_parts(address).and_then(|(tree,id)|session_store::read(&sessions,tree,id)).and_then(|found|found["agent"]["id"].as_str().map(str::to_owned)){
                agents.insert(address.to_owned(),agent);
            }
        }
        let started=number(&row["startedAtMs"]);
        let request=base.join(text(&policy["yield"]["directory"])).join(format!("{pid}-{started}.json"));
        if let Some(request)=document(&request) {
            if let Some(writer)=foreign(&request["version"]){*foreigners.entry(("yield",writer)).or_insert(0u64)+=1;}
            if request["version"]==1&&number(&request["holderPid"])==pid&&number(&request["holderStartedAtMs"])==started
                &&matches!(text(&request["reason"]),"stuck"|"stale")&&request["requesterStartedAtMs"].is_u64()&&request["atMs"].is_u64()
                &&request["resource"].is_string()&&request["requesterComponents"].is_object()
                &&now.saturating_sub(number(&request["atMs"]))<=number(&policy["yield"]["requestMaximumAgeMilliseconds"])
                &&alive(number(&request["requesterPid"]),0,&mut starts){requests.insert(pid,request);}
        }
        entries.push(row);
    }
    if entries.iter().map(|row| array(&row["holds"]).len()+array(&row["waits"]).len()).sum::<usize>()>MAX_ROWS {return None;}
    let mut tickets=Vec::new();
    let lease_directory=Path::new(directory);
    let maximum=number(&STATUS["definitions"]["Protocol"]["const"]["maximumQueueEntries"]) as usize;
    for name in names(lease_directory,cancelled)?.into_iter().filter(|name|name.strip_suffix(".queue").is_some_and(|hash|hash.len()==64&&hash.bytes().all(|byte|byte.is_ascii_digit()||matches!(byte,b'a'..=b'f')))).take(maximum){
        let dir=lease_directory.join(&name);
        if !dir.symlink_metadata().is_ok_and(|info|info.is_dir()&&!info.is_symlink()){continue;}
        for ticket in names(&dir,cancelled)? {
            if cancelled()||tickets.len()>=MAX_ROWS{return None;}
            let Some(at)=ticket_time(&ticket) else{continue;};
            let Some(row)=document(&dir.join(ticket))else{continue;};
            if !matches!(text(&row["mode"]),"shared"|"exclusive")||!row["pid"].is_u64(){continue;}
            tickets.push(Ticket{hash:name[..64].to_owned(),pid:number(&row["pid"]),at,shared:row["mode"]=="shared"});
        }
    }
    let mut history:HashMap<String,Vec<f64>>=HashMap::new();
    if !entries.is_empty() {
        let (bytes,cut)=tail(&base.join(text(&policy["history"]["file"])),cancelled)?;
        if cut { return None; }
        for line in bytes.split(|byte|*byte==b'\n').filter_map(|line|serde_json::from_slice::<Value>(line).ok()){
            if cancelled(){return None;}
            if let (Some(key),Some(ms))=(line["key"].as_str(),line["ms"].as_f64()){history.entry(key.to_owned()).or_default().push(ms);}
        }
    }
    let mut violations=Vec::new();
    if limit>0 {
        let (bytes, cut)=tail(&base.join("violations.jsonl"),cancelled)?;
        let mut lines=bytes.rsplit(|byte|*byte==b'\n');
        for _ in 0..limit.saturating_add(1) {
            if cancelled(){return None;}
            let Some(line)=lines.next()else{if cut{return None;}break;};
            if let Ok(value)=serde_json::from_slice::<Value>(line){
                if value["version"]==1{violations.push(value);}
                else if let Some(writer)=foreign(&value["version"]){*foreigners.entry(("violation",writer)).or_insert(0u64)+=1;}
            }
        }
        violations.truncate(limit);
        violations.reverse();
    }
    Some(Snapshot{directory:directory.to_owned(),now,entries,tickets,violations,incompatible:incompatible(foreigners),history,requests,agents,bound:None})
}
