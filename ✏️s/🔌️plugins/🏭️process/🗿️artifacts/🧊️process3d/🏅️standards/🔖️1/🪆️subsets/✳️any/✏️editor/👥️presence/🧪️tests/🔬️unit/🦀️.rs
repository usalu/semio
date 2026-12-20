//! 👥️ Process3d presence, tested directly: sparse diffs, inverses, codecs, schema agreement and the multi-user part, where every peer's presence converges on every other peer's replica under in-order, duplicated, coalesced and partitioned delivery.
//!
//! The scripted edits, expected sparse members and final states live in the language-agnostic fixture `🧪️tests/🧫️fixtures/presence-peers.json`, which the TypeScript oracle beside this file recomputes with independent arithmetic and validates against the generated schema.

extern crate semio_os_kernel as protocol;

use pack::snapshot::{ArtifactDsl, ArtifactPack};
use protocol::{ColdMutation, ColdMutationDiff, DiffAlgebra, OpBinary, OpText};
use semio_s_artifact_process_process3d_presence::{process3d_presence_is_terminal_empty, process3d_presence_retirement_factory, process3d_presence_store_disposer, Process3dPresence, Process3dPresenceDiff, Process3dPresenceMutation};
use serde_json::Value;
use std::collections::BTreeMap;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/presence-peers.json")).expect("presence fixture parses")
}

fn vector(value: &Value) -> [f64; 3] {
    let items = value.as_array().expect("vector");
    [items[0].as_f64().expect("x"), items[1].as_f64().expect("y"), items[2].as_f64().expect("z")]
}

fn presence_of(value: &Value) -> Process3dPresence {
    Process3dPresence { engagement_input: value["engagementInput"].as_str().expect("engagement").to_string(), camera_position: vector(&value["cameraPosition"]), camera_target: vector(&value["cameraTarget"]), camera_fov: value["cameraFov"].as_f64().expect("fov") }
}

fn mutation_of(set: &Value) -> Process3dPresenceMutation {
    match set["kind"].as_str().expect("kind") {
        "engagement" => Process3dPresenceMutation::SetEngagementInput { value: set["value"].as_str().expect("value").to_string() },
        "camera" => Process3dPresenceMutation::SetCamera { position: vector(&set["position"]), target: vector(&set["target"]), fov: set["fov"].as_f64().expect("fov") },
        other => panic!("unknown presence edit {other}"),
    }
}

fn diff_of(mutation: &Process3dPresenceMutation, base: &Process3dPresence) -> Process3dPresenceDiff {
    <Process3dPresenceMutation as ColdMutation<Process3dPresence>>::diff(mutation, base).into_parts().0
}

fn apply(base: &Process3dPresence, diff: &Process3dPresenceDiff) -> Process3dPresence {
    protocol::apply_diff_cold(diff, base).expect("a presence diff always applies")
}

fn is_empty(diff: &Process3dPresenceDiff) -> bool {
    <Process3dPresenceDiff as DiffAlgebra<Process3dPresence>>::is_empty(diff)
}

fn members(diff: &Process3dPresenceDiff) -> Vec<String> {
    let value: Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(diff)).expect("diff json");
    let mut keys: Vec<String> = value.as_object().expect("diff object").keys().cloned().collect();
    keys.sort();
    keys
}

fn json_of(presence: &Process3dPresence) -> Value {
    serde_json::from_str(&semio_framework_pack_json::to_json_string(presence)).expect("presence json")
}

fn floats(value: &Value) -> Value {
    match value {
        Value::Number(number) => Value::from(number.as_f64().expect("finite number")),
        Value::Array(items) => Value::Array(items.iter().map(floats).collect()),
        Value::Object(members) => Value::Object(members.iter().map(|(key, member)| (key.clone(), floats(member))).collect()),
        other => other.clone(),
    }
}

struct Peers {
    local: BTreeMap<String, Process3dPresence>,
    replica: BTreeMap<String, Process3dPresence>,
}

impl Peers {
    fn new(fixture: &Value) -> Self {
        let default = presence_of(&fixture["default"]);
        let names: Vec<String> = fixture["peers"].as_array().expect("peers").iter().map(|name| name.as_str().expect("peer").to_string()).collect();
        Self { local: names.iter().map(|name| (name.clone(), default.clone())).collect(), replica: names.into_iter().map(|name| (name, default.clone())).collect() }
    }

