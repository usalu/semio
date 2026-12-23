use super::*;
use semio_framework_async::poll::resolve_ready;
use std::cell::Cell;
use std::collections::BTreeSet;

#[derive(Default)]
struct Bridge {
    instances: Vec<(ArtifactInstanceV1, String)>,
    closed: Vec<ArtifactClosedV1>,
    initial: Vec<DslValue>,
    fault: Option<String>,
    applied: Vec<(String, DslValue)>,
    kept: Vec<String>,
    released: Vec<String>,
    sessions: Vec<String>,
    pauses: Vec<u64>,
    failures: Vec<String>,
    read_only: Vec<String>,
    unsent: bool,
    unstorable: BTreeSet<String>,
    children: Vec<ArtifactChildV1>,
    spawned: u32,
    next: u32,
    revision: u64,
}

fn parse(source: &str) -> DslValue {
    semio_framework_pack_json::from_json_str(source, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture JSON")
}

fn fixtures() -> DslValue {
    parse(include_str!("../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗿️artifact-access-port/🧪️tests/🧫️fixtures/🔣️.json"))
}

fn rows<'v>(value: &'v DslValue, key: &str) -> &'v [DslValue] {
    value.get(key).and_then(DslValue::as_array).unwrap_or_default()
}

fn field<'v>(value: &'v DslValue, key: &str) -> &'v str {
    word(value, key).unwrap_or_default()
}

fn words(value: &DslValue, key: &str) -> Vec<String> {
    rows(value, key).iter().filter_map(DslValue::as_str).map(str::to_string).collect()
}

fn flag(value: &DslValue, key: &str) -> bool {
    value.get(key).and_then(DslValue::as_bool) == Some(true)
}

fn sorted(value: &DslValue) -> DslValue {
    match value {
        DslValue::Array(values) => DslValue::Array(values.iter().map(sorted).collect()),
        DslValue::Object(entries) => {
            let mut entries: Vec<_> = entries.iter().map(|(key, value)| (key.clone(), sorted(value))).collect();
            entries.sort_by(|left, right| left.0.cmp(&right.0));
            DslValue::Object(entries)
        }
        other => other.clone(),
    }
}

fn canonical(value: &DslValue) -> String {
    semio_framework_pack_json::to_json_string(&sorted(value))
}

fn child(row: &DslValue) -> ArtifactChildV1 {
    ArtifactChildV1 { slot: field(row, "slot").to_string(), child_id: field(row, "childId").to_string(), value: row.get("value").cloned().unwrap_or(DslValue::Null) }
}

fn closed_row(row: &DslValue, document_id: &str) -> ArtifactClosedV1 {
    ArtifactClosedV1 { document_id: document_id.to_string(), kind: field(row, "kind").to_string(), name: field(row, "name").to_string(), space_id: field(row, "spaceId").to_string(), writable: flag(row, "writable") }
}

impl Bridge {
    fn new(fixtures: &DslValue) -> Self {
        let instances: Vec<(ArtifactInstanceV1, String)> = rows(fixtures, "instances")
            .iter()
            .map(|row| {
                let instance = ArtifactInstanceV1 { plugin_id: field(row, "pluginId").to_string(), instance: row.get("instanceId").and_then(DslValue::as_u64).expect("instance") as u32, kind: field(row, "kind").to_string(), name: field(row, "name").to_string(), space_id: field(row, "spaceId").to_string(), writable: flag(row, "writable") };
                (instance, field(row, "documentId").to_string())
            })
            .collect();
        Self { next: instances.len() as u32, instances, closed: rows(fixtures, "closed").iter().map(|row| closed_row(row, field(row, "documentId"))).collect(), initial: rows(fixtures, "initial").to_vec(), ..Self::default() }
    }

    fn start(&mut self, document_id: &str, kind: &str, name: &str, space_id: &str) -> ArtifactInstanceV1 {
        self.next += 1;
        let instance = ArtifactInstanceV1 { plugin_id: "a".to_string(), instance: self.next, kind: kind.to_string(), name: name.to_string(), space_id: space_id.to_string(), writable: !self.read_only.iter().any(|space| space == space_id) };
        self.instances.push((instance.clone(), document_id.to_string()));
        instance
    }

    fn document(&self, instance: &ArtifactInstanceV1) -> String {
        self.instances.iter().find(|(held, _)| held.instance == instance.instance).map(|(_, document)| document.clone()).unwrap_or_default()
    }
}

