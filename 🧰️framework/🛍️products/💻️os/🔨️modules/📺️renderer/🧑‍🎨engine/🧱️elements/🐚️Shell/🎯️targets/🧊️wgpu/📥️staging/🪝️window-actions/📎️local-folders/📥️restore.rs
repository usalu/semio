//! 📥 Drives only bounded native journal windows through the actual Shell lease.
use protocol::channel::archive_ingress::DocumentArchiveIngressSeal;
use protocol::channel::archive_ingress::folder_archive_load::{FolderArchiveLoadAction as Action, FolderArchiveLoadKey, FolderArchiveLoadReply as Reply, FolderArchiveLoadRequest as Request};
use std::future::Future;
use store_sync::sync::{FolderEventLogStorage, NativeFolderArchiveSeal, NativeFolderArchiveSource, FOLDER_ARCHIVE_PAGE_BYTES};

/// 📐 Native startup Folder archive wire capacity, distinct from mounted Pack and history decoding.
pub const NATIVE_FOLDER_ARCHIVE_REOPEN_MAXIMUM_BYTES: usize = protocol::channel::DOCUMENT_ARCHIVE_MAXIMUM_BYTES;

pub fn transfer_progress(done: u64, total: u64) -> u8 { 1 + (done.saturating_mul(59) / total.max(1)).min(59) as u8 }
pub fn load_progress(done: u64, total: u64) -> u8 { 61 + (done.saturating_mul(39) / total.max(1)).min(39) as u8 }

pub struct RestoreFailure { pub message: String, pub key: FolderArchiveLoadKey, pub publish_started: bool, pub custody_unresolved: bool }

pub async fn restore(
    storage: &FolderEventLogStorage,
    mut source: NativeFolderArchiveSource,
    mut key: FolderArchiveLoadKey,
    document: &str,
    schema: &str,
    cancelled: impl Fn() -> bool,
    mut progress: impl FnMut(usize, usize),
    mut exchange: impl for<'r> FnMut(Request<'r>) -> std::pin::Pin<Box<dyn Future<Output = Result<Reply, String>> + Send + 'r>>,
) -> Result<(), RestoreFailure> {
    let selected = source.seal();
    let seal = DocumentArchiveIngressSeal { bytes: selected.extent, sha256: selected.sha256 };
    let mut publish_started = false;
    let mut admission_uncertain = false;
    let result: Result<(), String> = async {
        loop {
            if cancelled() { return Err("folder archive reopen cancelled".into()); }
            let request = Request { key, action: Action::Begin { seal, document, schema } };
            let answer = match exchange(request).await { Ok(answer) => answer, Err(error) => { admission_uncertain = true; return Err(error); } };
            match answer {
                Reply::Pending => continue,
                Reply::Admitted { activation, lifetime } => {
                    key.activation = activation;
                    key.lifetime = lifetime;
                    break;
                }
                _ => return Err("folder archive reopen admission refused".into()),
            }
        }

        let mut page = [0; FOLDER_ARCHIVE_PAGE_BYTES];
        let mut offset = 0;
        while offset < selected.extent {
            let count = source.read_next(&mut page, &cancelled).map_err(|error| error.to_string())?;
            if count == 0 { return Err("folder archive record ended before its committed extent".into()); }
            let mut consumed = 0;
            while consumed < count {
                if cancelled() { return Err("folder archive reopen cancelled".into()); }
                let request = Request { key, action: Action::Page {
                    offset: (offset + consumed) as u32, bytes: &page[consumed..count],
                }};
                match exchange(request).await? {
                    Reply::Received { through } if (offset + consumed + 1..=offset + count).contains(&(through as usize)) => {
                        consumed = through as usize - offset;
                    }
                    Reply::Pending => {}
                    _ => return Err("folder archive reopen refused its exact pending page".into()),
                }
            }
            offset += count;
            progress(offset, selected.extent);
        }

        loop {
            if cancelled() { return Err("folder archive reopen cancelled".into()); }
            match exchange(Request { key, action: Action::Finish }).await? {
                Reply::Pending => {}
                Reply::Verified => break,
                _ => return Err("folder archive reopen failed to verify its durable seal".into()),
            }
        }

        if !storage.archive_source_is_current(document, schema, selected, NATIVE_FOLDER_ARCHIVE_REOPEN_MAXIMUM_BYTES, &cancelled)
            .map_err(|error| error.to_string())?
        {
            return Err("folder archive was superseded during reopen".into());
        }
        publish_started = true;
        loop {
            match exchange(Request { key, action: Action::Publish }).await? {
                Reply::Pending => {}
                Reply::Submitted => return Ok(()),
                _ => return Err("folder archive could not publish its hydrated document".into()),
            }
        }
    }.await;
    let Err(mut message) = result else { return Ok(()) };
    let mut custody_unresolved = admission_uncertain && key.lifetime == 0;
    if custody_unresolved { message.push_str("; folder admission custody is unavailable"); }
    if !publish_started && key.lifetime != 0 {
        loop {
            match exchange(Request { key, action: Action::Cancel }).await {
                Ok(Reply::Pending) => {}
                Ok(Reply::Closed) => break,
                Ok(other) => { custody_unresolved = true; message.push_str(&format!("; folder lease cleanup refused: {other:?}")); break; }
                Err(error) => { custody_unresolved = true; message.push_str(&format!("; folder lease cleanup unavailable: {error}")); break; }
            }
        }
    }
    Err(RestoreFailure { message, key, publish_started, custody_unresolved })
}

static OPERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// 📂️ Selects the journal record before starting an actor or a load.
pub(crate) fn select_native_folder_archive(
    storage: &FolderEventLogStorage,
    document: &str,
    schema: &str,
    cancelled: &impl Fn() -> bool,
) -> Result<Option<NativeFolderArchiveSource>, String> {
    storage.open_archive_source(document, schema, NATIVE_FOLDER_ARCHIVE_REOPEN_MAXIMUM_BYTES, cancelled).map_err(|error| error.to_string())
}

/// 🗃️ Hydrates a native actor through the bounded folder archive lease and returns the selected storage seal.
pub(crate) async fn restore_native_folder_archive(
    plugin: &semio_renderer_wgpu_program_bridge::ProgramBridgeEntry,
    instance: u32,
    storage: &FolderEventLogStorage,
    source: NativeFolderArchiveSource,
    document: &str,
    schema: &str,
    cancelled: &(impl Fn() -> bool + Sync),
    update: impl FnMut(usize, usize),
    mut status: impl FnMut(&protocol::DocumentArchiveLoadStatus),
) -> (Result<NativeFolderArchiveSeal, String>, bool) {
    use std::sync::atomic::Ordering;
    let mut custody_unresolved = false;
    let selected = source.seal();
    let result = async {
        let key = FolderArchiveLoadKey { instance, activation: 0, lifetime: 0, sequence: OPERATION.fetch_add(1, Ordering::Relaxed) };
        let operation = key.operation().ok_or("folder archive operation authority exhausted")?;
        if let Err(failure) = restore(storage, source, key, document, schema, cancelled, update,
            |request| { let plugin = plugin.clone(); Box::pin(async move { plugin.exchange_folder_archive(request).await }) }).await {
            if !failure.publish_started { custody_unresolved = failure.custody_unresolved; return Err(failure.message); }
            match plugin.paged_folder_archive_present(instance, operation).await {
                Ok(true) => match plugin.finish_paged_folder_archive(instance, operation, &|| true, &mut status).await {
                    Ok(protocol::DocumentArchiveLoadOutcome::Ready) => return Ok(selected),
                    Ok(protocol::DocumentArchiveLoadOutcome::Cancelled) => return Err(failure.message),
                    Ok(protocol::DocumentArchiveLoadOutcome::Fault(_)) => return Err(format!("{}; document operation failed", failure.message)),
                    Err(error) => { custody_unresolved = true; return Err(format!("{}; document operation recovery unavailable: {error}", failure.message)); }
                },
                Ok(false) => {
                    use protocol::channel::archive_ingress::folder_archive_load::{FolderArchiveLoadAction, FolderArchiveLoadReply, FolderArchiveLoadRequest};
                    loop {
                        let request = FolderArchiveLoadRequest { key: failure.key, action: FolderArchiveLoadAction::Cancel };
                        match plugin.exchange_folder_archive(request).await {
                            Ok(FolderArchiveLoadReply::Pending) => {}
                            Ok(FolderArchiveLoadReply::Closed) => return Err(failure.message),
                            Ok(other) => { custody_unresolved = true; return Err(format!("{}; folder lease cleanup refused: {other:?}", failure.message)); }
                            Err(error) => { custody_unresolved = true; return Err(format!("{}; folder lease cleanup unavailable: {error}", failure.message)); }
                        }
                    }
                }
                Err(error) => { custody_unresolved = true; return Err(format!("{}; document custody unavailable: {error}", failure.message)); }
            }
        }
        match plugin.finish_paged_folder_archive(instance, operation, cancelled, &mut status).await {
            Ok(protocol::DocumentArchiveLoadOutcome::Ready) => {}
            Ok(protocol::DocumentArchiveLoadOutcome::Cancelled) => return Err("folder archive reopen cancelled".into()),
            Ok(protocol::DocumentArchiveLoadOutcome::Fault(_)) => return Err("folder archive document load failed".into()),
            Err(error) => { custody_unresolved = true; return Err(format!("folder document custody unavailable: {error}")); }
        }
        Ok(selected)
    }.await;
    (result, custody_unresolved)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancellation_during_pending_publish_keeps_custody_until_submitted() {
        use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}};
        let law: serde_json::Value = serde_json::from_str(include_str!("🔣️cancel.json")).unwrap();
        let folder = std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").expect("owned test output")).join(format!("folder-publish-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let storage = FolderEventLogStorage::new(folder);
        let archive = protocol::DocumentArchivePack { parent_pack: vec![1, 2, 3], parent_spr: vec![4], members: Vec::new() };
        let bytes = protocol::encode_document_archive_bytes(&archive).unwrap();
        semio_framework_async::block_on(storage.write_archive("doc", "schema", &bytes)).unwrap();
        let source = storage.open_archive_source("doc", "schema", NATIVE_FOLDER_ARCHIVE_REOPEN_MAXIMUM_BYTES, &|| false).unwrap().unwrap();
        let cancel = Arc::new(AtomicBool::new(false));
        let events = Arc::new(Mutex::new(Vec::<&'static str>::new()));
        let polls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let read_cancel = Arc::clone(&cancel);
        let send_cancel = Arc::clone(&cancel);
        let sent = Arc::clone(&events);
        let count = Arc::clone(&polls);
        let key = FolderArchiveLoadKey { instance: 1, activation: 0, lifetime: 0, sequence: 1 };
        let result = semio_framework_async::block_on(restore(&storage, source, key, "doc", "schema", move || read_cancel.load(Ordering::Acquire), |_, _| {}, move |request| {
            let reply = match request.action {
                Action::Begin { .. } => { sent.lock().unwrap().push("begin"); Reply::Admitted { activation: 1, lifetime: 2 } }
                Action::BeginCopy { .. } => Reply::Refused,
                Action::Page { offset, bytes } => { sent.lock().unwrap().push("page"); Reply::Received { through: offset + bytes.len() as u32 } }
                Action::Finish => { sent.lock().unwrap().push("finish"); Reply::Verified }
                Action::Publish => { sent.lock().unwrap().push("publish"); if count.fetch_add(1, Ordering::AcqRel) == 0 { send_cancel.store(true, Ordering::Release); Reply::Pending } else { Reply::Submitted } }
                Action::Cancel => { sent.lock().unwrap().push("cancel"); Reply::Closed }
            };
            Box::pin(async move { Ok(reply) })
        }));
        assert!(result.is_ok());
        assert_eq!(cancel.load(Ordering::Acquire), law["cancelAfterFirstPublish"].as_bool().unwrap());
        let actual: Vec<_> = events.lock().unwrap().iter().map(|value| serde_json::Value::String((*value).into())).collect();
        let actual = serde_json::Value::Array(actual);
        assert_eq!(actual, law["expected"]);
        use std::{io::Write, process::{Command, Stdio}};
        let script = r#"import{Database}from'bun:sqlite';const rows=JSON.parse(await Bun.stdin.text());const db=new Database(':memory:');db.run('CREATE TABLE event (n INTEGER, value TEXT)');const put=db.query('INSERT INTO event VALUES (?,?)');rows.forEach((value,n)=>put.run(n,value));const ordered=db.query('SELECT value FROM event ORDER BY n').all().map(row=>row.value);await Bun.write(Bun.stdout,JSON.stringify(ordered));db.close()"#;
        let mut child = Command::new("bun").args(["-e", script]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(actual.to_string().as_bytes()).unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success());
        assert_eq!(serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap(), law["expected"]);
    }
    #[test]
    fn folder_progress_matches_neutral_vectors_and_sqlite() {
        use std::{io::Write, process::{Command, Stdio}};
        let input = include_str!("🔣️progress.json");
        let rows: Vec<serde_json::Value> = serde_json::from_str(input).unwrap();
        for row in &rows {
            let done = row["done"].as_u64().unwrap();
            let total = row["total"].as_u64().unwrap();
            assert_eq!(transfer_progress(done, total) as u64, row["transfer"].as_u64().unwrap());
            assert_eq!(load_progress(done, total) as u64, row["load"].as_u64().unwrap());
        }
        let script = r#"import{Database}from'bun:sqlite';const rows=JSON.parse(await Bun.stdin.text());const db=new Database(':memory:');const q=db.query('SELECT 1+min(59, ?*59/max(1,?)) AS transfer, 61+min(39, ?*39/max(1,?)) AS load');await Bun.write(Bun.stdout,JSON.stringify(rows.map(r=>q.get(r.done,r.total,r.done,r.total))));db.close()"#;
        let mut child = Command::new("bun").args(["-e", script]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success());
        let oracle: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
        for (row, actual) in rows.iter().zip(oracle) { assert_eq!(actual["transfer"], row["transfer"]); assert_eq!(actual["load"], row["load"]); }
    }
}
