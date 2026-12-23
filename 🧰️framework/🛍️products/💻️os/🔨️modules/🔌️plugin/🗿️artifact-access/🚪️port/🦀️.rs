//! 🚪️ The native artifact access port over the person's artifacts on this device and in their hub spaces, the same rules
//! as the browser shell's port: every operation goes through the owning program's own document, typed mutations,
//! validation and event log. A closed local document is opened in the background and a few stay resident; a closed
//! artifact of a hub space is held in a hub document session only while a request or a watch needs it, and until the hub
//! has taken every change made through it.
//! @see `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗿️artifact-access-port/🟦️.ts`

use crate::{artifact_succeeded_v1, ArtifactAccessPortV1, ArtifactControlV1, ArtifactRefusalV1, ArtifactReplyV1, ArtifactWatchRequestV1};
use semio_framework_value::DslValue;
use std::collections::BTreeMap;

/// 🏷️ The fault a program raises when its log already holds the transaction.
pub const ARTIFACT_ALREADY_APPLIED_V1: &str = "transaction.already-applied";
/// 🏘️ How many background-opened local programs stay resident once nothing holds them.
pub const ARTIFACT_RESIDENT_V1: usize = 4;
/// ⏱️ The waits between the tries to open a hub session while the connection is gone.
pub const ARTIFACT_RETRY_MILLISECONDS_V1: [u64; 4] = [500, 1000, 2000, 4000];
const LOCAL: &str = "local";
const INVALID_FAULTS: [&str; 2] = ["transaction.unknown-mutation", "transaction.member-rejected"];

/// 🪟️ One open program that holds a document.
#[derive(Clone, Debug, PartialEq)]
pub struct ArtifactInstanceV1 {
    pub plugin_id: String,
    pub instance: u32,
    pub kind: String,
    pub name: String,
    pub space_id: String,
    pub writable: bool,
}

/// 🚪️ One kept document no program holds open.
#[derive(Clone, Debug, PartialEq)]
pub struct ArtifactClosedV1 {
    pub document_id: String,
    pub kind: String,
    pub name: String,
    pub space_id: String,
    pub writable: bool,
}

/// 🪆️ One composed child a document holds, with its content.
#[derive(Clone, Debug, PartialEq)]
pub struct ArtifactChildV1 {
    pub slot: String,
    pub child_id: String,
    pub value: DslValue,
}

/// 🌉️ What the native host lends to the port; the browser bridge states each operation's contract.
#[allow(async_fn_in_trait)]
pub trait ArtifactBridgeV1 {
    fn instances(&self) -> Vec<ArtifactInstanceV1>;
    fn closed(&self) -> Vec<ArtifactClosedV1>;
    fn creatable(&self) -> Vec<String>;
    fn title(&self, kind: &str) -> String;
    fn may_share(&self, space_id: &str) -> bool;
    fn unsent(&self, instance: &ArtifactInstanceV1) -> bool;
    async fn open(&mut self, document_id: &str) -> Result<ArtifactInstanceV1, String>;
    async fn open_shared(&mut self, space_id: &str, artifact_id: &str, kind: &str) -> Result<ArtifactInstanceV1, String>;
    async fn pause(&mut self, milliseconds: u64);
    async fn spawn(&mut self, kind: &str, name: &str) -> Result<ArtifactInstanceV1, String>;
    async fn keep(&mut self, instance: &ArtifactInstanceV1) -> Result<(), String>;
    async fn release(&mut self, instance: &ArtifactInstanceV1);
    /// 🪪️ `(document id, revision)` of the document the program holds.
    async fn identity(&self, instance: &ArtifactInstanceV1) -> Option<(String, String)>;
    async fn content(&self, instance: &ArtifactInstanceV1, checkpoint: Option<&str>) -> Result<DslValue, String>;
    async fn children(&self, instance: &ArtifactInstanceV1) -> Result<Vec<ArtifactChildV1>, String>;
    async fn description(&self, instance: &ArtifactInstanceV1) -> Result<DslValue, String>;
    async fn claim(&mut self, instance: &ArtifactInstanceV1, document_id: &str) -> Option<String>;
    async fn apply(&mut self, instance: &ArtifactInstanceV1, transaction_id: &str, mutation: &DslValue) -> Option<String>;
    async fn publish(&mut self, instance: &ArtifactInstanceV1) -> Result<(), String>;
}