    fn edit(&mut self, peer: &str, mutation: &Process3dPresenceMutation) -> Process3dPresenceDiff {
        let local = self.local.get_mut(peer).expect("known peer");
        let diff = diff_of(mutation, local);
        *local = apply(local, &diff);
        diff
    }

    fn deliver(&mut self, peer: &str, diff: &Process3dPresenceDiff) {
        let replica = self.replica.get_mut(peer).expect("known peer");
        *replica = apply(replica, diff);
    }

    fn converged(&self) -> bool {
        self.local == self.replica
    }
}

//#region 🔖️Defaults
/// 📐️ The authored default, its JSON projection and the generated schema agree member for member, and a default root owns nothing.
#[semio_framework_async_macros::async_test]
async fn the_default_presence_matches_the_fixture_and_the_generated_schema() {
    let fixture = fixture();
    let default = Process3dPresence::default();
    assert_eq!(default, presence_of(&fixture["default"]));
    assert_eq!(json_of(&default), floats(&fixture["default"]));
    let schema: Value = serde_json::from_str(include_str!("../../🧬️schema/🔣️.json")).expect("generated schema");
    let mut required: Vec<&str> = schema["required"].as_array().expect("required").iter().map(|name| name.as_str().expect("name")).collect();
    required.sort_unstable();
    let mut projected: Vec<String> = json_of(&default).as_object().expect("object").keys().cloned().collect();
    projected.sort();
    assert_eq!(projected, required, "the presence value projects exactly the members the schema requires");
    let properties: Vec<&str> = schema["properties"].as_object().expect("properties").keys().map(String::as_str).collect();
    assert_eq!(properties.len(), required.len(), "the schema declares no member the value does not carry");
    assert!(process3d_presence_is_terminal_empty(&default));
}

/// 🧹️ Only the engagement text is heap the close lane must retire: a root with text is not terminal-empty, and the retirement factory and disposer are constructible.
#[semio_framework_async_macros::async_test]
async fn only_the_engagement_text_makes_a_root_non_terminal() {
    let mut presence = Process3dPresence::default();
    presence.camera_fov = 10.0;
    presence.camera_position = [9.0, 9.0, 9.0];
    assert!(process3d_presence_is_terminal_empty(&presence));
    presence.engagement_input = "cut".into();
    assert!(!process3d_presence_is_terminal_empty(&presence));
    let _factory = process3d_presence_retirement_factory();
    let _disposer = process3d_presence_store_disposer();
}
//#endregion 🔖️Defaults

//#region 🔖️Diffs
/// 🔺️ A presence edit yields a sparse diff naming exactly the members that change, and an edit that changes nothing yields an empty diff.
#[semio_framework_async_macros::async_test]
async fn presence_diffs_are_sparse() {
    let fixture = fixture();
    let default = presence_of(&fixture["default"]);
    for row in fixture["sparse"].as_array().expect("sparse rows") {
        let diff = diff_of(&mutation_of(&row["set"]), &default);
        let declared: Vec<String> = row["touches"].as_array().expect("touches").iter().map(|name| name.as_str().expect("name").to_string()).collect();
        assert_eq!(is_empty(&diff), declared.is_empty(), "{}", row["name"]);
        let mut present: Vec<String> = members(&diff);
        present.sort();
        let mut declared_sorted = declared.clone();
        declared_sorted.sort();
        assert_eq!(present, declared_sorted, "{}: only the changed members travel", row["name"]);
        let applied = apply(&default, &diff);
        if declared.is_empty() {
            assert_eq!(applied, default, "{}", row["name"]);
        } else {
            assert_ne!(applied, default, "{}", row["name"]);
        }
    }
}

/// ↩️ Every scripted edit inverts to the exact base, replays to the exact result (redo), and satisfies the inverse-sum law.
#[semio_framework_async_macros::async_test]
async fn every_scripted_edit_inverts_replays_and_satisfies_the_inverse_sum_law() {
    let fixture = fixture();
    let mut state = presence_of(&fixture["default"]);
    for entry in fixture["script"].as_array().expect("script") {
        let mutation = mutation_of(&entry["set"]);
        let after = apply(&state, &diff_of(&mutation, &state));
        let inverse = <Process3dPresenceMutation as ColdMutation<Process3dPresence>>::inverse(&mutation, &state).expect("inverse");
        let mut restored = after.clone();
        for step in &inverse {
            restored = apply(&restored, &diff_of(step, &restored));
        }
        assert_eq!(restored, state, "undo of {entry}");
        let redone = apply(&restored, &diff_of(&mutation, &restored));
        assert_eq!(redone, after, "redo of {entry}");
        protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation, &state).await;
        state = after;
    }
}

