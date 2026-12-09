//! 📊️ Publishes a bounded report through the Original Diagnostics partition and exclusive resource.

use crate::{GraphStoreBackend, GraphStoreRead};
use semio_framework_repo_cache_store::{observation_error, Charge, GraphReservationError};
use semio_framework_filesystem_workspace::{Error, ErrorKind, IndexedRead, Workspace};
use semio_framework_hash::{hex_lower, Sha256, sha256_hex};
use semio_framework_process_lease_transaction::{LeaseTransactionError, LeaseWriteTransaction};
use semio_framework_schema_validator::{JsonBufferBounds, JsonValue, OwnedJsonSchemaValidator, parse_bounded_buffer};
use std::{cell::Cell, os::unix::fs::MetadataExt, path::{Path,PathBuf}, sync::{LazyLock,atomic::{AtomicU64,Ordering}}, time::{Duration,Instant,SystemTime}};

const SCHEMA:&str=include_str!("../../../../../../../🏗️build/📊️reporting/🧬️schema/🔣️.json");
const POLICY:&str=include_str!("../../../../../../../🏗️build/📊️reporting/🔣️policy.json");
const RELATIVE:&str="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📊️reporting/";
static SERIAL:AtomicU64=AtomicU64::new(0);
static CONTRACT:LazyLock<(JsonValue,JsonValue,OwnedJsonSchemaValidator)>=LazyLock::new(|| {
    let decode=|source:&str|parse_bounded_buffer(source,JsonBufferBounds::for_bytes(source.len()),&||false).expect("diagnostic report declaration");
    let schema=decode(SCHEMA);
    let policy=decode(POLICY);
    let rules=OwnedJsonSchemaValidator::compile_value(&schema["definitions"]["Policy"]).expect("diagnostic publication limits");
    rules.validate_value(&policy).expect("current diagnostic policy");
    let names=OwnedJsonSchemaValidator::compile_value(&schema).expect("diagnostic name declaration");
    (schema["definitions"]["Publication"]["const"].clone(),policy,names)
});

use GraphReservationError::{Cancelled,Changed,Invalid,Unavailable,Unsupported};

/// 🚦️ Reports a refused effect and whether subsequent work may safely try the retained owner.
#[derive(Debug)]
pub struct ReportFailure { pub error:GraphReservationError, pub changed:bool }

/// 📣️ Localizes contention from the actual configured report resource.
pub fn report_wait_notice(resource:&str, language:&str) -> Option<&'static str> {
    let rule=&CONTRACT.0;
    if rule["resource"]==resource { rule["wait"][language].as_str() } else { None }
}

/// 📥️ Publishes a validated graph document on the existing diagnostics partition.
pub fn publish_existing_report(workspace:&Path, budget:&Path, backend:GraphStoreBackend, name:&str, document:&[u8], deadline:Instant,
    cancelled:&dyn Fn()->bool, progress:&dyn Fn(&str)) -> Result<PathBuf,ReportFailure> {
    publish_existing_report_guarded(workspace,budget,backend,name,document,deadline,cancelled,progress,&||true)
}

/// 🪢️ Rechecks the producer authority alongside the Diagnostics contract before mutating reports.
pub fn publish_existing_report_guarded(workspace:&Path, budget:&Path, backend:GraphStoreBackend, name:&str, document:&[u8], deadline:Instant,
    cancelled:&dyn Fn()->bool, progress:&dyn Fn(&str), authorized:&dyn Fn()->bool) -> Result<PathBuf,ReportFailure> {
    let changed=Cell::new(false);
    let stopped=||cancelled() || Instant::now()>=deadline;
    let contract=|| {
        if stopped() { return Err(Cancelled); }
        if !authorized() { return Err(Changed); }
        let source=Workspace::new(workspace).map_err(observation_error)?;
        for (path,expected) in [("🧬️schema/🔣️.json",SCHEMA),("🔣️policy.json",POLICY)] {
            let mut observed=Vec::new();
            source.observe_bytes(&format!("{RELATIVE}{path}"),expected.len() as u64,&stopped,&mut |part|observed.extend_from_slice(part)).map_err(observation_error)?;
            if observed!=expected.as_bytes() { return Err(Changed); }
        }
        Ok(())
    };
    let result=(|| {
        contract()?;
        let report=crate::budget::read_repository_charge(budget,backend,deadline,&stopped,progress,true,Charge::Diagnostics,crate::JournalCustody::Held,|store|
            publish(store,name,document,&stopped,progress,&changed,&contract))?;
        contract()?;
        Ok(report)
    })();
    result.map_err(|error|ReportFailure {error,changed:changed.get()})
}

/// 🔖️ Checks a diagnostics destination against the authored publication schema.
pub fn report_name(name:&str) -> bool { CONTRACT.2.validate_value(&name.into()).is_ok() }

