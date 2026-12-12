//! 📈 Reads the host-local Cargo memory peak ledger for native status.

use semio_framework_hash::sha256_hex;
use serde_json::{Value,json};
use std::{fs,path::{Path,PathBuf},sync::LazyLock};

pub(super) static SCHEMA:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("🧬️schema/🔣️.json")).unwrap());
static DISK:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("../💽️disk-reservations/🔣️.json")).unwrap());

fn files(path:&Path)->Vec<(String,PathBuf)> {
    let mut entries:Vec<_>=fs::read_dir(path).into_iter().flatten().filter_map(Result::ok)
        .filter_map(|entry|Some((entry.file_name().into_string().ok()?,entry.path()))).collect();
    entries.sort_unstable_by(|left,right|left.0.cmp(&right.0));
    entries
}

fn hex(text:&str,length:usize)->bool {
    text.len()==length&&text.bytes().all(|byte|byte.is_ascii_digit()||(b'a'..=b'f').contains(&byte))
}

fn sample_name(name:&str)->bool {
    let Some((time,id))=name.strip_suffix(".json").and_then(|stem|stem.split_once('-')) else{return false};
    time.len()==16&&time.bytes().all(|byte|byte.is_ascii_digit())&&hex(id,16)
}

fn matches_target(target:&Value,folder:&str)->bool {
    let key=json!([target["scope"],target["kind"],target["profile"],target["packages"],target["selection"]]);
    sha256_hex(key.to_string().as_bytes()).starts_with(folder)
}

/// 📋 Collects the newest peaks for each target and computes the nearest-rank reservation.
pub(super) fn estimates(
    directory:&Path,
    cancelled:&dyn Fn()->bool,
    read_sample:&dyn Fn(&Path,&Value,&Value)->Option<Value>,
)->Option<Vec<Value>> {
    let policy=&SCHEMA["definitions"]["Policy"]["const"];
    let setting=|key:&str|policy[key].as_u64().unwrap() as usize;
    let root=directory.join(DISK["directory"].as_str().unwrap()).join(policy["ledgerDirectory"].as_str().unwrap());
    let mut estimates=Vec::new();
    for (name,folder) in files(&root).into_iter().filter(|(name,_)|hex(name,32)){
        if cancelled(){return None;}
        let mut peaks=Vec::new();
        let mut target=Value::Null;
        for (_,path) in files(&folder).into_iter().rev().filter(|(name,_)|sample_name(name)).take(setting("historyKeep")){
            let Some(row)=read_sample(&path,&SCHEMA["definitions"]["Sample"],&SCHEMA) else{continue};
            if !matches_target(&row["target"],&name){continue;}
            let Some(peak)=row["peakMegabytes"].as_u64() else{continue};
            if peaks.is_empty(){target=row["target"].clone();}
            peaks.push(peak as usize);
        }
        if peaks.is_empty(){continue;}
        peaks.sort_unstable();
        let p90=peaks[(peaks.len()*setting("percentile")).div_ceil(100)-1];
        let margin=setting("minimumMarginMegabytes").max((p90*setting("marginPercent")).div_ceil(100));
        estimates.push(json!({"target":target,"samples":peaks.len(),"p90Megabytes":p90,"reservedMegabytes":p90+margin}));
    }
    Some(estimates)
}
