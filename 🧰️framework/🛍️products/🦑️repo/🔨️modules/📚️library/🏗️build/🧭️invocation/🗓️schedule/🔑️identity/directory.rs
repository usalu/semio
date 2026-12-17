//! 🌳️ Observes scheduler input metadata before producing a shareable identity.
use semio_framework_hash::{hex_lower,Sha256};
use serde_json::Value;
use std::{fs,io,path::Path,sync::LazyLock,time::{SystemTime,UNIX_EPOCH}};

pub(super) const SCHEDULER:&str=include_str!("../../../🗓️scheduler/🧬️schema/🔣️.json");
static POLICY:LazyLock<Value>=LazyLock::new(||serde_json::from_str::<Value>(SCHEDULER).unwrap()["definitions"]["Policy"]["const"].take());

fn milliseconds(time:SystemTime)->i128{
    match time.duration_since(UNIX_EPOCH){
        Ok(duration)=>duration.as_millis() as i128,
        Err(error)=>-(error.duration().as_nanos().div_ceil(1_000_000) as i128),
    }
}

fn collect(directory:&Path,policy:&Value,limit:usize,cancelled:&dyn Fn()->bool,progress:&mut dyn FnMut(usize))->io::Result<Option<Vec<String>>>{
    let root=directory.to_str().ok_or(io::ErrorKind::InvalidData)?;
    let mut pending=vec![directory.to_owned()];
    let mut rows=Vec::new();
    let mut visited=0;
    while let Some(directory)=pending.pop(){
        if cancelled(){return Err(io::ErrorKind::Interrupted.into());}
        for entry in fs::read_dir(directory)?{
            if cancelled(){return Err(io::ErrorKind::Interrupted.into());}
            if visited>=limit{return Ok(None);}
            visited+=1;
            if visited%256==0{progress(visited);}
            let entry=entry?;
            let name=entry.file_name();
            let name=name.to_str().ok_or(io::ErrorKind::InvalidData)?;
            if policy["fingerprintSkips"].as_array().unwrap().iter().any(|entry|entry==name)||policy["fingerprintSkipPrefixes"].as_array().unwrap().iter().any(|prefix|name.starts_with(prefix.as_str().unwrap())){continue;}
            let path=entry.path();
            if entry.file_type()?.is_dir(){pending.push(path);continue;}
            let metadata=fs::symlink_metadata(&path)?;
            let suffix=path.to_str().and_then(|path|path.get(root.len()..)).ok_or(io::ErrorKind::InvalidData)?;
            rows.push(format!("{suffix}\0{}\0{}",metadata.len(),milliseconds(metadata.modified()?)));
        }
    }
    rows.sort_unstable_by(|left,right|left.encode_utf16().cmp(right.encode_utf16()));
    Ok(Some(rows))
}

/// 🎟️ Caps preparation at the smaller of the execution budget and the authored observation budget.
pub fn fingerprint_reservation(asked: Option<u64>) -> Option<u64> {
    let required = POLICY["fingerprintMegabytes"].as_u64()?;
    (required > 0).then(|| required.min(asked.unwrap_or(required).max(1)))
}

fn entry_budget(megabytes: u64) -> usize {
    let rows = u128::from(POLICY["fingerprintEntries"].as_u64().unwrap());
    let full = u128::from(fingerprint_reservation(None).unwrap());
    (rows * u128::from(megabytes) / full).max(1).min(usize::MAX as u128) as usize
}

/// 🌳 Computes a shareable directory fingerprint while a verified preparation booking can fund it.
pub fn fingerprint(directory:&Path,nonce:&str,requested:u64,reserved:Option<u64>,cancelled:&dyn Fn()->bool,progress:&mut dyn FnMut(usize))->io::Result<Option<String>>{
    if cancelled(){return Err(io::ErrorKind::Interrupted.into());}
    if fingerprint_reservation(Some(requested))!=Some(requested) || !reserved.is_some_and(|paid|paid>=requested){return Ok(None);}
    observed_fingerprint(directory,nonce,entry_budget(requested),cancelled,progress).map(Some)
}

fn observed_fingerprint(directory:&Path,nonce:&str,limit:usize,cancelled:&dyn Fn()->bool,progress:&mut dyn FnMut(usize))->io::Result<String>{
    let rows=match collect(directory,&POLICY,limit,cancelled,progress){
        Ok(Some(rows))=>rows,Ok(None)=>return Ok(format!("unbounded:{nonce}")),
        Err(error) if error.kind()==io::ErrorKind::Interrupted=>return Err(error),
        Err(_)=>return Ok(format!("unreadable:{nonce}")),
    };
    if cancelled(){return Err(io::ErrorKind::Interrupted.into());}
    let mut hash=Sha256::default();
    hash.update(directory.to_str().ok_or(io::ErrorKind::InvalidData)?.as_bytes());
    hash.update(b"\n");
    for (index,row) in rows.into_iter().enumerate(){
        if index%256==0 && cancelled(){return Err(io::ErrorKind::Interrupted.into());}
        if index>0{hash.update(b"\n");}
        hash.update(row.as_bytes());
    }
    Ok(hex_lower(&hash.finalize()))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
