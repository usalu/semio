//! 👯️ Two people on one lowpoly document: both replicas converge, and one person's undo keeps the other's edit.
//!
//! An undo is a `Revert` event and the document is the replay of every other edit, so after taking back `first` both
//! replicas hold exactly what `second` alone makes of the common base. The typed pairs also run under the framework's
//! paired-instance laws (`artifact_app_laws`); the selection pairs need a local mesh selection per person, which those
//! laws cannot make, so [`beside`] drives the same exchange with one.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
#[path = "../🧰️support/🦀️.rs"]
mod context;

use crate::context::{action_meta, lowpoly_manifest_for_tests, settle, LowpolyApp, INSTANCE};
use semio_plugin::artifact_app_laws::{self, dispatch_fixture_action, dispatch_original_fixture_command, fixture_identity, meta, new_app_with_registry, settle_history_verb_as, OriginalFixtureCaller, OriginalFixtureScope, UndoMergePair};
use semio_plugin::{ActionMeta, EditorApp, MountedOwnerPolicyV1, PluginApp};
use semio_s_artifact_lowpoly_lowpoly_commands::{add_primitive, mesh_edit::extrude, object::{delete_selection, set_object_transform}, paint::{add_paint_layer, fill_bucket, paint_layer, paint_stroke}, selection::set_active_paint_layer, transform::{rotate_selection, scale_selection, translate_selection}};
use semio_s_artifact_lowpoly_lowpoly_editor::{LowpolyCommand, LowpolyPlayApp};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_lowpoly_lowpoly_view::{document_target_row_id, MESH_INTERACTION_DOMAIN};
use store::os_store::backbone::{Backbone, BackboneMessage, Backbones, MemoryBackbone};

const POLICY: MountedOwnerPolicyV1 = MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;

//#region 🔖️Replica
struct Replica {
    actor: &'static str,
    app: LowpolyApp,
    outbound: MemoryBackbone,
}

impl Replica {
    async fn new(actor: &'static str, channel: &str) -> Self {
        let scope = OriginalFixtureScope::admit();
        let mut app = new_app_with_registry::<EditorApp<LowpolyPlayApp>>(lowpoly_manifest_for_tests, semio_os_kernel::ActorId(actor.into()), POLICY, &mut fixture_identity()).await;
        app.bind_instance_id(INSTANCE).await;
        let uri = format!("{channel}/{actor}");
        let (near, outbound) = MemoryBackbone::pair(&uri, &uri).await;
        app.attach_backbone(Backbones::Memory(near)).await.expect("attach");
        Self { actor, app: LowpolyApp(app, scope), outbound }
    }

    fn meta(&self) -> ActionMeta {
        let mut own = meta(self.actor);
        own.view_state = action_meta().view_state;
        own
    }

    fn document(&self) -> LowpolySnapshot {
        self.app.snapshot().expect("projection")
    }

    async fn edit(&mut self, command: LowpolyCommand) {
        let mut own = self.meta();
        if matches!(&command, LowpolyCommand::PaintStroke(_)) {
            std::sync::Arc::make_mut(own.view_state.as_mut().unwrap()).active_tool_id = Some("brush".into());
        }
        let verb = format!("{}: {:?}", self.actor, std::mem::discriminant(&command));
        dispatch_original_fixture_command(&mut self.app.0, &command, &own, POLICY, &mut fixture_identity(), self.app.1.cx()).await.unwrap_or_else(|fault| panic!("{verb} refused: {fault:?}"));
        settle(&mut self.app, &verb).await;
    }

    async fn pick(&mut self, targets: &[(&str, String)]) {
        let targets: Vec<serde_json::Value> = targets.iter().map(|(granularity, id)| serde_json::json!({ "granularity": granularity, "id": id })).collect();
        let args = semio_framework_value::DslValue::from(&serde_json::json!({ "domainId": MESH_INTERACTION_DOMAIN, "targets": serde_json::to_string(&targets).expect("targets"), "merge": "replace", "method": "pick" }));
        let own = self.meta();
        let admitted = dispatch_fixture_action(&mut self.app.0, "interactionSelect", Some(args), &own, &mut fixture_identity(), self.app.1.cx(), POLICY.close).await.expect("the pick is admitted");
        artifact_app_laws::settle_framework_reserved_admission(&mut self.app.0, admitted, self.app.1.cx()).await.expect("the pick settles");
        settle(&mut self.app, "interactionSelect").await;
    }