impl ArtifactBridgeV1 for Bridge {
    fn instances(&self) -> Vec<ArtifactInstanceV1> {
        self.instances.iter().map(|(instance, _)| instance.clone()).collect()
    }
    fn closed(&self) -> Vec<ArtifactClosedV1> {
        self.closed.iter().filter(|entry| !self.instances.iter().any(|(_, document)| *document == entry.document_id)).cloned().collect()
    }
    fn creatable(&self) -> Vec<String> {
        vec!["s.note".to_string(), "s.sheet".to_string()]
    }
    fn title(&self, kind: &str) -> String {
        format!("Title of {kind}")
    }
    fn may_share(&self, _space_id: &str) -> bool {
        true
    }
    fn unsent(&self, _instance: &ArtifactInstanceV1) -> bool {
        self.unsent
    }
    async fn open(&mut self, document_id: &str) -> Result<ArtifactInstanceV1, String> {
        Ok(self.start(document_id, "note", "Kept", "local"))
    }
    async fn open_shared(&mut self, space_id: &str, artifact_id: &str, kind: &str) -> Result<ArtifactInstanceV1, String> {
        self.sessions.push(format!("{space_id}/{artifact_id}"));
        if self.failures.is_empty() {
            Ok(self.start(artifact_id, kind, "Shared", space_id))
        } else {
            Err(self.failures.remove(0))
        }
    }
    async fn pause(&mut self, milliseconds: u64) {
        self.pauses.push(milliseconds);
    }
    async fn spawn(&mut self, kind: &str, name: &str) -> Result<ArtifactInstanceV1, String> {
        if kind != "note" {
            return Err("kind".to_string());
        }
        self.spawned += 1;
        let document = format!("new-{}", self.spawned);
        Ok(self.start(&document, kind, name, "local"))
    }
    async fn keep(&mut self, instance: &ArtifactInstanceV1) -> Result<(), String> {
        let document = self.document(instance);
        self.kept.push(document);
        Ok(())
    }
    async fn release(&mut self, instance: &ArtifactInstanceV1) {
        let document = self.document(instance);
        self.released.push(document);
        self.instances.retain(|(held, _)| held.instance != instance.instance);
    }
    async fn identity(&self, instance: &ArtifactInstanceV1) -> Option<(String, String)> {
        Some((self.document(instance), self.revision.to_string()))
    }
    async fn content(&self, _instance: &ArtifactInstanceV1, _checkpoint: Option<&str>) -> Result<DslValue, String> {
        Ok(object([("revision", DslValue::uint(self.revision))]))
    }
    async fn children(&self, _instance: &ArtifactInstanceV1) -> Result<Vec<ArtifactChildV1>, String> {
        Ok(self.children.clone())
    }
    async fn description(&self, instance: &ArtifactInstanceV1) -> Result<DslValue, String> {
        Ok(object([("members", DslValue::Array(Vec::new())), ("initial", DslValue::Array(self.initial.clone())), ("mutations", DslValue::Array(vec![object([("id", text(&format!("set-{}", instance.kind)))])]))]))
    }
    async fn claim(&mut self, instance: &ArtifactInstanceV1, document_id: &str) -> Option<String> {
        if let Some((_, document)) = self.instances.iter_mut().find(|(held, _)| held.instance == instance.instance) {
            *document = document_id.to_string();
        }
        None
    }
    async fn apply(&mut self, _instance: &ArtifactInstanceV1, transaction_id: &str, mutation: &DslValue) -> Option<String> {
        if self.fault.is_some() {
            return self.fault.clone();
        }
        if self.applied.iter().any(|(held, _)| held == transaction_id) {
            return Some(ARTIFACT_ALREADY_APPLIED_V1.to_string());
        }
        self.applied.push((transaction_id.to_string(), mutation.clone()));
        self.revision += 1;
        None
    }
    async fn publish(&mut self, instance: &ArtifactInstanceV1) -> Result<(), String> {
        if self.unstorable.contains(&self.document(instance)) { Err("natural-file.archive-not-persisted".to_string()) } else { Ok(()) }
    }
}

fn write(bridge: &mut Bridge, state: &mut ArtifactAccessStateV1, writes: &[DslValue], opened: &Cell<usize>) -> Vec<DslValue> {
    let mut port = NativeArtifactPortV1 { bridge, state };
    resolve_ready(async {
        port.begin_writes(writes).await;
        let mut answers = Vec::new();
        for row in writes {
            let mut opening = || opened.set(opened.get() + 1);
            answers.extend(port.write(row, ArtifactControlV1 { opening: &mut opening, cancelled: &|| false }).await);
        }
        port.end_writes().await;
        answers
    })
}

