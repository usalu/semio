//! 📈️ Reads bounded current peak and prediction observations in one pass.

use super::{policy,inventory,report::{field,number},store_gate};
use serde_json::Value;
use std::{collections::HashMap,fs,io::{BufRead,BufReader,Read},path::{Path,PathBuf},sync::LazyLock};

static LEARNED_PEAKS:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📒️learned-peaks/🧬️schema/🔣️.json")).unwrap());

pub(super) fn admission()->&'static Value{&LEARNED_PEAKS["definitions"]["LearnedPeaksPolicyV1"]["const"]}

fn time(value:&Value,now:u64)->Option<f64> {
    let at=value.as_f64().or_else(||value.as_str()?.parse().ok()).unwrap_or_default();
    (now as f64-at<=(number(&policy()["memory"]["maximumAgeDays"])*86_400_000) as f64).then_some(at)
}

#[derive(Clone)]
pub(super) struct Peak {pub megabytes:f64,pub origin:String,pub at:f64,pub wall:Option<f64>}

#[derive(Clone,Copy)]
pub(super) struct Record {pub megabytes:f64,pub lines:f64,pub at:f64}

#[derive(Default)]
pub(super) struct Observations {
    pub peaks:HashMap<String,Peak>,
    pub recent:HashMap<(String,bool),Vec<Record>>,
}

fn remember(peaks:&mut HashMap<String,Peak>,unit:&str,raw:f64,origin:&str,at:f64,wall:Option<f64>){
    if peaks.get(unit).is_none_or(|peak|raw>peak.megabytes){
        peaks.insert(unit.to_owned(),Peak{megabytes:round(raw),origin:origin.into(),at,wall});
    }
}

pub(super) fn round(value:f64)->f64 {(value+0.5).floor()}

fn directory(root:&Path,parts:&Value)->PathBuf {
    parts.as_array().into_iter().flatten().fold(root.to_path_buf(),|path,part|path.join(field(part)))
}