/// 🧮️ Absorbing a later diff keeps the later value per member and every earlier member it does not touch, so a coalesced diff equals the sequential edits; absorbing an empty diff changes nothing.
#[semio_framework_async_macros::async_test]
async fn absorb_is_last_writer_wins_per_member() {
    let base = Process3dPresence::default();
    let first = diff_of(&Process3dPresenceMutation::SetCamera { position: [1.0, 1.0, 1.0], target: [0.0, 0.0, 0.0], fov: 45.0 }, &base);
    let second = diff_of(&Process3dPresenceMutation::SetEngagementInput { value: "cut".into() }, &base);
    let third = diff_of(&Process3dPresenceMutation::SetCamera { position: [2.0, 2.0, 2.0], target: [0.0, 0.0, 0.0], fov: 60.0 }, &base);
    let sequential = [&first, &second, &third].iter().fold(base.clone(), |state, diff| apply(&state, diff));
    let mut coalesced = first.clone();
    coalesced.absorb(second.clone());
    coalesced.absorb(third.clone());
    assert_eq!(apply(&base, &coalesced), sequential);
    assert_eq!(members(&coalesced), ["cameraFov", "cameraPosition", "engagementInput"]);
    let mut untouched = first.clone();
    untouched.absorb(Process3dPresenceDiff::default());
    assert_eq!(untouched, first);
    let mut grouped_left = first.clone();
    let mut inner = second.clone();
    inner.absorb(third.clone());
    grouped_left.absorb(inner);
    assert_eq!(grouped_left, coalesced, "absorb is associative");
}

/// 🧩️ Diffs on disjoint members commute; diffs on the same member resolve to the later one, whatever else travels with it.
#[semio_framework_async_macros::async_test]
async fn disjoint_members_commute_and_the_same_member_takes_the_later_diff() {
    let base = Process3dPresence::default();
    let engagement = diff_of(&Process3dPresenceMutation::SetEngagementInput { value: "cut".into() }, &base);
    let camera = diff_of(&Process3dPresenceMutation::SetCamera { position: [5.0, 5.0, 5.0], target: [1.0, 1.0, 1.0], fov: 20.0 }, &base);
    assert_eq!(apply(&apply(&base, &engagement), &camera), apply(&apply(&base, &camera), &engagement));
    let earlier = diff_of(&Process3dPresenceMutation::SetCamera { position: [7.0, 7.0, 7.0], target: [0.0, 0.0, 0.0], fov: 45.0 }, &base);
    let later = diff_of(&Process3dPresenceMutation::SetCamera { position: [8.0, 8.0, 8.0], target: [0.0, 0.0, 0.0], fov: 45.0 }, &base);
    assert_eq!(apply(&apply(&base, &earlier), &later).camera_position, [8.0, 8.0, 8.0]);
    assert_eq!(apply(&apply(&base, &later), &earlier).camera_position, [7.0, 7.0, 7.0]);
}
//#endregion 🔖️Diffs

//#region 🔖️MultiUser
/// 👥️ Two peers edit their own presence; each edit's diff, delivered in order to the other side's replica, keeps every replica equal to its owner after every step and equal to the fixture's final state at the end.
#[semio_framework_async_macros::async_test]
async fn replicas_converge_after_every_step_under_in_order_delivery() {
    let fixture = fixture();
    let mut peers = Peers::new(&fixture);
    for (index, entry) in fixture["script"].as_array().expect("script").iter().enumerate() {
        let peer = entry["peer"].as_str().expect("peer");
        let diff = peers.edit(peer, &mutation_of(&entry["set"]));
        peers.deliver(peer, &diff);
        assert!(peers.converged(), "step {index} by {peer}");
    }
    for name in ["alice", "bob"] {
        assert_eq!(peers.replica[name], presence_of(&fixture["final"][name]), "{name} final state");
    }
}