fn reference(artifact_id: &str, space_id: &str) -> DslValue {
    object([("$schema", text("artifact")), ("spaceId", text(space_id)), ("artifactId", text(artifact_id)), ("kind", text("note")), ("pin", text("live"))])
}

fn read(bridge: &mut Bridge, state: &mut ArtifactAccessStateV1, artifact: &DslValue, watch: Option<&str>) -> Result<DslValue, ArtifactRefusalV1> {
    let mut port = NativeArtifactPortV1 { bridge, state };
    let watch = watch.map(|key| ArtifactWatchRequestV1 { key, action: "a", request_id: key });
    let mut opening = || {};
    resolve_ready(port.read(artifact, watch, ArtifactControlV1 { opening: &mut opening, cancelled: &|| false }))
}

#[test]
fn lists_as_the_shared_fixtures_say() {
    let fixtures = fixtures();
    for row in rows(&fixtures, "list") {
        let (mut bridge, mut state) = (Bridge::new(&fixtures), ArtifactAccessStateV1::default());
        let entries = resolve_ready(NativeArtifactPortV1 { bridge: &mut bridge, state: &mut state }.list(word(row, "spaceId"))).expect("list");
        let ids: Vec<String> = entries.as_array().expect("entries").iter().filter_map(|entry| entry.get("artifact")).map(|artifact| field(artifact, "artifactId").to_string()).collect();
        assert_eq!(ids, words(row, "artifactIds"));
    }
}

#[test]
fn writes_as_the_shared_fixtures_say() {
    let fixtures = fixtures();
    for row in rows(&fixtures, "writes") {
        let name = field(row, "name");
        let (mut bridge, mut state) = (Bridge::new(&fixtures), ArtifactAccessStateV1::default());
        bridge.fault = word(row, "fault").map(str::to_string);
        let writes = [row.get("write").expect("write").clone()];
        if flag(row, "repeat") {
            write(&mut bridge, &mut state, &writes, &Cell::new(0));
        }
        let answers = write(&mut bridge, &mut state, &writes, &Cell::new(0));
        assert_eq!(answers.iter().map(canonical).collect::<Vec<_>>(), [canonical(row.get("answer").expect("answer"))], "{name}");
        let applied = DslValue::Array(bridge.applied.iter().map(|(id, mutation)| DslValue::Array(vec![text(id), mutation.clone()])).collect());
        assert_eq!(canonical(&applied), canonical(row.get("applied").expect("applied")), "{name}");
        if row.get("kept").is_some() {
            assert_eq!(bridge.kept, words(row, "kept"), "{name}");
        }
    }
}

#[test]
fn describes_as_the_shared_fixtures_say() {
    let fixtures = fixtures();
    for row in rows(&fixtures, "describe") {
        let name = field(row, "name");
        let (mut bridge, mut state) = (Bridge::new(&fixtures), ArtifactAccessStateV1::default());
        let target = row.get("target").expect("target");
        let mut opening = || {};
        let described = resolve_ready(NativeArtifactPortV1 { bridge: &mut bridge, state: &mut state }.describe(target.get("artifact"), word(target, "kind"), ArtifactControlV1 { opening: &mut opening, cancelled: &|| false }));
        match word(row, "refused") {
            Some(refused) => assert_eq!(described.map_err(|refusal| format!("{}: {}", refusal.code, refusal.reason.unwrap_or_default())), Err(refused.to_string()), "{name}"),
            None => assert_eq!(canonical(&described.expect("description")), canonical(row.get("value").expect("value")), "{name}"),
        }
        let dropped = row.get("discarded").and_then(DslValue::as_u64).unwrap_or(0);
        assert_eq!(bridge.released.len() as u64, dropped, "{name}");
    }
}