    /// 🎚️ One dispatch of a continuous control (the inspector's number field, the gumball): a tick (`commit` false) stays
    /// provisional and is folded onto the document by the tool follower, a commit publishes one edit.
    async fn scrub(&mut self, row: &serde_json::Value, gesture: &str, commit: bool) {
        let mut args = row.clone();
        args["gesture"] = gesture.into();
        args["commit"] = commit.into();
        let own = self.meta();
        let payload = semio_framework_value::DslValue::from(&args);
        artifact_app_laws::dispatch_fixture_app_command(&mut self.app.0, "setObjectTransform", Some(payload), &own, &mut fixture_identity(), self.app.1.cx(), POLICY.close).await.expect("transform gesture admitted");
        settle(&mut self.app, "setObjectTransform").await;
    }

    /// 🔭️ Drives maintenance until the rendered document (committed plus open provisional leaves) differs from the committed
    /// one and `stands` accepts it.
    async fn follow(&mut self, stands: impl Fn(&LowpolySnapshot) -> bool) -> LowpolySnapshot {
        let (fuel, grant) = (OriginalFixtureCaller::turn_fuel(), self.app.1.cx().original_turn_ceiling().0);
        let committed = self.document();
        for _ in 0..OriginalFixtureCaller::maximum_turns() {
            let shown = self.app.0.rendered_snapshot();
            if *shown != committed && stands(&shown) {
                return (*shown).clone();
            }
            artifact_app_laws::fixture_renew_turn(self.app.1.cx(), fuel, grant).expect("renew the follow turn");
            let _ = self.app.0.maintenance_step(self.app.1.cx(), POLICY.maintenance).unwrap_or_else(|fault| panic!("{}: the tool follow failed: {fault:?}", self.actor));
        }
        panic!("{}: the provisional edit was never shown", self.actor)
    }

    async fn history(&mut self, verb: &str) {
        let own = self.meta();
        settle_history_verb_as(&mut self.app.0, verb, &own, INSTANCE, POLICY, &mut fixture_identity(), self.app.1.cx()).await;
    }

    async fn receive(&mut self, from: &mut Replica) {
        let mut envelopes = Vec::new();
        for message in from.outbound.receive().await.expect("the other replica's outbound") {
            if let BackboneMessage::Mutations { envelopes: operations } = message {
                envelopes.extend(protocol::decode_envelopes(&operations).expect("decode envelopes"));
            }
        }
        self.app.0.ingest_operations(&protocol::encode_envelopes(&envelopes), &mut fixture_identity(), self.app.1.cx()).await.expect("the replica takes the events");
        settle(&mut self.app, "receive").await;
    }

    /// 🚨️ No replica may drop or quarantine an edit: no history row ends in an error.
    async fn assert_clean(&mut self) {
        let history = self.app.0.history_snapshot().await.expect("history");
        for row in &history.upserts {
            for mutation in &row.mutations {
                let worst = format!("{:?}", mutation.worst);
                assert!(worst != "Some(Error)" && worst != "Some(Fatal)", "{}: an edit of {:?} ends in {worst}", self.actor, row.author);
            }
        }
    }

    async fn warns(&mut self, code: &str) -> bool {
        self.app.0.history_snapshot().await.expect("history").upserts.iter().flat_map(|row| &row.mutations).any(|mutation| mutation.messages.iter().any(|message| message.code == code))
    }

    async fn close(mut self) {
        self.app.0.detach_backbone().await.expect("the replica releases its backbone");
        self.app.close_fixture();
    }
}

async fn exchange(a: &mut Replica, b: &mut Replica) {
    a.receive(b).await;
    b.receive(a).await;
    a.assert_clean().await;
    b.assert_clean().await;
    assert_eq!(a.document(), b.document(), "the replicas converge");
}

async fn session(channel: &str, setup: &[LowpolyCommand]) -> (Replica, Replica) {
    let mut a = Replica::new("actor-a", channel).await;
    let mut b = Replica::new("actor-b", channel).await;
    for command in setup {
        a.edit(command.clone()).await;
    }
    b.receive(&mut a).await;
    assert_eq!(a.document(), b.document(), "the replicas start alike");
    (a, b)
}