/// 🔁️ Delivering every diff twice changes nothing: a presence diff carries absolute member values, so redelivery after a reconnect is idempotent.
#[semio_framework_async_macros::async_test]
async fn redelivery_is_idempotent() {
    let fixture = fixture();
    let mut peers = Peers::new(&fixture);
    for entry in fixture["script"].as_array().expect("script") {
        let peer = entry["peer"].as_str().expect("peer");
        let diff = peers.edit(peer, &mutation_of(&entry["set"]));
        peers.deliver(peer, &diff);
        peers.deliver(peer, &diff);
        assert!(peers.converged());
    }
}

/// 📦️ Coalescing consecutive diffs of one peer into one absorbed diff, as a send queue does under load, reaches the same replica as delivering them one by one.
#[semio_framework_async_macros::async_test]
async fn coalesced_delivery_reaches_the_same_replica() {
    let fixture = fixture();
    let script = fixture["script"].as_array().expect("script");
    for batch in 1..=script.len() {
        let mut peers = Peers::new(&fixture);
        let mut pending: BTreeMap<String, Process3dPresenceDiff> = BTreeMap::new();
        for (index, entry) in script.iter().enumerate() {
            let peer = entry["peer"].as_str().expect("peer").to_string();
            let diff = peers.edit(&peer, &mutation_of(&entry["set"]));
            pending.entry(peer).or_default().absorb(diff);
            if (index + 1) % batch == 0 {
                for (peer, diff) in std::mem::take(&mut pending) {
                    peers.deliver(&peer, &diff);
                }
            }
        }
        for (peer, diff) in std::mem::take(&mut pending) {
            peers.deliver(&peer, &diff);
        }
        assert!(peers.converged(), "batch size {batch}");
    }
}

/// 🔌️ A short partition neither blocks the editing peer nor diverges the replica: the diffs of the partition window are held back, then delivered as one catch-up diff, and the replica equals its owner again.
#[semio_framework_async_macros::async_test]
async fn a_short_partition_catches_up_with_one_absorbed_diff() {
    let fixture = fixture();
    let window = &fixture["partition"];
    let partitioned = window["peer"].as_str().expect("peer");
    let (from, to) = (window["from"].as_u64().expect("from") as usize, window["to"].as_u64().expect("to") as usize);
    let mut peers = Peers::new(&fixture);
    let mut held = Process3dPresenceDiff::default();
    let mut diverged_inside_the_window = false;
    for (index, entry) in fixture["script"].as_array().expect("script").iter().enumerate() {
        let peer = entry["peer"].as_str().expect("peer");
        let diff = peers.edit(peer, &mutation_of(&entry["set"]));
        let inside = peer == partitioned && (from..to).contains(&index);
        if inside {
            held.absorb(diff);
            diverged_inside_the_window |= !peers.converged();
            continue;
        }
        if peer == partitioned && !is_empty(&held) {
            peers.deliver(peer, &std::mem::take(&mut held));
        }
        peers.deliver(peer, &diff);
        assert!(index < to || peers.converged(), "step {index} after the partition");
    }
    assert!(diverged_inside_the_window, "the partition window must actually hold changes back");
    assert!(peers.converged());
}

/// 🧱️ A peer's edit never changes another peer's own root, and a replica is a separate value from its owner's root.
#[semio_framework_async_macros::async_test]
async fn peers_own_independent_roots() {
    let fixture = fixture();
    let default = presence_of(&fixture["default"]);
    let mut peers = Peers::new(&fixture);
    let diff = peers.edit("alice", &Process3dPresenceMutation::SetEngagementInput { value: "alice types".into() });
    assert_eq!(peers.local["bob"], default);
    assert_eq!(peers.replica["alice"], default, "an undelivered edit is not visible on the replica");
    peers.deliver("alice", &diff);
    assert_eq!(peers.replica["alice"].engagement_input, "alice types");
    assert_eq!(peers.replica["bob"], default);
}

