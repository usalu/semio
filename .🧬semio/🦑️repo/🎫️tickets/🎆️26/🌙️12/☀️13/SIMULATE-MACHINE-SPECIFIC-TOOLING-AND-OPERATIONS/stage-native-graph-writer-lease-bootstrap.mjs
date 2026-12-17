import assert from "node:assert/strict";const root="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🔒️custody/",files=new Map(),once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,b)};async function edit(part,fn){let p=root+part,b=await Bun.file(p).text();files.set(p,[b,fn(b)])}
await edit("budget.rs",s=>{s=s.replaceAll("JournalCustody::Snapshot, body)","JournalCustody::Snapshot, false, body)").replaceAll("JournalCustody::Snapshot, |read|","JournalCustody::Snapshot, false, |read|");s=once(s,"cancelled: &dyn Fn() -> bool, progress: &dyn Fn(&str), settled_boot: bool, charge:Charge, journal:JournalCustody,","cancelled: &dyn Fn() -> bool, progress: &dyn Fn(&str), settled_boot: bool, charge:Charge, journal:JournalCustody, writer_bootstrap:bool,");return once(s,"progress, settled_boot, body)?;","progress, settled_boot, writer_bootstrap, body)?;")});
await edit("report.rs",s=>once(s,"Charge::Diagnostics,crate::JournalCustody::Held,|store|","Charge::Diagnostics,crate::JournalCustody::Held,false,|store|"));
await edit("generation_writer.rs",s=>once(s,"Charge::Graph, JournalCustody::Held, |store|","Charge::Graph, JournalCustody::Held, true, |store|"));
await edit("request.rs",s=>{s=once(s,"progress: &dyn Fn(&str), settled_boot: bool, body: impl FnOnce(&GraphStoreRead<'_>)","progress: &dyn Fn(&str), settled_boot: bool, writer_bootstrap: bool, body: impl FnOnce(&GraphStoreRead<'_>)");const a="        let store = GraphStoreRequest { backend, image: &graph_image, namespace, filesystem_bytes: graph.filesystem_bytes,";s=once(s,a,"        if writer_bootstrap {if !matches!(charge,Charge::Graph){return Err(GraphReservationError::Invalid);}bootstrap_graph_writer_resources(namespace,&graph_image,backend,graph.filesystem_bytes,graph.capacity_bytes,deadline,cancelled)?;}\n"+a);const marker="pub(crate) fn read_budgeted_repository_charge<R>";const block=`fn with_writer_resource<R>(namespace:&Path,resource:&str,deadline:Instant,cancelled:&dyn Fn()->bool,body:impl FnOnce()->Result<R,GraphReservationError>)->Result<R,GraphReservationError>{
    use semio_framework_process_lease_transaction::{database_path,LeaseWriteTransaction};
    let path=database_path(namespace,resource).map_err(refusal)?;
    let stopped=||cancelled()||Instant::now()>=deadline;
    loop {if stopped(){return Err(GraphReservationError::Cancelled)}match std::fs::symlink_metadata(&path){Ok(_)=>break,Err(e) if e.kind()==std::io::ErrorKind::NotFound=>(),Err(_)=>return Err(GraphReservationError::Unavailable(semio_framework_repo_cache_store::UnavailableCheck::LeaseTransaction))}match LeaseWriteTransaction::try_create_new(namespace,resource,&stopped){Ok(Some(hold))=>{if !hold.original(){return Err(GraphReservationError::Changed)}let value=body()?;if !hold.original(){return Err(GraphReservationError::Changed)}return Ok(value)},Ok(None)=>break,Err(LeaseTransactionError::Busy)=>std::thread::sleep(Duration::from_millis(10)),Err(e)=>return Err(refusal(e))}}
    let queue=Queue{directory:namespace,owner:format!("graph-bootstrap-{}",SERIAL.fetch_add(1,Ordering::Relaxed)),cancelled:&stopped,progress:&|_|{}};
    queue.with_read(resource,|hold|{if !hold.covers(namespace,resource){return Err(GraphReservationError::Changed)}let value=body()?;if !hold.covers(namespace,resource){return Err(GraphReservationError::Changed)}Ok(value)})
}
fn bootstrap_graph_writer_resources(namespace:&Path,image:&Path,backend:GraphStoreBackend,filesystem:u64,capacity:u64,deadline:Instant,cancelled:&dyn Fn()->bool)->Result<(),GraphReservationError>{
    let keys=crate::GraphStoreLeaseKeys::for_image(image)?;let missing=|resource:&str|->Result<bool,GraphReservationError>{let p=semio_framework_process_lease_transaction::database_path(namespace,resource).map_err(refusal)?;match std::fs::symlink_metadata(p){Ok(_)=>Ok(false),Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(true),Err(_)=>Err(GraphReservationError::Unavailable(semio_framework_repo_cache_store::UnavailableCheck::LeaseTransaction))}};
    if !missing(keys.image())?&&!missing(keys.mapping())?{return Ok(())}
    with_namespace_identity(namespace,cancelled,||{
        let publish=|recheck:&dyn Fn()->Result<(),GraphReservationError>|{
            with_writer_resource(namespace,keys.image(),deadline,cancelled,||
                with_writer_resource(namespace,keys.mapping(),deadline,cancelled,recheck))
        };
        match backend {
            GraphStoreBackend::Directory=>{
                let observed=semio_framework_repo_cache_store::DirectoryAttachment::observe(image,filesystem,capacity,cancelled)?;
                publish(&||{observed.recheck(cancelled)?;Ok(())})
            },
            #[cfg(target_os="macos")]
            GraphStoreBackend::Mounted=>{
                let observed=semio_framework_repo_cache_store::MountedGraphAttachment::observe(image,filesystem,capacity,deadline,cancelled)?;
                publish(&||{observed.recheck(deadline,cancelled)?;Ok(())})
            },
            #[cfg(not(target_os="macos"))]
            GraphStoreBackend::Mounted=>Err(GraphReservationError::Unsupported),
        }
    })
}

`;return once(s,marker,block+marker)});
const request=root+"request.rs",entry=files.get(request);assert(entry);entry[1]+=`
#[cfg(test)]
mod writer_bootstrap_tests {
 use super::*;use semio_framework_process_lease_transaction::{database_path,LeaseWriteTransaction};use std::sync::{Arc,Barrier};
 fn seed(directory:&Path,resource:&str,catalog:bool){let rules:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🧬️schema/📜️ticket.json")).unwrap();let policy=&rules["definitions"]["RetirementPolicy"]["properties"];let db=rusqlite::Connection::open(database_path(directory,resource).unwrap()).unwrap();db.pragma_update(None,"application_id",policy["applicationId"]["const"].as_i64().unwrap()).unwrap();db.execute_batch(policy["tableSql"]["const"].as_str().unwrap()).unwrap();db.execute("INSERT INTO semio_resource_lease VALUES(1,1,?1)",[resource]).unwrap();if catalog{let schema:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/♻️retirement/🧭️continuation/🧬️schema/🔣️.json")).unwrap();db.execute_batch(schema["definitions"]["Policy"]["const"]["tableSql"].as_str().unwrap()).unwrap();db.execute_batch("INSERT INTO semio_resource_retirement VALUES(1,''),(2,'')").unwrap();}}
 #[test]
 fn writer_initializes_missing_resource_without_replacing_present_files(){
  let base=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);let path=base.join(format!("graph-bootstrap-{}",std::process::id()));std::fs::create_dir(&path).unwrap();let stop=||false;std::fs::create_dir(path.join("claims")).unwrap();seed(&path,"resource-directory-admission:v1",false);seed(&path.join("claims"),"resource-directory-admission:v1",false);seed(&path,"resource-retirement-catalog:v2",true);let present=database_path(&path,"present").unwrap();std::fs::write(&present,b"foreign-original").unwrap();assert!(with_writer_resource(&path,"present",Instant::now()+Duration::from_secs(5),&stop,||Ok(())).is_err());assert_eq!(std::fs::read(&present).unwrap(),b"foreign-original");
  let expired=database_path(&path,"expired").unwrap();assert!(matches!(with_writer_resource(&path,"expired",Instant::now(),&stop,||Ok(())),Err(GraphReservationError::Cancelled)));assert!(!expired.exists());
  let barrier=Arc::new(Barrier::new(12));std::thread::scope(|scope|for _ in 0..12{let barrier=barrier.clone();let path=&path;scope.spawn(move||{barrier.wait();with_writer_resource(path,"graph-image",Instant::now()+Duration::from_secs(5),&||false,||Ok(())).unwrap();});});let database=database_path(&path,"graph-image").unwrap();let content=std::fs::read(database).unwrap();assert!(content.starts_with(b"SQLite format 3\\0"));assert!(LeaseWriteTransaction::try_acquire(&path,"graph-image",&stop).unwrap().original());std::fs::remove_dir_all(path).unwrap();
 }
}
`;
for(const[p,[,a]]of files){const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(a),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,p+" "+r.stderr.toString())}export const plannedEdits=[...files].map(([p,[b,a]])=>[p,b,a]);console.log("Native Graph writer-only exact-image lease bootstrap staged.");