/// 🤝️ `a` and `b` edit without seeing each other, converge, `a` takes its edit back and both hold exactly what `b`'s
/// edit alone makes of the base; redo converges on the merge again.
async fn beside(mut a: Replica, mut b: Replica, first: LowpolyCommand, second: LowpolyCommand) {
    let base = a.document();
    a.edit(first).await;
    b.edit(second).await;
    assert_ne!(a.document(), base, "the first edit changes the document");
    assert_ne!(b.document(), base, "the second edit changes the document");
    let only_second = b.document();
    exchange(&mut a, &mut b).await;
    let merged = a.document();
    a.history("undo").await;
    exchange(&mut a, &mut b).await;
    assert_eq!(a.document(), only_second, "the undo takes back the first edit only");
    a.history("redo").await;
    exchange(&mut a, &mut b).await;
    assert_eq!(a.document(), merged, "the redo returns to the merge");
    a.close().await;
    b.close().await;
}
//#endregion 🔖️Replica

//#region 🔖️Commands
fn vertex(snapshot: &LowpolySnapshot, id: u32) -> (&'static str, String) {
    ("vertex", document_target_row_id(&snapshot.objects[0].id, "vertex", id))
}

fn translate(dx: f32) -> LowpolyCommand {
    LowpolyCommand::TranslateSelection(translate_selection::TranslateSelection { dx, dy: 0.0, dz: 0.0, mode: None, ids: None })
}

fn rotate() -> LowpolyCommand {
    LowpolyCommand::RotateSelection(rotate_selection::RotateSelection { ax: 0.0, ay: 1.0, az: 0.0, angle: 0.5, mode: None, ids: None })
}

fn scale() -> LowpolyCommand {
    LowpolyCommand::ScaleSelection(scale_selection::ScaleSelection { sx: 2.0, sy: 2.0, sz: 2.0, scale_frame: None, mode: None, ids: None })
}

fn stroke(u: f32, v: f32) -> LowpolyCommand {
    LowpolyCommand::PaintStroke(paint_stroke::PaintStroke { object_id: None, u: Some(u), v: Some(v), x: None, y: None, phase: None, reason: None })
}

fn fill() -> LowpolyCommand {
    LowpolyCommand::FillBucket(fill_bucket::FillBucket { object_id: None, u: Some(0.5), v: Some(0.5), x: None, y: None })
}

fn add_layer() -> LowpolyCommand {
    LowpolyCommand::AddPaintLayer(add_paint_layer::AddPaintLayer { object_id: None, name: Some("Detail".into()) })
}

fn layer(op: &str, index: u32, value: &str) -> LowpolyCommand {
    LowpolyCommand::PaintLayer(paint_layer::PaintLayer { object_id: None, op: op.into(), index: Some(index), value_json: Some(value.into()) })
}

fn add_box() -> LowpolyCommand {
    LowpolyCommand::AddPrimitive(add_primitive::AddPrimitive { kind: Some("box".into()) })
}

fn delete() -> LowpolyCommand {
    LowpolyCommand::DeleteSelection(delete_selection::DeleteSelection {})
}
//#endregion 🔖️Commands

//#region 🔖️Selection
/// 🧲️ Move, rotate and scale of one person's vertices beside the other person's move of another and of the same vertex.
#[semio_framework_async_macros::async_test]
async fn selection_motions_converge_and_undo_keeps_the_other_move() {
    for (name, motion) in [("move", translate(0.5)), ("rotate", rotate()), ("scale", scale())] {
        for (overlap, other) in [("apart", 3), ("same", 0)] {
            let (mut a, mut b) = session(&format!("mem://lowpoly-{name}-{overlap}"), &[]).await;
            let base = a.document();
            a.pick(&[vertex(&base, 0), vertex(&base, 1)]).await;
            b.pick(&[vertex(&base, other)]).await;
            beside(a, b, motion.clone(), translate(0.25)).await;
        }
    }
}

/// ↩️ Without another person's edit an undone rotation restores the document bit for bit.
#[semio_framework_async_macros::async_test]
async fn an_undone_rotation_alone_restores_exactly() {
    let (mut a, mut b) = session("mem://lowpoly-rotate-alone", &[]).await;
    let base = a.document();
    a.pick(&[vertex(&base, 0), vertex(&base, 1)]).await;
    a.edit(rotate()).await;
    exchange(&mut a, &mut b).await;
    assert_ne!(a.document(), base, "the rotation moves the vertices");
    a.history("undo").await;
    exchange(&mut a, &mut b).await;
    assert_eq!(a.document(), base);
    a.close().await;
    b.close().await;
}