/// 🪞️ A diff computed against an already converged replica is empty, so a receiver never echoes an edit back.
#[semio_framework_async_macros::async_test]
async fn a_converged_replica_produces_no_echo() {
    let fixture = fixture();
    let mut peers = Peers::new(&fixture);
    for entry in fixture["script"].as_array().expect("script") {
        let peer = entry["peer"].as_str().expect("peer");
        let mutation = mutation_of(&entry["set"]);
        let diff = peers.edit(peer, &mutation);
        peers.deliver(peer, &diff);
        assert!(is_empty(&diff_of(&mutation, &peers.replica[peer])), "repeating {entry} against the converged replica is an empty diff");
    }
}
//#endregion 🔖️MultiUser

//#region 🔖️Codecs
/// 🔣️ Every state the script reaches round-trips through the canonical JSON, the DSL text, the binary pack and the schema's member names.
#[semio_framework_async_macros::async_test]
async fn every_reached_state_round_trips_through_every_codec() {
    let fixture = fixture();
    let mut states = vec![presence_of(&fixture["default"])];
    for entry in fixture["script"].as_array().expect("script") {
        let last = states.last().expect("state").clone();
        states.push(apply(&last, &diff_of(&mutation_of(&entry["set"]), &last)));
    }
    for state in states {
        let json = semio_framework_pack_json::to_json_string(&state);
        let decoded: Process3dPresence = semio_framework_pack_json::from_json_str(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("json decodes");
        assert_eq!(decoded, state, "json {json}");
        let text = state.print_dsl();
        assert_eq!(Process3dPresence::parse_dsl(&text).expect("dsl parses"), state, "dsl {text}");
        let bytes = state.encode_pack();
        assert_eq!(<Process3dPresence as ArtifactPack>::decode_pack(&bytes).expect("pack decodes"), state, "pack");
    }
}

/// 🚫️ The JSON decoder refuses or ignores unknown members, refuses a missing camera and a vector of the wrong length, and fills the declared defaults for the members that may be absent.
#[semio_framework_async_macros::async_test]
async fn the_json_decoder_enforces_the_declared_shape() {
    let decode = |text: &str| semio_framework_pack_json::from_json_str::<Process3dPresence>(text, semio_framework_pack_json::JsonMemberPolicy::Reject);
    assert!(decode(r#"{"cameraPosition":[1.0,2.0,3.0],"cameraTarget":[0.0,0.0,0.0],"surprise":1}"#).is_err() || decode(r#"{"cameraPosition":[1.0,2.0,3.0],"cameraTarget":[0.0,0.0,0.0],"surprise":1}"#).expect("ignored") == decode(r#"{"cameraPosition":[1.0,2.0,3.0],"cameraTarget":[0.0,0.0,0.0]}"#).expect("plain"), "an unknown member is refused or ignored, never kept");
    assert!(decode(r#"{"engagementInput":"x"}"#).is_err(), "camera is required");
    assert!(decode(r#"{"cameraPosition":[1.0,2.0],"cameraTarget":[0.0,0.0,0.0]}"#).is_err(), "a short vector");
    assert!(decode(r#"{"cameraPosition":[1.0,2.0,3.0],"cameraTarget":[0.0,0.0,0.0],"cameraFov":"wide"}"#).is_err(), "a text fov");
    let sparse = decode(r#"{"cameraPosition":[1.0,2.0,3.0],"cameraTarget":[0.0,0.0,0.0]}"#).expect("a camera alone decodes");
    assert_eq!((sparse.engagement_input.as_str(), sparse.camera_fov), ("", Process3dPresence::default().camera_fov));
}

/// 🧾️ Every scripted edit and its inverse round-trips through the operation text and the operation binary, and a malformed operation line is refused.
#[semio_framework_async_macros::async_test]
async fn every_edit_round_trips_through_the_operation_wire() {
    let fixture = fixture();
    let state = presence_of(&fixture["default"]);
    let mut mutations: Vec<Process3dPresenceMutation> = fixture["script"].as_array().expect("script").iter().map(|entry| mutation_of(&entry["set"])).collect();
    for mutation in mutations.clone() {
        mutations.extend(<Process3dPresenceMutation as ColdMutation<Process3dPresence>>::inverse(&mutation, &state).expect("inverse"));
    }
    for mutation in mutations {
        let line = mutation.print_op();
        assert_eq!(Process3dPresenceMutation::parse_op(&line).expect("op text parses"), mutation, "{line}");
        let bytes = mutation.encode_op().expect("op binary encodes");
        assert_eq!(Process3dPresenceMutation::decode_op(&bytes).expect("op binary decodes"), mutation, "{line}");
    }
    assert!(Process3dPresenceMutation::parse_op("teleport x=1").is_err());
    assert!(Process3dPresenceMutation::parse_op("").is_err());
    assert!(Process3dPresenceMutation::decode_op(&[]).is_err());
}
//#endregion 🔖️Codecs

//#region 🔖️Store
type Roster = protocol::PresenceStore<Process3dPresence, Process3dPresenceMutation>;

/// 🚪️ A peer joins: a roster born from the authored default with both retirement owners installed, exactly what the editor's original presence owners hand the runtime.
fn join() -> Roster {
    let mut store = Roster::new(Process3dPresence::default());
    store.install_local_retirement_factory(process3d_presence_retirement_factory()).expect("local retirement owner installs once");
    store.install_peer_retirement_factory(process3d_presence_retirement_factory()).expect("peer retirement owner installs once");
    store
}

/// 👋️ A peer leaving: the host's bounded close of a roster, one item per turn, until the terminal-empty shell its `Drop` asserts.
struct Leaving {
    disposer: Box<dyn semio_plugin::ArtifactOwnedDisposer<Roster>>,
    closing: semio_plugin::ArtifactColdClose,
}

impl Leaving {
    fn new() -> Self {
        Self { disposer: process3d_presence_store_disposer(), closing: semio_plugin::ArtifactColdClose::new() }
    }

    fn advance(&mut self, store: &mut Roster) -> bool {
        let demand = self.disposer.retirement_demands(store, semio_plugin::PLUGIN_SELF_FUNDED_BODY_BYTES).expect("presence close demand");
        match self.closing.step(&mut *self.disposer, store, semio_plugin::plugin_self_funded_grant(demand, semio_plugin::PLUGIN_SELF_FUNDED_BODY_BYTES)).expect("presence close step") {
            semio_plugin::PluginLifecycleStep::Complete(_) => {
                assert!(self.disposer.terminal_is_empty(store));
                true
            }
            semio_plugin::PluginLifecycleStep::AwaitingInput { reason } => panic!("presence close awaits input: {reason}"),
            semio_plugin::PluginLifecycleStep::Progress(_) | semio_plugin::PluginLifecycleStep::Blocked { .. } => false,
        }
    }

    fn finish(mut self, store: &mut Roster) {
        for _ in 0..1_048_576 {
            if self.advance(store) {
                return;
            }
        }
        panic!("presence roster did not reach its terminal-empty witness")
    }
}

fn leave(mut store: Roster) {
    Leaving::new().finish(&mut store);
}

/// 🚪️ Joining yields the authored default at generation zero with no peer yet, and leaving drains it without a panic.
#[semio_framework_async_macros::async_test]
async fn a_joining_peer_starts_at_the_default_with_an_empty_roster() {
    let store = join();
    assert_eq!(store.local(), &presence_of(&fixture()["default"]));
    assert_eq!(store.generation_now(), 0);
    assert!(store.peers_root().is_empty(), "nobody else is in the roster before a frame arrives");
    assert!(store.peer_retirement_available());
    leave(store);
}

/// 🖱️ Publishing the camera and the engagement text (the cursor and selection of a 3d editor) replaces the local root and bumps the generation once per applied batch, so a heartbeat coalescer sees exactly one change per batch.
#[semio_framework_async_macros::async_test]
async fn publishing_bumps_the_generation_once_per_batch() {
    let mut store = join();
    store.apply(&[Process3dPresenceMutation::SetCamera { position: [1.0, 2.0, 3.0], target: [0.0, 1.0, 0.0], fov: 30.0 }]).await.expect("camera publishes");
    assert_eq!((store.generation_now(), store.local().camera_position, store.local().camera_fov), (1, [1.0, 2.0, 3.0], 30.0));
    store.apply(&[Process3dPresenceMutation::SetEngagementInput { value: "cut".into() }, Process3dPresenceMutation::SetCamera { position: [4.0, 4.0, 4.0], target: [0.0, 0.0, 0.0], fov: 60.0 }]).await.expect("a batch publishes atomically");
    assert_eq!(store.generation_now(), 2, "a two-edit batch is one change");
    assert_eq!((store.local().engagement_input.as_str(), store.local().camera_position), ("cut", [4.0, 4.0, 4.0]));
    store.apply(&[]).await.expect("an empty batch is accepted");
    assert_eq!(store.generation_now(), 2, "an empty batch changes nothing");
    assert!(store.local_read().is_ok(), "the local root stays readable for the broadcaster");
    leave(store);
}

/// 🧭️ A publication carries the generation it was prepared against: a stale item is refused with its mutation handed back and the roster untouched, and the retry against the current generation lands, so a slow link never wedges the editor.
#[semio_framework_async_macros::async_test]
async fn a_stale_publication_is_refused_untouched_and_retried() {
    let mut store = join();
    let receipt = store.apply_one(0, Process3dPresenceMutation::SetEngagementInput { value: "a".into() }).expect("the fresh generation publishes");
    assert_eq!((receipt.generation_before, receipt.generation_after), (0, 1));
    let before = store.local().clone();
    let late = Process3dPresenceMutation::SetEngagementInput { value: "late".into() };
    let (reason, handed_back) = store.apply_one(0, late.clone()).err().expect("generation 0 is stale now");
    assert!(reason.contains("stale"), "{reason}");
    assert_eq!(handed_back, late, "the refused mutation returns to its sender for the retry");
    assert_eq!((store.local(), store.generation_now()), (&before, 1), "a refusal leaves the roster as it was");
    let retried = store.apply_one(store.generation_now(), late).expect("the retry against the current generation lands");
    assert_eq!((retried.generation_before, retried.generation_after, store.local().engagement_input.as_str()), (1, 2, "late"));
    leave(store);
}

/// 🔌️ During a connection shortage the local peer keeps publishing and never blocks: every edit lands locally, the replica falls behind only inside the outage window, and one absorbed catch-up diff brings it back to the live local root.
#[semio_framework_async_macros::async_test]
async fn a_connection_shortage_never_freezes_the_local_peer() {
    let fixture = fixture();
    let window = &fixture["partition"];
    let partitioned = window["peer"].as_str().expect("peer").to_string();
    let (from, to) = (window["from"].as_u64().expect("from") as usize, window["to"].as_u64().expect("to") as usize);
    let mut store = join();
    let mut replica = store.local().clone();
    let mut held = Process3dPresenceDiff::default();
    let mut fell_behind = false;
    for (index, entry) in fixture["script"].as_array().expect("script").iter().enumerate().filter(|(_, entry)| entry["peer"] == partitioned.as_str()) {
        let mutation = mutation_of(&entry["set"]);
        let (before, generation) = (store.local().clone(), store.generation_now());
        store.apply(std::slice::from_ref(&mutation)).await.expect("the local peer publishes whatever the link does");
        assert_eq!(store.generation_now(), generation + 1, "step {index} published locally");
        let diff = diff_of(&mutation, &before);
        if (from..to).contains(&index) {
            held.absorb(diff);
            fell_behind |= store.local() != &replica;
            continue;
        }
        replica = apply(&apply(&replica, &std::mem::take(&mut held)), &diff);
        assert_eq!(&replica, store.local(), "step {index} outside the outage converges at once");
    }
    assert!(fell_behind, "the outage window must actually hold changes back");
    replica = apply(&replica, &std::mem::take(&mut held));
    assert_eq!(&replica, store.local(), "reconnect converges the replica on the live local root");
    leave(store);
}

/// 👋️ After leaving, the roster is closed for good: once its retirement began, a late publication or a second retirement is refused instead of corrupting the terminal state.
#[semio_framework_async_macros::async_test]
async fn a_left_peer_refuses_late_publications() {
    let mut store = join();
    store.apply(&[Process3dPresenceMutation::SetEngagementInput { value: "typing".into() }]).await.expect("publishes while joined");
    let mut leaving = Leaving::new();
    while !store.retirement_started() {
        assert!(!leaving.advance(&mut store), "the close cannot finish before it begins");
    }
    let late = Process3dPresenceMutation::SetEngagementInput { value: "late".into() };
    assert!(store.apply(&[late.clone()]).await.is_err(), "a closed roster admits no publication");
    assert!(store.apply_one(store.generation_now(), late).is_err());
    assert!(store.local_read().is_err(), "a closed roster hands out no local read");
    leaving.finish(&mut store);
}
//#endregion 🔖️Store