#[derive(Clone)]
struct Resident {
    key: String,
    instance: ArtifactInstanceV1,
    shared: bool,
    unsaved: bool,
}

struct Watch {
    artifact: DslValue,
    instance: ArtifactInstanceV1,
    revision: String,
    action: String,
    request_id: String,
    claim: String,
}

/// 🧠️ What the port remembers between two requests: resident programs in the order they were last used, the claims on
/// them and the watched reads.
#[derive(Default)]
pub struct ArtifactAccessStateV1 {
    resident: Vec<Resident>,
    claims: BTreeMap<String, usize>,
    watches: BTreeMap<String, Watch>,
    writing: Vec<String>,
}

#[derive(Clone)]
struct Open {
    instance: ArtifactInstanceV1,
    document_id: String,
    revision: String,
}

/// 🚪️ The port for the length of one request.
pub struct NativeArtifactPortV1<'a, B: ArtifactBridgeV1> {
    pub bridge: &'a mut B,
    pub state: &'a mut ArtifactAccessStateV1,
}

fn text(value: &str) -> DslValue {
    DslValue::String(value.to_string())
}

fn object<const N: usize>(entries: [(&str, DslValue); N]) -> DslValue {
    DslValue::object(entries.into_iter().map(|(key, value)| (key.to_string(), value)))
}

fn word<'v>(value: &'v DslValue, key: &str) -> Option<&'v str> {
    value.get(key).and_then(DslValue::as_str)
}

fn key_of(space_id: Option<&str>, artifact_id: &str) -> String {
    format!("{}\u{0}{artifact_id}", space_id.unwrap_or(LOCAL))
}

fn unavailable(reason: impl Into<String>) -> ArtifactRefusalV1 {
    ArtifactRefusalV1 { code: "unavailable".to_string(), reason: Some(reason.into()) }
}

/// 🧬️ The document id of the artifact a create under `mutation_id` makes in `space_id`, the same on every replica.
pub fn created_artifact_id_v1(space_id: &str, mutation_id: &str) -> String {
    let digest = semio_framework_hash::sha256_hex(format!("{space_id}\0{mutation_id}").as_bytes());
    format!("artifact-{}", &digest[..32])
}

/// 🏠️ The address of a composed child: its slot, followed by `:<child id>` only when the slot holds several.
pub fn composed_address_v1(child: &ArtifactChildV1, children: &[ArtifactChildV1]) -> String {
    if children.iter().filter(|other| other.slot == child.slot).count() == 1 {
        child.slot.clone()
    } else {
        format!("{}:{}", child.slot, child.child_id)
    }
}

/// 🪆️ A document with the members of every composed child beside its own, each named `<address>/<member>`.
pub fn composed_content_v1(content: DslValue, children: &[ArtifactChildV1]) -> DslValue {
    let Some(own) = content.as_object().filter(|_| !children.is_empty()) else { return content };
    let mut entries = own.to_vec();
    for child in children {
        let address = composed_address_v1(child, children);
        entries.extend(child.value.as_object().unwrap_or_default().iter().map(|(member, value)| (format!("{address}/{member}"), value.clone())));
    }
    DslValue::Object(entries)
}

/// 🔖️ The revision a reader compares: the document's own, extended by a digest of its composed children, whose changes the
/// document's revision does not count.
pub fn composed_revision_v1(revision: &str, children: &[ArtifactChildV1]) -> String {
    if children.is_empty() {
        return revision.to_string();
    }
    let rows = DslValue::Array(children.iter().map(|child| object([("slot", text(&child.slot)), ("childId", text(&child.child_id)), ("value", child.value.clone())])).collect());
    let digest = semio_framework_hash::sha256_hex(semio_framework_pack_json::to_json_string(&rows).as_bytes());
    format!("{revision}:{}", &digest[..16])
}