/// 🔷️ One person extrudes a face while the other moves a vertex of the same mesh: the topology edit of one and the move
/// of the other both survive, and undoing the extrusion keeps the move.
#[semio_framework_async_macros::async_test]
async fn an_extrusion_beside_a_vertex_move_converges() {
    let (mut a, mut b) = session("mem://lowpoly-extrude", &[]).await;
    let base = a.document();
    a.pick(&[("face", document_target_row_id(&base.objects[0].id, "face", 0))]).await;
    b.pick(&[vertex(&base, 0)]).await;
    beside(a, b, LowpolyCommand::Extrude(extrude::Extrude { extrude_distance: Some(0.25) }), translate(0.25)).await;
}

/// 🧱️ Two people extrude different faces of one mesh at once: the later extrusion was made on a mesh that no longer exists, so
/// it folds with a drift warning instead of writing its indices onto the other one, and the mesh stays whole.
#[semio_framework_async_macros::async_test]
async fn two_extrusions_at_once_keep_one_whole_mesh() {
    let (mut a, mut b) = session("mem://lowpoly-two-extrusions", &[]).await;
    let base = a.document();
    let face = |id: u32| ("face", document_target_row_id(&base.objects[0].id, "face", id));
    a.pick(&[face(0)]).await;
    b.pick(&[face(1)]).await;
    let extrude = LowpolyCommand::Extrude(extrude::Extrude { extrude_distance: Some(0.25) });
    a.edit(extrude.clone()).await;
    b.edit(extrude).await;
    let (only_a, only_b) = (a.document(), b.document());
    exchange(&mut a, &mut b).await;
    let merged = a.document();
    assert!(merged == only_a || merged == only_b, "exactly one extrusion holds");
    assert!(merged.objects[0].mesh_state.clone().expect("a mesh").into_mesh().is_ok(), "the mesh decodes");
    assert!(a.warns("mutation.precondition-drifted").await && b.warns("mutation.precondition-drifted").await, "both histories say why the other extrusion holds nothing");
    a.close().await;
    b.close().await;
}

/// 💀️ One person deletes an object while the other moves its vertices: the move folds as a warned no-op and returns
/// with the object when the deletion is undone.
#[semio_framework_async_macros::async_test]
async fn a_deletion_beside_a_vertex_move_converges() {
    let (mut a, mut b) = session("mem://lowpoly-delete", &[add_box()]).await;
    let base = a.document();
    a.pick(&[("object", format!("lowpoly-document.{}", base.objects[0].id))]).await;
    b.pick(&[vertex(&base, 0)]).await;
    beside(a, b, delete(), translate(0.25)).await;
}

/// 👻️ One person moves a vertex of the object the other added, and the other takes the object back.
#[semio_framework_async_macros::async_test]
async fn undoing_an_object_the_other_person_edited_converges() {
    let (mut a, mut b) = session("mem://lowpoly-undo-add", &[]).await;
    let base = a.document();
    a.edit(add_box()).await;
    b.receive(&mut a).await;
    let added = b.document().objects.last().expect("the added box").id.clone();
    b.pick(&[("vertex", document_target_row_id(&added, "vertex", 0))]).await;
    b.edit(translate(0.25)).await;
    exchange(&mut a, &mut b).await;
    a.history("undo").await;
    exchange(&mut a, &mut b).await;
    assert_eq!(a.document(), base, "the added object is gone and nothing else moved");
    a.close().await;
    b.close().await;
}
//#endregion 🔖️Selection

//#region 🔖️Paint
/// 🖌️ Strokes, fills and layer changes of two people, undone by the first.
#[semio_framework_async_macros::async_test]
async fn paint_and_layer_edits_converge_and_undo_keeps_the_other_edit() {
    for (name, setup, first, second) in [
        ("stroke", vec![], stroke(0.25, 0.25), stroke(0.75, 0.75)),
        ("stroke-overlap", vec![], stroke(0.5, 0.5), stroke(0.52, 0.5)),
        ("fill-stroke", vec![], fill(), stroke(0.75, 0.75)),
        ("stroke-fill", vec![], stroke(0.25, 0.25), fill()),
        ("layers", vec![add_layer()], layer("rename", 0, "Ground"), layer("opacity", 1, "0.5")),
    ] {
        let (a, b) = session(&format!("mem://lowpoly-paint-{name}"), &setup).await;
        beside(a, b, first, second).await;
    }
}