fn read_json(path:&Path,maximum:u64)->Option<Value> {
    let file=inventory::open_file(path,maximum)?;
    let mut bytes=Vec::new();
    file.take(maximum+1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64>maximum{return None;}
    serde_json::from_slice(&bytes).ok()
}

fn memory_units(root:&Path,now:u64)->HashMap<String,Peak>{
    let rules=&policy()["store"];
    let directory=directory(root,&rules["directory"]);
    let mut paths:Vec<_>=fs::read_dir(directory).into_iter().flatten().filter_map(Result::ok)
        .filter_map(|entry|Some((entry.file_name().to_str()?.to_owned(),entry.path().join(field(&rules["memoryFile"]))))).collect();
    paths.sort_by(|(a,_),(b,_)|a.encode_utf16().cmp(b.encode_utf16()));
    let workers=std::thread::available_parallelism().map_or(1,usize::from).min(4);
    let length=paths.len().div_ceil(workers).max(1);
    std::thread::scope(|scope|{
        let readers:Vec<_>=paths.chunks(length).map(|paths|scope.spawn(move||memory_pages(paths,now))).collect();
        let mut peaks=HashMap::new();
        for (unit,raw,origin,at) in readers.into_iter().filter_map(|reader|reader.join().ok()).flatten(){
            remember(&mut peaks,&unit,raw,origin,at,None);
        }
        peaks
    })
}

fn memory_pages(paths:&[(String,PathBuf)],now:u64)->Vec<(String,f64,&str,f64)>{
    let mut peaks=Vec::new();
    for (origin,path) in paths {
        let Some(value)=read_json(path,8<<20)else{continue};
        for alarm in value["lastAlarms"].as_array().into_iter().flatten(){
            let (Some(raw),Some(at))=(alarm["megabytes"].as_f64(),time(&alarm["atMs"],now))else{continue};
            let owner=field(&alarm["owner"]);
            let named=owner.match_indices("--crate-name").find_map(|(at,label)|{
                let rest=&owner[at+label.len()..];
                let trimmed=rest.trim_start_matches(super::rust_probes::whitespace);
                if rest==trimmed{return None;}
                let count=trimmed.bytes().take_while(|byte|byte.is_ascii_alphanumeric()||*byte==b'_').count();
                (count>0).then(||&trimmed[..count])
            });
            let unit=named.unwrap_or_else(||field(&alarm["ceiling"]["unit"]).split('|').next().unwrap_or_default());
            if !unit.is_empty(){peaks.push((unit.to_owned(),raw,origin.as_str(),at));}
        }
    }
    peaks
}

pub(super) fn fleet(root:&Path,environment:&dyn Fn(&str)->Option<String>,now:u64,cancelled:&dyn Fn()->bool)->(HashMap<String,Peak>,Option<&'static str>){
    let Some(machine)=super::change_journal::machine(root,environment)else{return (HashMap::new(),Some("unconfigured"));};
    let path=machine.store;
    let access=store_gate::probe_observed(&path,Some(cancelled));
    if access!="ok" {return (HashMap::new(),Some(access));}
    match store_gate::read_observed(Some(cancelled),move||memory_units(&path,now)) {
        Some(peaks)=>(peaks,None),None=>(HashMap::new(),Some("stalled")),
    }
}

pub(super) fn merge_telemetry(root:&Path,now:u64,mut peaks:HashMap<String,Peak>,cancelled:&dyn Fn()->bool)->Option<Observations>{
    let rules=&policy()["telemetry"];
    let prefix=field(&rules["prefix"]);
    let suffix=field(&rules["suffix"]);
    let maximum=number(&rules["maximumBytes"]);
    let directory=directory(root,&rules["directory"]);
    let window=number(&admission()["window"]) as usize;
    let mut recent=HashMap::<(String,bool),Vec<Record>>::new();
    let mut entries:Vec<_>=fs::read_dir(directory).into_iter().flatten().filter_map(Result::ok)
        .filter_map(|entry|{
            let name=entry.file_name().to_str()?.to_owned();
            (!name.strip_prefix(prefix)?.strip_suffix(suffix)?.is_empty()).then_some((name,entry.path()))
        }).collect();
    entries.sort_by(|(a,_),(b,_)|a.encode_utf16().cmp(b.encode_utf16()));
    for (_,path) in entries {
        if cancelled(){return None;}
        let Some(file)=inventory::open_file(&path,maximum)else{continue};
        let mut reader=BufReader::new(file.take(maximum));
        let mut buffer=Vec::new();
        loop {
            if cancelled(){return None;}
            buffer.clear();
            if !reader.read_until(b'\n',&mut buffer).is_ok_and(|size|size>0){break;}
            let Ok(row)=serde_json::from_slice::<Value>(&buffer)else{continue};
            if row["pressured"]!=false || row["peakChargedBytes"].as_u64().is_none(){continue;}
            let (Some(bytes),Some(at))=(row["peakRssBytes"].as_f64(),time(&row["atMs"],now))else{continue};
            let mut key=field(&row["key"]).split('|');
            let head=key.next().unwrap_or_default();
            let unit=head.split('@').nth(1).unwrap_or(head);
            if unit.is_empty(){continue;}
            let megabytes=round(bytes/1_048_576.);
            remember(&mut peaks,unit,megabytes,"telemetry",at,row["wallMs"].as_f64());
            if let Some(lines)=row["lines"].as_f64(){
                let wasm=key.next().unwrap_or_default().starts_with(field(&policy()["predict"]["wasmPrefix"]));
                let records=recent.entry((unit.to_owned(),wasm)).or_default();
                let index=records.partition_point(|record|record.at<=at);
                records.insert(index,Record{megabytes,lines,at});
                if records.len()>window{records.remove(0);}
            }
        }
    }
    Some(Observations{peaks,recent})
}