impl<B: ArtifactBridgeV1> NativeArtifactPortV1<'_, B> {
    async fn opened(&self, instances: Vec<ArtifactInstanceV1>) -> Vec<Open> {
        let mut rows = Vec::new();
        for instance in instances {
            if let Some((document_id, revision)) = self.bridge.identity(&instance).await {
                rows.push(Open { instance, document_id, revision });
            }
        }
        rows
    }

    async fn held(&self, space_id: Option<&str>, artifact_id: &str) -> Option<Open> {
        let mut holders: Vec<Open> = self.opened(self.bridge.instances()).await;
        holders.retain(|row| row.document_id == artifact_id && space_id.is_none_or(|space| row.instance.space_id == space));
        holders.iter().position(|row| row.instance.writable).or((!holders.is_empty()).then_some(0)).map(|index| holders.swap_remove(index))
    }

    fn hold(&mut self, key: &str) {
        *self.state.claims.entry(key.to_string()).or_default() += 1;
        if let Some(index) = self.state.resident.iter().position(|entry| entry.key == key) {
            let entry = self.state.resident.remove(index);
            self.state.resident.push(entry);
        }
    }

    async fn unhold(&mut self, key: &str) {
        if let Some(count) = self.state.claims.get_mut(key) {
            *count -= 1;
            if *count == 0 {
                self.state.claims.remove(key);
            }
        }
        self.trim().await;
    }

    /// 🧺️ Releases what nothing holds: hub sessions once the hub has every change, local programs beyond the resident few.
    pub async fn trim(&mut self) {
        let mut local = self.state.resident.iter().filter(|entry| !entry.shared).count();
        let mut index = 0;
        while index < self.state.resident.len() {
            let entry = &self.state.resident[index];
            let leaves = !entry.unsaved
                && !self.state.claims.contains_key(&entry.key)
                && if entry.shared { !self.bridge.unsent(&entry.instance) } else { local > ARTIFACT_RESIDENT_V1 };
            if !leaves {
                index += 1;
                continue;
            }
            let entry = self.state.resident.remove(index);
            local -= usize::from(!entry.shared);
            self.bridge.release(&entry.instance).await;
        }
    }

    async fn find(&mut self, space_id: Option<&str>, artifact_id: &str, kind: Option<&str>, control: &mut ArtifactControlV1<'_>) -> Result<Open, String> {
        if let Some(row) = self.held(space_id, artifact_id).await {
            return Ok(row);
        }
        let shared = space_id.filter(|space| *space != LOCAL);
        if shared.map_or_else(|| !self.bridge.closed().iter().any(|entry| entry.document_id == artifact_id), |_| kind.is_none()) {
            return Err("closed".to_string());
        }
        (control.opening)();
        let instance = match shared {
            None => self.bridge.open(artifact_id).await?,
            Some(space) => {
                let mut waits = ARTIFACT_RETRY_MILLISECONDS_V1.iter();
                loop {
                    if (control.cancelled)() {
                        return Err("cancelled".to_string());
                    }
                    match self.bridge.open_shared(space, artifact_id, kind.unwrap_or_default()).await {
                        Err(reason) if reason == "offline" => match waits.next() {
                            Some(wait) => self.bridge.pause(*wait).await,
                            None => return Err(reason),
                        },
                        other => break other?,
                    }
                }
            }
        };
        self.state.resident.push(Resident { key: key_of(space_id, artifact_id), instance: instance.clone(), shared: shared.is_some(), unsaved: false });
        let opened = self.opened(vec![instance]).await.pop();
        opened.ok_or_else(|| if shared.is_some() { "session" } else { "closed" }.to_string())
    }

    async fn snapshot(&self, artifact: &DslValue, row: &Open) -> Result<(String, DslValue), String> {
        let (revision, content) = match artifact.get("pin").and_then(|pin| word(pin, "checkpoint")) {
            Some(checkpoint) => (row.revision.clone(), self.bridge.content(&row.instance, Some(checkpoint)).await?),
            None => {
                let children = self.bridge.children(&row.instance).await?;
                (composed_revision_v1(&row.revision, &children), composed_content_v1(self.bridge.content(&row.instance, None).await?, &children))
            }
        };
        let value = object([("artifact", artifact.clone()), ("revision", text(&revision)), ("content", content)]);
        Ok((revision, value))
    }

    async fn revision_of(&self, instance: &ArtifactInstanceV1, revision: &str) -> Result<String, String> {
        Ok(composed_revision_v1(revision, &self.bridge.children(instance).await?))
    }

    async fn described(&self, instance: &ArtifactInstanceV1, kind: &str, title: &str) -> Result<DslValue, ArtifactRefusalV1> {
        let description = self.bridge.description(instance).await.map_err(unavailable)?;
        let mut entries = vec![("kind".to_string(), text(kind)), ("title".to_string(), text(title))];
        entries.extend(description.as_object().unwrap_or_default().iter().cloned());
        Ok(DslValue::Object(entries))
    }

    async fn steps(&self, instance: &ArtifactInstanceV1, write: &DslValue) -> Result<Vec<(String, DslValue)>, String> {
        let mutation_id = word(write, "mutationId").unwrap_or_default();
        let inputs = write.get("inputs").and_then(DslValue::as_object).unwrap_or_default();
        if write.get("mutation").is_some() {
            return Ok(vec![(mutation_id.to_string(), mutation_of(write))]);
        }
        if inputs.is_empty() {
            return Ok(Vec::new());
        }
        let description = self.bridge.description(instance).await?;
        let initial = description.get("initial").and_then(DslValue::as_array).unwrap_or_default();
        if let Some((name, _)) = inputs.iter().find(|(name, _)| !initial.iter().any(|entry| word(entry, "name") == Some(name.as_str()))) {
            return Err(format!("unknown-input:{name}"));
        }
        Ok(initial
            .iter()
            .filter_map(|entry| {
                let (name, value) = inputs.iter().find(|(name, _)| word(entry, "name") == Some(name.as_str()))?;
                let mutation = object([("mutation", text(word(entry, "mutation")?))]);
                let mut fields = mutation.as_object()?.to_vec();
                fields.push((word(entry, "argument")?.to_string(), value.clone()));
                Some((format!("{mutation_id}/{name}"), DslValue::Object(fields)))
            })
            .collect())
    }

    async fn create(&mut self, write: &DslValue, control: &ArtifactControlV1<'_>) -> Option<DslValue> {
        let mutation_id = word(write, "mutationId").unwrap_or_default();
        let artifact_id = created_artifact_id_v1(LOCAL, mutation_id);
        if self.held(Some(LOCAL), &artifact_id).await.is_some() || self.bridge.closed().iter().any(|entry| entry.document_id == artifact_id) {
            return Some(object([("mutationId", text(mutation_id)), ("artifactId", text(&artifact_id)), ("duplicate", DslValue::Bool(true))]));
        }
        let kind = word(write, "kind").unwrap_or_default();
        let instance = match self.bridge.spawn(kind, word(write, "name").unwrap_or(kind)).await {
            Ok(instance) => instance,
            Err(reason) => return Some(object([("mutationId", text(mutation_id)), ("code", text("unavailable")), ("reason", text(&reason))])),
        };
        let (kept, answer) = self.fill(&instance, write, &artifact_id, control).await;
        if !kept {
            self.bridge.release(&instance).await;
        }
        answer
    }

    async fn fill(&mut self, instance: &ArtifactInstanceV1, write: &DslValue, artifact_id: &str, control: &ArtifactControlV1<'_>) -> (bool, Option<DslValue>) {
        let mutation_id = word(write, "mutationId").unwrap_or_default();
        let failed = |code: &str, reason: &str| Some(object([("mutationId", text(mutation_id)), ("code", text(code)), ("reason", text(reason))]));
        if let Some(reason) = self.bridge.claim(instance, artifact_id).await {
            return (false, failed("unavailable", &reason));
        }
        let steps = match self.steps(instance, write).await {
            Ok(steps) => steps,
            Err(reason) => return (false, failed("invalid", &reason)),
        };
        for (transaction_id, mutation) in steps {
            if let Some(fault) = self.bridge.apply(instance, &transaction_id, &mutation).await {
                return (false, Some(refusal(write, &fault)));
            }
        }
        if (control.cancelled)() {
            return (false, None);
        }
        if let Err(reason) = self.bridge.keep(instance).await {
            return (false, failed("unavailable", &reason));
        }
        let identity = self.bridge.identity(instance).await;
        let revision = match identity {
            Some((_, revision)) => self.revision_of(instance, &revision).await.ok(),
            None => None,
        };
        (true, match revision {
            Some(revision) => Some(object([("mutationId", text(mutation_id)), ("artifactId", text(artifact_id)), ("revision", text(&revision)), ("duplicate", DslValue::Bool(false))])),
            None => failed("unavailable", "create"),
        })
    }

    async fn update(&mut self, write: &DslValue, control: &mut ArtifactControlV1<'_>) -> Option<DslValue> {
        let mutation_id = word(write, "mutationId").unwrap_or_default();
        let artifact_id = word(write, "artifactId").unwrap_or_default();
        if write.get("mutation").is_none() {
            return Some(object([("mutationId", text(mutation_id)), ("artifactId", text(artifact_id)), ("code", text("invalid"))]));
        }
        let space_id = word(write, "spaceId");
        let key = key_of(space_id, artifact_id);
        self.hold(&key);
        let answer = self.apply_update(write, &key, control).await;
        self.unhold(&key).await;
        answer
    }

    async fn apply_update(&mut self, write: &DslValue, key: &str, control: &mut ArtifactControlV1<'_>) -> Option<DslValue> {
        let mutation_id = word(write, "mutationId").unwrap_or_default();
        let artifact_id = word(write, "artifactId").unwrap_or_default();
        let failed = |code: &str, reason: Option<&str>| {
            let mut entries = vec![("mutationId".to_string(), text(mutation_id)), ("artifactId".to_string(), text(artifact_id)), ("code".to_string(), text(code))];
            entries.extend(reason.map(|reason| ("reason".to_string(), text(reason))));
            Some(DslValue::Object(entries))
        };
        let row = match self.find(word(write, "spaceId"), artifact_id, word(write, "kind"), control).await {
            Ok(row) => row,
            Err(_) if (control.cancelled)() => return None,
            Err(reason) => return failed("unavailable", Some(&reason)),
        };
        if !row.instance.writable {
            return failed("missing-right", None);
        }
        let refused = self.bridge.apply(&row.instance, mutation_id, &mutation_of(write)).await;
        if let Some(fault) = refused.as_deref().filter(|fault| *fault != ARTIFACT_ALREADY_APPLIED_V1) {
            return Some(refusal(write, fault));
        }
        let resident = self.state.resident.iter().position(|entry| entry.key == key);
        if refused.is_none() || resident.is_some_and(|index| self.state.resident[index].unsaved) {
            if let Some(index) = resident {
                self.state.resident[index].unsaved = true;
            }
            if self.bridge.publish(&row.instance).await.is_err() {
                return failed("unavailable", None);
            }
            if let Some(index) = resident {
                self.state.resident[index].unsaved = false;
            }
        }
        let revision = self.bridge.identity(&row.instance).await.map_or(row.revision, |(_, revision)| revision);
        let Ok(revision) = self.revision_of(&row.instance, &revision).await else { return failed("unavailable", None) };
        Some(object([("mutationId", text(mutation_id)), ("artifactId", text(artifact_id)), ("revision", text(&revision)), ("duplicate", DslValue::Bool(refused.is_some()))]))
    }

    /// 📣️ The snapshots of every watched artifact that moved since it was last told, each under its watch key.
    pub async fn changes(&mut self) -> Vec<(String, ArtifactReplyV1)> {
        let watched: Vec<(String, DslValue, ArtifactInstanceV1, String)> = self.state.watches.iter().map(|(key, watch)| (key.clone(), watch.artifact.clone(), watch.instance.clone(), watch.revision.clone())).collect();
        let mut replies = Vec::new();
        for (key, artifact, instance, known) in watched {
            let Some(row) = self.opened(vec![instance]).await.pop() else { continue };
            if Some(row.document_id.as_str()) != word(&artifact, "artifactId") {
                continue;
            }
            let Ok((revision, value)) = self.snapshot(&artifact, &row).await else { continue };
            if revision == known {
                continue;
            }
            let Some(watch) = self.state.watches.get_mut(&key) else { continue };
            watch.revision = revision;
            replies.push((key.clone(), artifact_succeeded_v1(&watch.request_id, &watch.action, value)));
        }
        replies
    }

    /// 🧹️ Ends every watch of the requesters `gone` names, releasing what they held.
    pub async fn release_owners(&mut self, gone: impl Fn(&str) -> bool) {
        let keys: Vec<String> = self.state.watches.keys().filter(|key| gone(key.split('\u{0}').next().unwrap_or_default())).cloned().collect();
        for key in keys {
            self.stop(&key).await;
        }
    }
}