/// 🗂️ One person removes the top layer while the other paints on it.
#[semio_framework_async_macros::async_test]
async fn a_removed_layer_beside_a_stroke_on_it_converges() {
    let (a, mut b) = session("mem://lowpoly-layer-removed", &[add_layer()]).await;
    b.edit(LowpolyCommand::SetActivePaintLayer(set_active_paint_layer::SetActivePaintLayer { layer_index: 1 })).await;
    beside(a, b, layer("delete", 1, ""), stroke(0.5, 0.5)).await;
}

/// 🔀️ One person moves a layer while the other paints on it: the stroke follows the layer by its identity, not its index.
#[semio_framework_async_macros::async_test]
async fn a_stroke_follows_its_layer_through_the_other_persons_reorder() {
    for (name, op, index, value) in [("moved", "move", 1, "0"), ("removed-below", "delete", 0, "")] {
        let (mut a, mut b) = session(&format!("mem://lowpoly-layer-{name}"), &[add_layer()]).await;
        let painted = a.document().objects[0].paint_layers[1].id.clone();
        b.edit(LowpolyCommand::SetActivePaintLayer(set_active_paint_layer::SetActivePaintLayer { layer_index: 1 })).await;
        a.edit(layer(op, index, value)).await;
        b.edit(stroke(0.5, 0.5)).await;
        let only_b = b.document();
        exchange(&mut a, &mut b).await;
        let pixels = |snapshot: &LowpolySnapshot| snapshot.objects[0].paint_layers.iter().find(|layer| layer.id == painted).expect("the painted layer").pixels.clone();
        assert_eq!(pixels(&a.document()), pixels(&only_b), "{name}: the stroke lands on the layer its author painted");
        a.history("undo").await;
        exchange(&mut a, &mut b).await;
        assert_eq!(a.document(), only_b, "{name}: the undo restores the stack and keeps the stroke");
        a.close().await;
        b.close().await;
    }
}

/// ⚖️ The framework's paired-instance undo law over the typed pairs: the other person's edit made after `first` arrived,
/// or beside its undo.
#[semio_framework_async_macros::async_test]
async fn the_undo_merge_law_holds_for_paint_and_objects() {
    for (name, setup, first, second) in [
        ("stroke", vec![], stroke(0.25, 0.25), stroke(0.75, 0.75)),
        ("fill", vec![], fill(), stroke(0.75, 0.75)),
        ("layers", vec![add_layer()], layer("rename", 0, "Ground"), layer("opacity", 1, "0.5")),
        ("objects", vec![], add_box(), stroke(0.5, 0.5)),
    ] {
        artifact_app_laws::assert_undo_keeps_replicas_converged::<EditorApp<LowpolyPlayApp>, _, _, _>(
            &format!("mem://lowpoly-law-{name}"),
            || async { lowpoly_manifest_for_tests() },
            &UndoMergePair { setup, first, second },
            |app| app.snapshot().expect("projection"),
            POLICY,
            &mut fixture_identity(),
        )
        .await;
    }
}
//#endregion 🔖️Paint

//#region 🔖️Replay
/// 🧫️ The language-neutral transform rows: the arguments of `setObjectTransform` as a number field sends them.
fn transforms() -> Vec<serde_json::Value> {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/⏪️replay/🔣️.json")).expect("replay fixture");
    fixture["transforms"].as_array().expect("transform rows").clone()
}

/// ⌨️ The plain command of one fixture row: what a sequential replay without any tool press applies.
fn plain(row: &serde_json::Value) -> LowpolyCommand {
    let text = |key: &str| row[key].as_str().expect("row text").to_string();
    LowpolyCommand::SetObjectTransform(set_object_transform::SetObjectTransform { object_id: None, field: text("field"), axis: text("axis"), value: row["value"].as_f64().expect("row value") as f32 })
}

/// 🪞️ A document without its minted ids, which differ between two authoring sessions.
fn shape(snapshot: &LowpolySnapshot) -> Vec<String> {
    snapshot.objects.iter().map(|object| format!("{} {:?} {} {:?} {:?}", object.name, object.transform, object.smooth_shading, object.mesh_state, object.paint_layers.iter().map(|layer| (&layer.name, &layer.blend_mode, &layer.pixels)).collect::<Vec<_>>())).collect()
}

#[derive(Clone, Copy, Debug)]
enum Kind {
    Transform,
    Primitive,
    Mesh,
    Stroke,
    Layer,
}

