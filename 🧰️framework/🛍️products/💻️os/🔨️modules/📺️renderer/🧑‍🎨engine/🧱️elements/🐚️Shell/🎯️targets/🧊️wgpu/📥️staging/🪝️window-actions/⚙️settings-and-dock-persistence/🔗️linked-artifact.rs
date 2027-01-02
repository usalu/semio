//! 🔗️ Resolves links against mounted native documents and returns the captured snapshot Pack.

use super::*;
use semio_os_kernel::{ArtifactLink, LinkPin};
use std::time::{Duration, Instant};

const LINK_MAXIMUM_BYTES: usize = 16 * 1024;
const LINK_DEADLINE: Duration = Duration::from_secs(120);
const UNAVAILABLE: &str = "link-read.target-unavailable";
const INVALID: &str = "link-read.invalid-link";

fn parse_link(wire: &str) -> Result<ArtifactLink, &'static str> {
    if wire.len() > LINK_MAXIMUM_BYTES { return Err("link-read.link-capacity"); }
    let link: ArtifactLink = semio_framework_pack_json::from_json_str(wire, semio_framework_pack_json::JsonMemberPolicy::Reject)
        .map_err(|_| INVALID)?;
    if !matches!(&link.pin, LinkPin::Head) { return Err(UNAVAILABLE); }
    Ok(link)
}

fn claim<T>(slot: &mut Option<T>, value: T) -> Result<(), &'static str> {
    if slot.is_some() { return Err(UNAVAILABLE); }
    *slot = Some(value);
    Ok(())
}

impl WindowActionsCtx<'_> {
    /// 📮️ Queues a read without blocking the native shell frame.
    pub(super) fn start_linked_artifact_read(&mut self, owner: (String, u32), capture: Option<(String, u32)>, controller_id: String, request: u64, wire: String) {
        let Some(requester) = self.plugins.plugins.iter().find(|entry| entry.plugin_id == owner.0 && entry.owns_native_app_instance(owner.1)).cloned() else { return; };
        let mounted = self.docs.activation_owner(|session| {
            session.plugin_id == owner.0 && session.instance_id == owner.1 && session.app.controller_id == controller_id
        }).is_some();
        let link = if mounted { parse_link(&wire) } else { Err("link-read.cancelled") };
        let mut sources = Vec::new();
        if let Ok(link) = &link {
            for source in self.docs.session.iter().chain(self.docs.spawned_session.iter()) {
                if source.app.dialect != link.target.dialect { continue; }
                if let Some(program) = self.plugins.plugins.iter().find(|entry| entry.plugin_id == source.plugin_id) {
                    sources.push((program.clone(), source.instance_id));
                }
            }
        }
        let deadline = Instant::now() + LINK_DEADLINE;
        self.settle.submit_shell_io_future(async move {
            let answer = match link {
                Ok(link) => read_mounted_head(&link.target.artifact_id, sources, || !requester.owns_native_app_instance(owner.1) || Instant::now() >= deadline).await,
                Err(reason) => Err(reason),
            };
            ShellIoCompletion::LinkedArtifactRead { requester, owner, capture, controller_id, request, answer }
        });
    }
}

async fn read_mounted_head(
    document: &str,
    sources: Vec<(ProgramBridgeEntry, u32)>,
    cancelled: impl Fn() -> bool,
) -> Result<Vec<u8>, &'static str> {
    let mut selected = None;
    for (program, instance) in sources {
        if cancelled() { return Err("link-read.cancelled"); }
        if !program.owns_native_app_instance(instance) { continue; }
        let Ok(identity) = program.read_app_document_identity(instance).await else { continue; };
        if identity.app_instance_id == instance && identity.parent_document_id.as_deref() == Some(document) {
            claim(&mut selected, (program, instance, identity.base_revision))?;
        }
    }
    let (program, instance, revision) = selected.ok_or(UNAVAILABLE)?;
    let still_owned = || cancelled() || !program.owns_native_app_instance(instance);
    program.read_snapshot_pack_native(instance, document, revision, still_owned, |_, _| {}).await
        .map_err(|error| {
            debug_log(&format!("[TRACE] native linked artifact export refused: {error}"));
            if cancelled() { "link-read.cancelled" } else { UNAVAILABLE }
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    #[test]
    fn resolves_only_a_unique_mounted_head_with_the_expected_dialect() {
        let fixture: Value = serde_json::from_str(include_str!("linked-artifact.fixture.json")).unwrap();
        assert_eq!(fixture["wireBytes"].as_u64().unwrap() as usize, LINK_MAXIMUM_BYTES);
        for case in fixture["cases"].as_array().unwrap() {
            let dialect = json!({ "artifactKind": case["kind"], "standard": case["standard"], "subset": case["subset"] });
            let pin = if case["pin"] == "head" { json!({ "kind": "head" }) } else { json!({ "kind": "checkpoint", "id": "pinned" }) };
            let wire = json!({ "target": { "artifactId": case["artifactId"], "dialect": dialect }, "pin": pin, "role": "listening-input" });
            let actual = parse_link(&wire.to_string()).and_then(|link| {
                let mut selected = None;
                for view in fixture["mounted"].as_array().unwrap() {
                    let matched = view["artifactId"].as_str() == Some(link.target.artifact_id.as_str())
                        && view["kind"].as_str() == Some(link.target.dialect.artifact_kind.as_str())
                        && view["standard"].as_str() == Some(link.target.dialect.standard.as_str())
                        && view["subset"].as_str() == Some(link.target.dialect.subset.as_str());
                    if matched {
                        let instance = view["instance"].as_u64().unwrap();
                        claim(&mut selected, instance)?;
                        if case["duplicate"] == true { claim(&mut selected, instance + 10)?; }
                    }
                }
                selected.ok_or(UNAVAILABLE)
            });
            let expected = case["instance"].as_u64().ok_or_else(|| case["fault"].as_str().unwrap());
            assert_eq!(actual, expected, "{}", case["id"]);
        }
        assert!(matches!(parse_link(&" ".repeat(LINK_MAXIMUM_BYTES + 1)), Err("link-read.link-capacity")));
        assert!(matches!(parse_link("{"), Err(INVALID)));
    }
}
