//! 🔎️ Walks and records deep measurements outside lease-guarded image partitions.

use super::{check, read_sizes, Measured, ProbeError, SizeRecord, PARTITIONS, RUNTIME};
use semio_framework_filesystem_workspace::Workspace;
use serde::Serialize;
use std::{collections::BTreeMap, path::Path, time::{Duration,Instant}};

pub(super) fn overlaps_image(workspace:&Path,path:&Path)->bool {
    PARTITIONS.values().any(|partition|{
        let image=workspace.join(&partition.directory);
        image.starts_with(path)||path.starts_with(image)
    })
}

pub(super) struct Walk<'a> {
    workspace:&'a Path,
    cancelled:&'a dyn Fn()->bool,
    progress:&'a dyn Fn(&str,u64),
    last:Option<Instant>,
    at_ms:u64,
    fresh:BTreeMap<String,SizeRecord>,
}

impl<'a> Walk<'a> {
    pub fn new(workspace:&'a Path,cancelled:&'a dyn Fn()->bool,progress:&'a dyn Fn(&str,u64),at_ms:u64)->Self {
        Self{workspace,cancelled,progress,last:None,at_ms,fresh:BTreeMap::new()}
    }

    fn tick(&mut self, stage:&str, entries:u64)->Result<(),ProbeError> {
        check(self.cancelled)?;
        let interval=Duration::from_millis(RUNTIME["progressIntervalMs"].as_u64().unwrap());
        let now=Instant::now();
        if self.last.is_none_or(|last|now.duration_since(last)>=interval) {
            (self.progress)(stage,entries);
            self.last=Some(now);
        }
        check(self.cancelled)
    }

    pub fn measure(&mut self,key:&str,paths:&[std::path::PathBuf])->Result<(bool,Measured,u64),ProbeError> {
        if paths.iter().any(|path|overlaps_image(self.workspace,path)) { return Err(ProbeError::Unavailable); }
        let mut present=false;
        let (mut bytes,mut entries,mut partial)=(0_u64,0_u64,false);
        for path in paths {
            let (found,size,count,dropped)=self.visit(path,key)?;
            present|=found;
            bytes=bytes.saturating_add(size);
            entries=entries.saturating_add(count);
            partial|=dropped;
        }
        if present { self.fresh.insert(key.to_owned(),SizeRecord{used_bytes:bytes,partial,at_ms:self.at_ms}); }
        Ok((present,Measured{used_bytes:present.then_some(bytes),partial,source:if present{"walked"}else{"unknown"},recorded_at_ms:None},entries))
    }

    pub fn publish(&self,size_file:&Path)->Result<(),ProbeError> {
        check(self.cancelled)?;
        if self.fresh.is_empty() { return Ok(()); }
        let Some(relative)=size_file.strip_prefix(self.workspace).ok().and_then(Path::to_str) else { return Err(ProbeError::Unavailable); };
        let mut records=read_sizes(size_file);
        records.extend(self.fresh.iter().map(|(key,value)|(key.clone(),value.clone())));
        let mut newest:Vec<_>=records.into_iter().collect();
        newest.sort_unstable_by(|(a,left),(b,right)|right.at_ms.cmp(&left.at_ms).then_with(||a.encode_utf16().cmp(b.encode_utf16())));
        newest.truncate(RUNTIME["maximumSizeRecords"].as_u64().unwrap() as usize);
        let records:BTreeMap<_,_>=newest.into_iter().collect();
        #[derive(Serialize)]
        struct Ledger {version:u8,records:BTreeMap<String,SizeRecord>}
        let mut bytes=Vec::new();
        let formatter=serde_json::ser::PrettyFormatter::with_indent(b" ");
        if (Ledger{version:1,records}).serialize(&mut serde_json::Serializer::with_formatter(&mut bytes,formatter)).is_err() { return Ok(()); }
        bytes.push(b'\n');
        if let Ok(workspace)=Workspace::new(self.workspace) { let _=workspace.publish_artifacts(&[(relative,&bytes)],self.cancelled); }
        check(self.cancelled)
    }
}

#[cfg(unix)]
impl Walk<'_> {
    fn visit(&mut self,path:&Path,stage:&str)->Result<(bool,u64,u64,bool),ProbeError> {
        use std::{collections::BTreeSet,fs,io::ErrorKind,os::unix::fs::MetadataExt};
        self.tick(stage,0)?;
        let first = match path.symlink_metadata() {
            Ok(first)=>first,
            Err(error) if error.kind()==ErrorKind::NotFound=>return Ok((false,0,0,false)),
            Err(_)=>return Err(ProbeError::Unavailable),
        };
        let allocated=|facts:&fs::Metadata|if facts.blocks()==0{facts.len()}else{facts.blocks().saturating_mul(512)};
        if !first.is_dir() { return Ok((true,if first.is_symlink(){0}else{allocated(&first)},1,false)); }
        if path.canonicalize().ok().as_deref()!=Some(path) { return Err(ProbeError::Unavailable); }
        let device=first.dev();
        let limit=RUNTIME["statusEntriesPerTarget"].as_u64().unwrap();
        let batch=RUNTIME["checkEvery"].as_u64().unwrap();
        let mut pending=vec![(path.to_owned(),first.ino())];
        let mut seen=BTreeSet::new();
        let (mut bytes,mut entries,mut partial)=(0_u64,0_u64,false);
        while let Some((directory,inode))=pending.pop() {
            self.tick(stage,entries)?;
            match directory.symlink_metadata() {
                Ok(facts) if facts.is_dir()&&facts.dev()==device&&facts.ino()==inode=>{},
                Ok(_) => return Err(ProbeError::Unavailable),
                Err(error) if matches!(error.kind(),ErrorKind::NotADirectory|ErrorKind::NotFound)=>continue,
                Err(error) if error.kind()==ErrorKind::PermissionDenied=>{partial=true;continue;},
                Err(_)=>return Err(ProbeError::Unavailable),
            }
            let listed=match fs::read_dir(&directory) {
                Ok(listed)=>listed,
                Err(error) if matches!(error.kind(),ErrorKind::NotADirectory|ErrorKind::NotFound)=>continue,
                Err(error) if error.kind()==ErrorKind::PermissionDenied=>{partial=true;continue;},
                Err(_)=>return Err(ProbeError::Unavailable),
            };
            for entry in listed {
                if entries%batch==0 { self.tick(stage,entries)?; }
                entries+=1;
                if entries>limit { return Ok((true,bytes,entries,true)); }
                let Ok(entry)=entry else { partial=true; continue; };
                let facts=match entry.path().symlink_metadata() {
                    Ok(facts)=>facts,
                    Err(error) if error.kind()==ErrorKind::NotFound=>continue,
                    Err(_)=>{partial=true;continue;},
                };
                if facts.dev()!=device { return Err(ProbeError::Unavailable); }
                if facts.is_dir() { pending.push((entry.path(),facts.ino())); continue; }
                if facts.is_symlink() || facts.nlink()>1 && !seen.insert((facts.dev(),facts.ino())) { continue; }
                bytes=bytes.saturating_add(allocated(&facts));
            }
            if !directory.symlink_metadata().is_ok_and(|facts|facts.is_dir()&&facts.dev()==device&&facts.ino()==inode) { return Err(ProbeError::Unavailable); }
        }
        Ok((true,bytes,entries,partial))
    }
}

#[cfg(not(unix))]
impl Walk<'_> {
    fn visit(&mut self,_:&Path,stage:&str)->Result<(bool,u64,u64,bool),ProbeError> {
        self.tick(stage,0)?;
        Err(ProbeError::Unavailable)
    }
}
