//! 🗃️ Retained guest inference results owned by one open workspace.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use semio_os_mcp_inference_hub::hub_wire::HubInferenceSubjectV1;
use semio_os_mcp_schema::schema::SnapshotContentStamp;

/// 🧷️ The authorized service declaration and exact document pair the guest received.
#[derive(Debug, PartialEq)]
pub struct GuestInferenceSource {
    pub service_id: String,
    pub plugin_id: String,
    pub declaration: serde_json::Value,
    pub snapshot: SnapshotContentStamp,
    pub hub_subject: Option<HubInferenceSubjectV1>,
}

/// 🗂️ How many results, one per content, stay retained for one artifact, service and plugin, so an undo answers from memory.
pub const RETAINED_RESULTS_PER_SERVICE: usize = 4;

/// 🗂️ The latest admitted result for each artifact and selected service in this workspace.
#[derive(Default)]
pub struct RetainedGuestInferences {
    entries: Mutex<HashMap<(String, String, String), Vec<(GuestInferenceSource, serde_json::Value)>>>,
    running: Mutex<HashMap<(String, String, String), (String, Option<SnapshotContentStamp>)>>,
}

impl RetainedGuestInferences {
    /// 📌️ Whether the workspace has a candidate worth reading the current document for.
    pub fn has_candidate(&self, artifact_id: &str, service_id: &str, plugin_id: &str) -> bool {
        self.entries.lock().unwrap_or_else(PoisonError::into_inner).contains_key(&(artifact_id.to_owned(), service_id.to_owned(), plugin_id.to_owned()))
    }

    /// 🏃️ Records the job computing the result of one artifact, service and plugin.
    pub fn start_running(&self, key: (String, String, String), job_id: &str) {
        self.running.lock().unwrap_or_else(PoisonError::into_inner).insert(key, (job_id.to_owned(), None));
    }

    /// 👁️ Records which content the running job reads, once it has bound the document.
    pub fn observe_running(&self, job_id: &str, snapshot: &SnapshotContentStamp) {
        for (running, observed) in self.running.lock().unwrap_or_else(PoisonError::into_inner).values_mut() {
            if running == job_id { *observed = Some(snapshot.clone()); }
        }
    }

    /// 🤝️ The job already computing this result and the content it reads, if it has bound any yet.
    pub fn running(&self, artifact_id: &str, service_id: &str, plugin_id: &str) -> Option<(String, Option<SnapshotContentStamp>)> {
        self.running.lock().unwrap_or_else(PoisonError::into_inner).get(&(artifact_id.to_owned(), service_id.to_owned(), plugin_id.to_owned())).cloned()
    }

    /// 🧹️ Forgets a job that is no longer running.
    pub fn finish_running(&self, job_id: &str) {
        self.running.lock().unwrap_or_else(PoisonError::into_inner).retain(|_, (running, _)| running != job_id);
    }

    /// 🌱️ Publishes a winning worker completion under the same lock a reader observes.
    pub fn settle(&self, source: Option<GuestInferenceSource>, result: serde_json::Value, finish: impl FnOnce() -> bool) -> bool {
        let Some(source) = source else { return finish() };
        let key = (source.snapshot.artifact_id.clone(), source.service_id.clone(), source.plugin_id.clone());
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        if !finish() { return false; }
        let results = entries.entry(key).or_default();
        results.retain(|(stored, _)| stored.snapshot != source.snapshot);
        results.push((source, result));
        if results.len() > RETAINED_RESULTS_PER_SERVICE { results.remove(0); }
        true
    }

    /// 🔍️ Reads a result only when the exact current service declaration and source pair agree.
    pub fn read(&self, source: &GuestInferenceSource) -> Option<serde_json::Value> {
        let key = (source.snapshot.artifact_id.clone(), source.service_id.clone(), source.plugin_id.clone());
        let entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        entries.get(&key)?.iter().find(|(stored, _)| stored == source).map(|(_, result)| result.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_os_mcp_wire::job_registry::{JobRegistry, JobStatus};

    fn observation(declaration: &str, stamp: &str) -> GuestInferenceSource {
        GuestInferenceSource {
            service_id: "s.gis.gismap.inference".into(),
            plugin_id: "gis".into(),
            declaration: serde_json::json!(declaration),
            hub_subject: None,
            snapshot: SnapshotContentStamp {
                kind: "snapshot-content/v1".into(),
                artifact_id: "map".into(),
                content_sha256: stamp.into(),
            },
        }
    }

    #[test]
    fn retained_results_match_the_current_workspace_declaration_and_pair() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("retained-result-cases.json")).unwrap();
        let own = RetainedGuestInferences::default();
        let other = RetainedGuestInferences::default();
        let subject = |authority_generation| HubInferenceSubjectV1 {
            hub_origin: "https://hub.invalid".into(), space_id: "space".into(), user_id: "author".into(), authority_generation,
        };
        let mut initial = observation("gis-v1", "sha-a");
        initial.hub_subject = Some(subject(4));
        assert!(own.settle(Some(initial), serde_json::json!(7), || true));
        for case in cases.as_array().unwrap() {
            let store = if case["scope"] == "same" { &own } else { &other };
            let mut requested = observation(case["authority"].as_str().unwrap(), case["stamp"].as_str().unwrap());
            requested.plugin_id = case["plugin"].as_str().unwrap().into();
            requested.hub_subject = Some(subject(case["generation"].as_u64().unwrap()));
            assert_eq!(store.read(&requested), case["present"].as_bool().unwrap().then(|| serde_json::json!(7)));
        }
    }

    #[test]
    fn retained_publication_follows_the_registry_winner() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("../../💡️inference/💼️jobs/retained-success-cases.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let store = RetainedGuestInferences::default();
            let registry = JobRegistry::new();
            let job = registry.begin_worker_owned("test");
            let source = || observation("gis-v1", "sha-a");
            assert!(store.settle(Some(source()), serde_json::json!("old"), || true));
            if case["cancel"].as_bool().unwrap() { registry.request_cancel(&job).unwrap(); }
            assert_eq!(store.settle(Some(source()), serde_json::json!("new"), || registry.succeed(&job, serde_json::json!("new"))), case["accepted"].as_bool().unwrap());
            assert_eq!(registry.snapshot(&job).unwrap().to_json()["status"], case["status"]);
            assert_eq!(store.read(&source()).unwrap(), case["retained"]);
        }
    }

    #[test]
    fn readers_cannot_overtake_a_success_waiting_for_the_result_lock() {
        let store = RetainedGuestInferences::default();
        let registry = JobRegistry::new();
        let job = registry.begin_worker_owned("test");
        let source = || observation("gis-v1", "sha-a");
        assert!(store.settle(Some(source()), serde_json::json!("old"), || true));
        let locked = store.entries.lock().unwrap();
        std::thread::scope(|scope| {
            let (started, ready) = std::sync::mpsc::channel();
            let writer_store = &store;
            let writer_registry = &registry;
            let writer_job = &job;
            scope.spawn(move || {
                started.send(()).unwrap();
                assert!(writer_store.settle(Some(source()), serde_json::json!("new"), || writer_registry.succeed(writer_job, serde_json::json!("new"))));
            });
            ready.recv().unwrap();
            assert_eq!(registry.snapshot(&job).unwrap().status, JobStatus::Pending);
            drop(locked);
        });
        assert_eq!(store.read(&source()), Some(serde_json::json!("new")));
    }
}