fn mutation_of(write: &DslValue) -> DslValue {
    let mut entries = write.get("inputs").and_then(DslValue::as_object).unwrap_or_default().to_vec();
    entries.retain(|(key, _)| key != "mutation");
    entries.extend(write.get("mutation").map(|mutation| ("mutation".to_string(), mutation.clone())));
    DslValue::Object(entries)
}

fn refusal(write: &DslValue, fault: &str) -> DslValue {
    let mut entries = vec![("mutationId".to_string(), write.get("mutationId").cloned().unwrap_or(DslValue::Null))];
    entries.extend(write.get("artifactId").map(|id| ("artifactId".to_string(), id.clone())));
    entries.push(("code".to_string(), text(if INVALID_FAULTS.contains(&fault) { "invalid" } else { "conflict" })));
    entries.push(("reason".to_string(), text(fault)));
    DslValue::Object(entries)
}

impl<B: ArtifactBridgeV1> ArtifactAccessPortV1 for NativeArtifactPortV1<'_, B> {
    async fn kinds(&mut self) -> Result<DslValue, ArtifactRefusalV1> {
        Ok(DslValue::Array(self.bridge.creatable().iter().map(|kind| text(kind)).collect()))
    }

    async fn list(&mut self, space_id: Option<&str>) -> Result<DslValue, ArtifactRefusalV1> {
        let within = |space: &str| space_id.is_none_or(|wanted| wanted == space);
        let open = self.opened(self.bridge.instances().into_iter().filter(|instance| within(&instance.space_id)).collect()).await;
        let entries = open
            .into_iter()
            .map(|row| ArtifactClosedV1 { document_id: row.document_id, kind: row.instance.kind, name: row.instance.name, space_id: row.instance.space_id, writable: row.instance.writable })
            .chain(self.bridge.closed().into_iter().filter(|entry| within(&entry.space_id)));
        let mut seen = std::collections::BTreeSet::new();
        Ok(DslValue::Array(
            entries
                .filter(|entry| seen.insert(entry.document_id.clone()))
                .map(|entry| {
                    let artifact = object([("$schema", text("artifact")), ("spaceId", text(&entry.space_id)), ("artifactId", text(&entry.document_id)), ("kind", text(&entry.kind)), ("pin", text("live"))]);
                    object([("artifact", artifact), ("name", text(&entry.name)), ("writable", DslValue::Bool(entry.writable))])
                })
                .collect(),
        ))
    }

    async fn describe(&mut self, artifact: Option<&DslValue>, kind: Option<&str>, mut control: ArtifactControlV1<'_>) -> Result<DslValue, ArtifactRefusalV1> {
        if let Some(artifact) = artifact {
            let (space_id, artifact_id) = (word(artifact, "spaceId"), word(artifact, "artifactId").unwrap_or_default());
            let key = key_of(space_id, artifact_id);
            self.hold(&key);
            let described = match self.find(space_id, artifact_id, word(artifact, "kind"), &mut control).await {
                Ok(row) => self.described(&row.instance, &row.instance.kind, &row.instance.name).await,
                Err(reason) => Err(unavailable(reason)),
            };
            self.unhold(&key).await;
            return described;
        }
        let kind = kind.unwrap_or_default();
        let title = self.bridge.title(kind);
        if let Some(instance) = self.bridge.instances().into_iter().find(|instance| instance.kind == kind && instance.writable) {
            return self.described(&instance, kind, &title).await;
        }
        let spawned = self.bridge.spawn(kind, &title).await.map_err(unavailable)?;
        let described = self.described(&spawned, kind, &title).await;
        self.bridge.release(&spawned).await;
        described
    }

    async fn read(&mut self, artifact: &DslValue, watch: Option<ArtifactWatchRequestV1<'_>>, mut control: ArtifactControlV1<'_>) -> Result<DslValue, ArtifactRefusalV1> {
        let (space_id, artifact_id) = (word(artifact, "spaceId"), word(artifact, "artifactId").unwrap_or_default());
        let key = key_of(space_id, artifact_id);
        self.hold(&key);
        let read = match self.find(space_id, artifact_id, word(artifact, "kind"), &mut control).await {
            Ok(row) => self.snapshot(artifact, &row).await.map(|snapshot| (row, snapshot)),
            Err(reason) => Err(reason),
        };
        match read {
            Ok((row, (revision, value))) => {
                match watch.filter(|_| word(artifact, "pin") == Some("live")) {
                    Some(watch) => {
                        let kept = Watch { artifact: artifact.clone(), instance: row.instance, revision, action: watch.action.to_string(), request_id: watch.request_id.to_string(), claim: key };
                        self.state.watches.insert(watch.key.to_string(), kept);
                    }
                    None => self.unhold(&key).await,
                }
                Ok(value)
            }
            Err(reason) => {
                self.unhold(&key).await;
                Err(unavailable(reason))
            }
        }
    }

    async fn stop(&mut self, key: &str) {
        if let Some(watch) = self.state.watches.remove(key) {
            self.unhold(&watch.claim).await;
        }
    }

    async fn may_write(&mut self, write: &DslValue) -> bool {
        if word(write, "op") == Some("create") {
            return true;
        }
        let (space_id, artifact_id) = (word(write, "spaceId"), word(write, "artifactId").unwrap_or_default());
        if let Some(row) = self.held(space_id, artifact_id).await {
            return row.instance.writable;
        }
        match space_id.filter(|space| *space != LOCAL) {
            Some(space) => self.bridge.may_share(space),
            None => self.bridge.closed().iter().find(|entry| entry.document_id == artifact_id).is_none_or(|entry| entry.writable),
        }
    }

    async fn begin_writes(&mut self, writes: &[DslValue]) {
        for write in writes.iter().filter(|write| word(write, "op") == Some("update")) {
            let key = key_of(word(write, "spaceId"), word(write, "artifactId").unwrap_or_default());
            self.hold(&key);
            self.state.writing.push(key);
        }
    }

    async fn write(&mut self, write: &DslValue, mut control: ArtifactControlV1<'_>) -> Option<DslValue> {
        match word(write, "op") {
            Some("create") => self.create(write, &control).await,
            _ => self.update(write, &mut control).await,
        }
    }

    async fn end_writes(&mut self) {
        for key in std::mem::take(&mut self.state.writing) {
            self.unhold(&key).await;
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
