//! 🩺️ Publishes worker readiness and recent results through the native fleet reader.

use super::readiness::{limit, observe, recent_of, valid_origin};
use super::store::origin_names;
use serde_json::{Value, json};
use std::io;
use std::path::PathBuf;
use std::sync::mpsc;

#[path = "🪪️enrichment/🦀️.rs"]
mod enrichment;
pub use enrichment::Policy as EnrichmentPolicy;

/// 📡️ Streams the physical worker observations and exact completion marker.
pub fn collect(base: PathBuf, now: u64, origin: Option<String>, origin_only: bool, enrich: Option<(PathBuf, EnrichmentPolicy)>, send: mpsc::Sender<Value>) -> io::Result<()> {
    let (mut names, listed) = if origin_only {
        let name = origin.as_ref().filter(|name| valid_origin(name)).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid worker origin"))?;
        (vec![name.clone()], true)
    } else { match origin_names(&base, limit("maximumEntries"), valid_origin) {
        Ok(observed) => observed,
        Err(error) if error.kind() == io::ErrorKind::NotFound => (Vec::new(), true),
        Err(error) => return Err(error),
    }};
    let mut complete = listed && names.len() <= limit("maximumOrigins");
    names.truncate(limit("maximumOrigins"));
    let selected = enrich.as_ref().map(|_| names.iter().filter(|name| origin.as_ref().is_none_or(|selected| selected == *name)).cloned().collect());
    let observation = base.clone();
    let mut stages = Vec::new();
    for row in super::store::read_parallel(names, limit("parallelism"), move |name| observe(&observation.join(name), name, now)) {
        if let Some(stage) = row.stage.as_ref().filter(|_| origin.as_ref().is_none_or(|selected| selected == &row.origin)) {
            stages.push((row.origin.clone(), stage.clone()));
        }
        if send.send(json!({"type":"row","row":row})).is_err() { return Ok(()); }
    }
    if send.send(json!({"type":"readiness","complete":complete})).is_err() { return Ok(()); }
    let enrichment = enrich.zip(selected).map(|((root,policy),selected)| {
        let (base, send) = (base.clone(), send.clone());
        std::thread::spawn(move || enrichment::project(&root, &base, selected, now, policy, &send))
    });
    for row in super::store::read_parallel(stages, limit("parallelism"), move |(name, stage)| {
        json!({"type":"recent","origin":name,"recent":recent_of(&base.join(name), stage, now)})
    }) {
        if send.send(row).is_err() { return Ok(()); }
    }
    if let Some(task) = enrichment {
        complete &= task.join().map_err(|_| io::Error::other("worker enrichment failed"))??;
    }
    let _ = send.send(json!({"type":"complete","complete":complete}));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_origin_reads_only_the_requested_worker_and_reports_absence() {
        let base = std::env::current_exe().unwrap();
        let (send, receive) = mpsc::channel();
        collect(base.clone(), 0, Some("missing".into()), true, None, send).unwrap();
        let frames: Vec<_> = receive.into_iter().collect();
        assert_eq!(frames.len(), 3);
        assert_eq!(frames[0]["row"]["origin"], "missing");
        assert_eq!(frames[0]["row"]["liveness"], "absent");
        assert_eq!(frames[1], json!({"type":"readiness","complete":true}));
        assert_eq!(frames[2], json!({"type":"complete","complete":true}));
        let (send, _) = mpsc::channel();
        assert!(collect(base.clone(), 0, None, false, None, send).is_err());
        let (send, _) = mpsc::channel();
        assert_eq!(collect(base.clone(), 0, Some("../other".into()), true, None, send).unwrap_err().kind(), io::ErrorKind::InvalidInput);
    }
}

