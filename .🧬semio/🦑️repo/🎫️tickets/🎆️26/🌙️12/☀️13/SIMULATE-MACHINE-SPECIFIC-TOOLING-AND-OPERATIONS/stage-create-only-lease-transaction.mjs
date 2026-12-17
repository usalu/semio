import assert from "node:assert/strict";const p="🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/writer.rs",before=await Bun.file(p).text(),a="    /// 🪪️ Creates the named resource image when absent and holds its exclusive lock, without any admission.";assert.equal(before.split(a).length,2);const block=`    /// 🌱️ Creates only a genuinely new ordinary resource and holds its original exclusive transaction.
    pub fn try_create_new(directory:&Path,resource:&str,cancelled:&dyn Fn()->bool)->Result<Option<Self>,LeaseTransactionError>{
        if cancelled(){return Err(Cancelled)}let rules=&SCHEMA["definitions"];let catalog=&rules["ClaimRetentionPolicy"]["properties"]["resource"]["const"];if resource==POLICY.admission||catalog==resource{return Err(Invalid)}
        let admission=LeaseReadTransaction::open(directory,&POLICY.admission,cancelled)?;let path=database_path(directory,resource)?;let mut options=std::fs::OpenOptions::new();options.write(true).create_new(true);
        #[cfg(unix)] {use std::os::unix::fs::OpenOptionsExt;options.mode(0o600);}
        let file=match options.open(&path){Ok(file)=>file,Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>return Ok(None),Err(_)=>return Err(Unavailable)};
        let created=semio_framework_filesystem_workspace::EntryFacts::from_handle(&file,"new resource lease").map_err(|_|Unavailable)?;if created.directory||created.link_count()!=1||created.byte_length()!=0{return Err(Invalid)}let identity=created.physical_identity();drop(file);
        if named_identity(&path)?!=identity{return Err(Invalid)}let lock=RangeLock::acquire(&path,true)?;if named_identity(&path)?!=identity||lock.len().map_err(|_|Unavailable)?!=0{return Err(Invalid)}
        let sql=rules["RetirementPolicy"]["properties"]["tableSql"]["const"].as_str().ok_or(Invalid)?;lock.write_image(&lease_file::image(resource,POLICY.application as u32,sql)?).map_err(|_|Unavailable)?;sync_directory(directory);let result=Self{lock,path,identity};if !result.original(){return Err(Invalid)}if cancelled(){return Err(Cancelled)}drop(admission);Ok(Some(result))
    }

`;let after=before.replace(a,block+a);after+=`
#[cfg(test)]
mod create_only_tests {
 use super::*;use std::sync::{Arc,Barrier};
 #[test]
 fn creates_once_without_replacing_initialized_or_malformed_files(){
  let base=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);let path=base.join(format!("create-only-{}",std::process::id()));std::fs::create_dir(&path).unwrap();let stop=||false;drop(LeaseWriteTransaction::try_acquire(&path,"prime",&stop).unwrap());
  for (resource,bytes) in [("empty",&b""[..]),("malformed",&b"foreign"[..])] {let file=database_path(&path,resource).unwrap();std::fs::write(&file,bytes).unwrap();assert!(LeaseWriteTransaction::try_create_new(&path,resource,&stop).unwrap().is_none());assert_eq!(std::fs::read(file).unwrap(),bytes);}
  let valid=LeaseWriteTransaction::try_create_new(&path,"valid",&stop).unwrap().unwrap();assert!(valid.original());drop(valid);let file=database_path(&path,"valid").unwrap();let saved=std::fs::read(&file).unwrap();assert!(LeaseWriteTransaction::try_create_new(&path,"valid",&stop).unwrap().is_none());assert_eq!(std::fs::read(file).unwrap(),saved);
  let barrier=Arc::new(Barrier::new(8));let winners=std::sync::atomic::AtomicUsize::new(0);std::thread::scope(|scope|for _ in 0..8{let barrier=barrier.clone();let path=&path;let winners=&winners;scope.spawn(move||{barrier.wait();match LeaseWriteTransaction::try_create_new(path,"concurrent",&||false){Ok(Some(held))=>{assert!(held.original());winners.fetch_add(1,std::sync::atomic::Ordering::SeqCst);},Ok(None)=>(),Err(Busy)=>(),other=>panic!("unexpected create result: {:?}",other.err())}});});assert_eq!(winners.load(std::sync::atomic::Ordering::SeqCst),1);let held=LeaseWriteTransaction::try_acquire(&path,"concurrent",&stop).unwrap();assert!(held.original());drop(held);std::fs::remove_dir_all(path).unwrap();
 }
}
`;let r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,r.stderr.toString());export const plannedEdits=[[p,before,after]];console.log("Create-only lease transaction and native race laws staged.");