fn writer(store:&GraphStoreRead<'_>, resource:&str, cancelled:&dyn Fn()->bool, progress:&dyn Fn(&str)) -> Result<LeaseWriteTransaction,GraphReservationError> {
    let mut last=None;
    loop {
        if cancelled() { return Err(Cancelled); }
        match LeaseWriteTransaction::try_acquire(store.lease_namespace(),resource,cancelled) {
            Ok(transaction)=>return Ok(transaction),
            Err(LeaseTransactionError::Busy)=>{
                if last.is_none_or(|time:Instant| time.elapsed()>=Duration::from_secs(1)) { progress(resource);last=Some(Instant::now()); }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(LeaseTransactionError::Cancelled)=>return Err(Cancelled),
            Err(LeaseTransactionError::Invalid)=>return Err(Invalid),
            Err(LeaseTransactionError::Unavailable)=>return Err(Unavailable(semio_framework_repo_cache_store::UnavailableCheck::LeaseTransaction)),
        }
    }
}

fn publish(store:&GraphStoreRead<'_>, name:&str, document:&[u8], cancelled:&dyn Fn()->bool,
    progress:&dyn Fn(&str), changed:&Cell<bool>, contract:&dyn Fn()->Result<(),GraphReservationError>) -> Result<PathBuf,GraphReservationError> {
    let (layout,policy,_) = &*CONTRACT;
    let limit=|field:&str|policy[field].as_u64().unwrap();
    let maximum=limit("maximumReportBytes");
    if !report_name(name) || document.is_empty() || document.len() as u64>maximum || maximum>store.allowance() { return Err(Unsupported); }
    let directory=layout["directory"].as_str().ok_or(Invalid)?;
    let lock=writer(store,layout["resource"].as_str().ok_or(Invalid)?,cancelled,progress)?;
    let admit=|| { store.recheck(cancelled)?; if lock.original() { Ok(()) } else { Err(Changed) } };
    admit()?;
    contract()?;
    let mount=Workspace::new(store.admitted_root()).map_err(observation_error)?;
    mount.ensure_owned_directory(directory).map_err(observation_error)?;
    let path=store.admitted_root().join(directory);
    let reports=Workspace::new(&path).map_err(observation_error)?;
    let root=reports.root_identity().map_err(observation_error)?;
    let check=|| {
        admit()?;
        let facts=mount.entry_facts(directory,cancelled).map_err(observation_error)?.ok_or(Changed)?;
        if facts.directory && facts.physical_identity()==root { Ok(()) } else { Err(Changed) }
    };
    check()?;
    let maximum_entries=layout["maximumDirectoryEntries"].as_u64().ok_or(Invalid)? as usize;
    let mut rows=Vec::new();
    let mut temporary_rows=Vec::new();
    let mut expected=None;
    for (index,entry) in std::fs::read_dir(&path).map_err(|_|Unavailable(semio_framework_repo_cache_store::UnavailableCheck::ReportDirectory))?.enumerate() {
        if cancelled() { return Err(Cancelled); }
        if index>=maximum_entries { return Err(Unsupported); }
        let entry=entry.map_err(|_|Changed)?;
        let file=entry.file_name().into_string().map_err(|_|Invalid)?;
        let named=reports.entry_facts(&file,cancelled).map_err(observation_error)?.ok_or(Changed)?;
        let metadata=entry.path().symlink_metadata().map_err(|_|Changed)?;
        if named.directory || named.link_count()!=1 || named.byte_length()>maximum || named.physical_identity()!=(metadata.dev(),metadata.ino()) { return Err(Invalid); }
        if file==name { expected=Some(named); }
        else if report_name(&file) { rows.push((named,file,metadata.blocks().checked_mul(512).ok_or(Invalid)?)); }
        else if let Some((base,tail))=file.rsplit_once('~') {
            if !report_name(base) || tail.len()!=8 || !tail.bytes().all(|byte|matches!(byte,b'0'..=b'9'|b'a'..=b'f')) { return Err(Invalid); }
            temporary_rows.push((named,file));
        } else { return Err(Invalid); }
    }
    let mut occupied=rows.iter().try_fold((document.len() as u64).div_ceil(1<<20)*(1<<20),|sum,row|sum.checked_add(row.2)).ok_or(Invalid)?;
    let mut count=rows.len() as u64+1;
    rows.sort_by(|left,right|left.0.modified.cmp(&right.0.modified).then_with(||left.1.cmp(&right.1)));
    let mut retire=Vec::new();
    for (index,(facts,file,blocks)) in rows.iter().enumerate() {
        if count<=limit("maximumReports") && occupied<=limit("maximumRetainedBytes") { break; }
        if rows.get(index+1).is_some_and(|next|facts.modified==next.0.modified) { return Err(Unsupported); }
        occupied-=blocks;count-=1;retire.push((facts,file));
    }
    contract()?;
    for (facts,file) in retire.into_iter().chain(temporary_rows.iter().map(|(facts,file)|(facts,file))) {
        check()?;
        reports.retire_owned_file(file,facts).map_err(observation_error)?;
        changed.set(true);
    }
    let stamp=format!("{:?}-{}-{}",SystemTime::now(),std::process::id(),SERIAL.fetch_add(1,Ordering::Relaxed));
    let temporary=format!("{name}~{}",&sha256_hex(stamp.as_bytes())[..8]);
    let gate=||check().and_then(|_|contract()).map_err(|error|Error { kind:if error==Cancelled {ErrorKind::Cancelled} else {ErrorKind::Conflict},path:name.into(),detail:format!("{error:?}"),recovery_path:None });
    let entry=reports.publish_owned_file(name,&temporary,document,expected.as_ref(),cancelled,&gate).map_err(|error| {
        if error.committed { changed.set(true); }
        GraphReservationError::from(observation_error(error.error))
    })?;
    changed.set(true);
    let current=reports.entry_facts(name,cancelled).map_err(observation_error)?.ok_or(Changed)?;
    if current.physical_identity()!=entry.physical_identity() { return Err(Changed); }
    let mut hash=Sha256::new();
    if reports.observe_entry_bytes(name,maximum,&current,cancelled,&mut |chunk|hash.update(chunk)).map_err(observation_error)?!=IndexedRead::Observed ||
        hex_lower(&hash.finalize())!=sha256_hex(document) { return Err(Changed); }
    check()?;
    Ok(path.join(name))
}