#[test]
fn holds_hub_sessions_only_as_long_as_needed() {
    let fixtures = fixtures();
    for row in rows(&fixtures, "shared") {
        let name = field(row, "name");
        let (mut bridge, mut state) = (Bridge::new(&fixtures), ArtifactAccessStateV1::default());
        bridge.failures = words(row, "failures");
        bridge.read_only = words(row, "readOnly");
        bridge.unsent = flag(row, "unsent");
        let opened = Cell::new(0);
        let answers = write(&mut bridge, &mut state, rows(row, "writes"), &opened);
        assert_eq!(answers.iter().map(canonical).collect::<Vec<_>>(), rows(row, "answers").iter().map(canonical).collect::<Vec<_>>(), "{name}");
        assert_eq!((bridge.sessions.clone(), bridge.released.clone()), (words(row, "opened"), words(row, "released")), "{name}");
        assert_eq!(opened.get() as u64, row.get("opening").and_then(DslValue::as_u64).expect("opening"), "{name}");
        assert_eq!(bridge.pauses, rows(row, "pauses").iter().filter_map(DslValue::as_u64).collect::<Vec<_>>(), "{name}");
        if row.get("releasedAfterAcknowledge").is_some() {
            bridge.unsent = false;
            resolve_ready(NativeArtifactPortV1 { bridge: &mut bridge, state: &mut state }.trim());
            assert_eq!(bridge.released, words(row, "releasedAfterAcknowledge"), "{name}");
        }
    }
}

#[test]
fn a_watched_hub_artifact_keeps_its_session_until_the_watch_stops() {
    let fixtures = fixtures();
    let shared = fixtures.get("sharedRead").expect("shared read");
    let (mut bridge, mut state) = (Bridge::new(&fixtures), ArtifactAccessStateV1::default());
    read(&mut bridge, &mut state, shared.get("artifact").expect("artifact"), Some("p:1\u{0}r")).expect("read");
    assert!(bridge.released.is_empty());
    bridge.revision = 7;
    let changes = resolve_ready(NativeArtifactPortV1 { bridge: &mut bridge, state: &mut state }.changes());
    assert_eq!(changes.len(), 1);
    assert_eq!(resolve_ready(NativeArtifactPortV1 { bridge: &mut bridge, state: &mut state }.changes()).len(), 0);
    resolve_ready(NativeArtifactPortV1 { bridge: &mut bridge, state: &mut state }.release_owners(|owner| owner == "p:1"));
    assert_eq!(bridge.released, words(shared, "released"));
}

#[test]
fn keeps_few_local_programs_resident() {
    let fixtures = fixtures();
    for row in rows(&fixtures, "residency") {
        let name = field(row, "name");
        let ids: Vec<String> = words(row, "watch").into_iter().chain(word(row, "unsaved").map(str::to_string)).chain(words(row, "steps")).collect();
        let (mut bridge, mut state) = (Bridge::new(&fixtures), ArtifactAccessStateV1::default());
        let template = &rows(&fixtures, "closed")[0];
        bridge.closed = ids.iter().collect::<BTreeSet<_>>().into_iter().map(|id| closed_row(template, id)).collect();
        for id in words(row, "watch") {
            read(&mut bridge, &mut state, &reference(&id, "local"), Some(&id)).expect("watch");
        }
        if let Some(id) = word(row, "unsaved") {
            bridge.unstorable.insert(id.to_string());
            let update = object([("op", text("update")), ("mutationId", text("u")), ("artifactId", text(id)), ("mutation", text("set")), ("inputs", DslValue::Object(Vec::new()))]);
            write(&mut bridge, &mut state, &[update], &Cell::new(0));
        }
        for id in words(row, "steps") {
            read(&mut bridge, &mut state, &reference(&id, "local"), None).expect("read");
        }
        assert_eq!(bridge.released, words(row, "released"), "{name}");
    }
}

#[test]
fn two_replicas_that_run_one_create_make_the_same_artifact() {
    let fixtures = fixtures();
    let replicas = fixtures.get("replicas").expect("replicas");
    let row = replicas.get("write").expect("write").clone();
    for _ in 0..2 {
        let (mut bridge, mut state) = (Bridge::new(&fixtures), ArtifactAccessStateV1::default());
        let answers = write(&mut bridge, &mut state, std::slice::from_ref(&row), &Cell::new(0));
        assert_eq!(field(&answers[0], "artifactId"), field(replicas, "artifactId"));
        assert_eq!(bridge.applied.iter().map(|(id, _)| id.clone()).collect::<Vec<_>>(), words(replicas, "transactionIds"));
    }
    assert_ne!(created_artifact_id_v1("other", field(&row, "mutationId")), field(replicas, "artifactId"));
}

#[test]
fn composes_children_as_the_shared_fixtures_say() {
    let fixtures = fixtures();
    for row in rows(&fixtures, "composed") {
        let children: Vec<ArtifactChildV1> = rows(row, "children").iter().map(child).collect();
        let content = composed_content_v1(row.get("content").expect("content").clone(), &children);
        assert_eq!(canonical(&content), canonical(row.get("value").expect("value")), "{}", field(row, "name"));
        assert_eq!(composed_revision_v1("3", &children) == "3", children.is_empty());
    }
}