const KINDS: [Kind; 5] = [Kind::Transform, Kind::Primitive, Kind::Mesh, Kind::Stroke, Kind::Layer];

async fn apply(replica: &mut Replica, kind: Kind) {
    match kind {
        Kind::Transform => replica.scrub(&transforms()[1], "press-kind", true).await,
        Kind::Primitive => replica.edit(add_box()).await,
        Kind::Mesh => {
            let active = replica.document().objects.last().expect("an object").id.clone();
            replica.pick(&[("face", document_target_row_id(&active, "face", 0))]).await;
            replica.edit(LowpolyCommand::Extrude(extrude::Extrude { extrude_distance: Some(0.25) })).await;
        }
        Kind::Stroke => replica.edit(stroke(0.5, 0.5)).await,
        Kind::Layer => replica.edit(add_layer()).await,
    }
}

/// 🧊️ Adding a cube and then entering a number in the inspector keeps the editor alive and applies every row.
#[semio_framework_async_macros::async_test]
async fn a_number_entry_after_adding_a_primitive_applies_like_the_plain_command() {
    let mut scrubbed = Replica::new("actor-a", "mem://lowpoly-entry").await;
    let mut sequential = Replica::new("actor-a", "mem://lowpoly-entry-plain").await;
    scrubbed.edit(add_box()).await;
    sequential.edit(add_box()).await;
    for (index, row) in transforms().iter().enumerate() {
        let gesture = format!("press-{index}");
        let before = shape(&scrubbed.document());
        scrubbed.scrub(row, &gesture, false).await;
        let shown = scrubbed.follow(|_| true).await;
        assert_eq!(shape(&scrubbed.document()), before, "a tick commits nothing");
        scrubbed.scrub(row, &gesture, true).await;
        sequential.edit(plain(row)).await;
        assert_eq!(shape(&shown), shape(&sequential.document()), "the preview of row {index}");
        assert_eq!(shape(&scrubbed.document()), shape(&sequential.document()), "the commit of row {index}");
    }
    scrubbed.assert_clean().await;
    scrubbed.close().await;
    sequential.close().await;
}

/// ↩️ After an undo, and after an undo and redo, an edit of every kind lands exactly as in a session that never undid.
#[semio_framework_async_macros::async_test]
async fn an_edit_of_every_kind_after_undo_and_redo_equals_a_sequential_replay() {
    for kind in KINDS {
        for redo in [false, true] {
            let mut edited = Replica::new("actor-a", &format!("mem://lowpoly-replay-{kind:?}-{redo}")).await;
            let mut sequential = Replica::new("actor-a", &format!("mem://lowpoly-replay-plain-{kind:?}-{redo}")).await;
            edited.edit(add_box()).await;
            sequential.edit(add_box()).await;
            edited.scrub(&transforms()[0], "press-undone", true).await;
            edited.history("undo").await;
            if redo {
                edited.history("redo").await;
                sequential.edit(plain(&transforms()[0])).await;
            }
            apply(&mut edited, kind).await;
            apply(&mut sequential, kind).await;
            assert_eq!(shape(&edited.document()), shape(&sequential.document()), "{kind:?}, redo {redo}");
            edited.assert_clean().await;
            edited.close().await;
            sequential.close().await;
        }
    }
}

/// 👯️ A remote edit arrives under an open press; after the commit, undo and redo both replicas still converge.
#[semio_framework_async_macros::async_test]
async fn a_remote_edit_under_an_open_press_converges_with_undo_and_redo() {
    let (mut a, mut b) = session("mem://lowpoly-press-remote", &[add_box()]).await;
    let row = transforms()[0].clone();
    a.scrub(&row, "press-remote", false).await;
    a.follow(|_| true).await;
    b.edit(stroke(0.5, 0.5)).await;
    let only_b = b.document();
    a.receive(&mut b).await;
    let painted = only_b.objects.last().expect("the box").paint_layers.clone();
    a.follow(|shown| shown.objects.last().is_some_and(|object| object.paint_layers == painted)).await;
    a.scrub(&row, "press-remote", true).await;
    exchange(&mut a, &mut b).await;
    let merged = a.document();
    a.history("undo").await;
    exchange(&mut a, &mut b).await;
    assert_eq!(a.document(), only_b, "the undo takes back the press only");
    a.history("redo").await;
    exchange(&mut a, &mut b).await;
    assert_eq!(a.document(), merged);
    a.close().await;
    b.close().await;
}
//#endregion 🔖️Replay
