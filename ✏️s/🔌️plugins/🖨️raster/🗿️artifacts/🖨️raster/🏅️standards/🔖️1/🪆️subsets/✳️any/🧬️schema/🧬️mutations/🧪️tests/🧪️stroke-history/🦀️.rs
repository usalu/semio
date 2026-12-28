//! 🖌️ Laws of a long painting session (fixture `🔣️.json`, oracle `🟦️.ts`): hundreds of strokes save without their derived
//! inverses, reopen with the same pixels and still undo; two replicas converge after strokes, undo and redo; the longest
//! stroke is authored in parts of one edit that paint what the unsplit stroke paints and undo, redo and replicate as one;
//! only a leaf that skipped that and outgrows one sync message is refused.

use semio_s_artifact_raster_raster_host::raster_document_store_owners;
use semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_document;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{flatten_raster_layers, semio_image_from_rgba8, RasterImagePayload, RasterLayerNode, RasterTransform, SemioImageSnapshot, RASTER_DOCUMENT_SCHEMA};
use semio_s_artifact_raster_raster_mutations::{authored_parts, retire_raster_mutation, stroke_end, stroke_part, RasterMutation, RasterStore};
use semio_s_artifact_raster_raster_mutations_layers::create_layer;
use semio_s_artifact_raster_raster_mutations_pixels::add_layer_asset;
use semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::{stroke_original_key, stroke_parts, PaintStroke, RasterBrush, RasterStrokePoint, RASTER_STROKE_PART_POINTS};
use store::os_store::serialization::ArtifactPackFiles;
use store::os_store::store_schema::ArtifactCommand;

const FIXTURE: &str = include_str!("🔣️.json");
const LAYER: &str = "stroke-history";

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("the stroke history fixture parses")
}

fn number(value: &serde_json::Value) -> u64 {
    value.as_u64().expect("a fixture number")
}

fn bytes(value: &serde_json::Value) -> Vec<u8> {
    value.as_array().expect("a fixture colour").iter().map(|channel| number(channel) as u8).collect()
}

/// 🖌️ A hard, opaque stroke of one dab.
fn dab(diameter: u64, x: u64, y: u64, color: &[u8]) -> RasterMutation {
    RasterMutation::PaintStroke(PaintStroke {
        layer_id: LAYER.into(),
        target: "pixels".into(),
        tool: "brush".into(),
        brush: RasterBrush { pressure_size: false, pressure_opacity: false, size: diameter as f64, hardness: 1.0, opacity: 1.0, color: color.iter().map(|channel| f64::from(*channel) / 255.0).collect() },
        points: vec![RasterStrokePoint { pressure: 255, x: x as f64, y: y as f64 }],
        selection: None,
        split: None,
    })
}

/// 🔢️ Stroke number `index` of the fixture's history.
fn history_dab(fixture: &serde_json::Value, index: u64) -> RasterMutation {
    let history = &fixture["history"];
    let at = |step: usize| number(&history["origin"]) + index * number(&history["steps"][step]) % number(&history["modulus"]);
    let mut color: Vec<u8> = history["colorModuli"].as_array().expect("moduli").iter().map(|modulus| ((index % number(modulus)) as f64 * 255.0 / (number(modulus) - 1) as f64).round() as u8).collect();
    color.push(255);
    dab(number(&fixture["diameter"]), at(0), at(1), &color)
}

async fn run(store: &mut RasterStore, command: ArtifactCommand<RasterMutation>) {
    store.dispatch(command, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("the command applies");
}

async fn apply(store: &mut RasterStore, mutation: RasterMutation) {
    run(store, ArtifactCommand::Apply { mutations: vec![mutation], transaction: None }).await;
}

/// 📂️ A store of `actor` opened from a saved pair.
async fn open(files: &ArtifactPackFiles, actor: &str) -> RasterStore {
    let parsed = store::os_store::text_format::parse_document_pack::<RasterSnapshot, RasterMutation>(&files.pack, &files.spr, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.expect("the saved pair parses");
    let mut store = store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(parsed.into_envelope(), protocol::ActorId(actor.into())).await.expect("a store opens the saved document");
    store.install_document_store_owners_exact(raster_document_store_owners().expect("the Raster owner catalog funds")).map_err(|(error, _)| error).expect("the Raster owner catalog installs");
    store
}

/// 💾️ The saved pair of a new document holding one blank square pixel layer.
async fn blank_document(side: u32) -> ArtifactPackFiles {
    let envelope = store::os_store::document_materialize::create_document_envelope::<RasterSnapshot, RasterMutation>(RASTER_DOCUMENT_SCHEMA, "stroke-history", empty_raster_document(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut store = store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("a fresh store");
    store.install_document_store_owners_exact(raster_document_store_owners().expect("the Raster owner catalog funds")).map_err(|(error, _)| error).expect("the Raster owner catalog installs");
    let layer = RasterLayerNode::Pixel { id: LAYER.into(), name: "Strokes".into(), visible: true, locked: false, clipping: false, alpha_locked: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, width: Some(side), height: Some(side), image_key: None, content: None, style: None };
    apply(&mut store, RasterMutation::CreateLayer(create_layer::mutation::CreateLayer { parent_id: None, index: 0, layer: Box::new(layer) })).await;
    let files = store::os_store::text_format::print_document_pack(store.envelope()).await.expect("the blank document saves");
    semio_os_store_test_support::close_plain_test_store(&mut store);
    files
}

/// 🖼️ The full RGBA of the painted layer.
fn pixels(store: &RasterStore) -> Vec<u8> {
    pixels_of(store.snapshot_ref())
}

fn pixels_of(snapshot: &RasterSnapshot) -> Vec<u8> {
    let key = flatten_raster_layers(&snapshot.layers).into_iter().find_map(|layer| match layer {
        RasterLayerNode::Pixel { image_key: Some(key), .. } => Some(key.clone()),
        _ => None,
    });
    let key = key.expect("the layer shows an image");
    snapshot.assets.get(&key).and_then(|asset| asset.local_owner::<SemioImageSnapshot>()).map(|image| image.frames[0].rgba8.clone()).expect("a materialized image")
}

fn assert_probes(fixture: &serde_json::Value, rgba: &[u8], state: &str) {
    for probe in fixture["probes"].as_array().expect("probes") {
        let at = (number(&probe["y"]) * number(&fixture["canvas"]) + number(&probe["x"])) as usize * 4;
        assert_eq!(rgba[at..at + 4], bytes(&probe[state])[..], "probe {},{} {state}", probe["x"], probe["y"]);
    }
}

#[semio_framework_async_macros::async_test]
async fn a_long_painting_session_saves_without_inverses_reopens_and_still_undoes() {
    let fixture = fixture();
    let history = &fixture["history"];
    let mut painting = open(&blank_document(number(&fixture["canvas"]) as u32).await, "painter").await;
    for index in 0..number(&history["count"]) {
        apply(&mut painting, history_dab(&fixture, index)).await;
    }
    let painted = pixels(&painting);
    assert_probes(&fixture, &painted, "after");
    for envelope in painting.event_log().expect("the event log") {
        assert!(envelope.inverse.payload.is_empty(), "a derived inverse never travels with its envelope");
    }
    let files = store::os_store::text_format::print_document_pack(painting.envelope()).await.expect("the session saves");
    assert!((files.spr.len() as u64) < number(&history["maximumSprBytes"]), "the log holds {} bytes", files.spr.len());
    semio_os_store_test_support::close_plain_test_store(&mut painting);

    let mut reopened = open(&files, "painter").await;
    assert!(reopened.envelope().vcs.edits.iter().all(|edit| !edit.inverse.is_empty()), "replay derives every inverse again");
    assert_eq!(pixels(&reopened), painted, "the reopened document shows the saved pixels");
    let undone = number(&history["undone"]);
    for _ in 0..undone {
        run(&mut reopened, ArtifactCommand::Undo).await;
    }
    assert_probes(&fixture, &pixels(&reopened), "undone");
    for _ in 0..undone {
        run(&mut reopened, ArtifactCommand::Redo).await;
    }
    assert_eq!(pixels(&reopened), painted, "redo restores the saved pixels");
    semio_os_store_test_support::close_plain_test_store(&mut reopened);
}

/// 📡️ Delivers every event of `from` that no replica has seen to `to`, as a relay does.
async fn relay(from: &RasterStore, to: &mut RasterStore, seen: &mut std::collections::HashSet<String>) {
    for envelope in from.event_log().expect("the event log") {
        if seen.insert(envelope.mutation_id.0.clone()) {
            assert!(envelope.inverse.payload.is_empty(), "a derived inverse never travels with its envelope");
            to.ingest_remote(envelope).await.expect("the replica takes the event");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn two_replicas_converge_after_strokes_undo_and_redo() {
    let fixture = fixture();
    let diameter = number(&fixture["diameter"]);
    let files = blank_document(number(&fixture["canvas"]) as u32).await;
    let (mut a, mut b) = (open(&files, "author-a").await, open(&files, "author-b").await);
    let mut seen: std::collections::HashSet<String> = a.event_log().expect("the shared log").into_iter().map(|envelope| envelope.mutation_id.0).collect();
    for (store, side) in [(&mut a, "a"), (&mut b, "b")] {
        for row in fixture["convergence"][side].as_array().expect("strokes") {
            apply(store, dab(diameter, number(&row["x"]), number(&row["y"]), &bytes(&row["color"]))).await;
        }
    }
    relay(&a, &mut b, &mut seen).await;
    relay(&b, &mut a, &mut seen).await;
    let painted = pixels(&a);
    assert_eq!(pixels(&b), painted, "both replicas paint the same pixels");
    assert_eq!(a.snapshot_ref(), b.snapshot_ref());

    run(&mut a, ArtifactCommand::Undo).await;
    relay(&a, &mut b, &mut seen).await;
    assert_ne!(pixels(&a), painted, "undo takes the author's last stroke away");
    assert_eq!(pixels(&b), pixels(&a), "both replicas agree after undo");
    assert_eq!(a.snapshot_ref(), b.snapshot_ref());

    run(&mut a, ArtifactCommand::Redo).await;
    relay(&a, &mut b, &mut seen).await;
    assert_eq!(pixels(&a), painted, "redo brings it back");
    assert_eq!(pixels(&b), painted, "both replicas agree after redo");
    assert_eq!(a.snapshot_ref(), b.snapshot_ref());
    semio_os_store_test_support::close_plain_test_store(&mut a);
    semio_os_store_test_support::close_plain_test_store(&mut b);
}

/// 📏️ The admission the typed operation unit runs before a gesture is recorded.
fn admit(mutation: &RasterMutation) -> Option<String> {
    let footprint = store::os_store::one_item::ArtifactStoreOneItemFootprint::for_gesture_iter::<RasterSnapshot, RasterMutation>([mutation]);
    footprint.err().map(|error| semio_framework_diagnostic::FaultFrom::fault_code(&error).0)
}

#[test]
fn only_a_leaf_that_outgrows_one_sync_message_is_refused_and_an_import_is_not() {
    let fixture = fixture();
    let refusal = &fixture["refusal"];
    assert_eq!(store::os_store::one_item::ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES as u64, number(&refusal["capacity"]));
    for row in refusal["strokes"].as_array().expect("strokes") {
        let jump = number(&row["jump"]);
        let mut stroke = dab(number(&fixture["diameter"]), 0, 0, &[0, 0, 0, 255]);
        if let RasterMutation::PaintStroke(payload) = &mut stroke {
            payload.points = (0..number(&row["points"])).map(|index| { let at = (jump * (index % 2)) as f64 + (index % 64) as f64 / 64.0; RasterStrokePoint::on_grid(at, at) }).collect();
        }
        let expected = row["refused"].as_bool().expect("refused").then(|| "sync.edit-too-large".to_string());
        assert_eq!(admit(&stroke), expected, "{}", row["name"]);
        retire_raster_mutation(stroke);
    }
    let side = number(&refusal["importSide"]) as u32;
    let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let pixels = (0..side as usize * side as usize * 4).map(|index| (index * 31 % 251) as u8).collect();
    let asset = RasterImagePayload::from_owned(semio_image_from_rgba8(side, side, pixels), grant).result.unwrap_or_else(|(error, _)| panic!("{error}")).0;
    let import = RasterMutation::AddLayerAsset(add_layer_asset::mutation::AddLayerAsset { asset_id: "import".into(), asset });
    assert!(protocol::OpBinary::encode_op(&import).expect("the import encodes").len() as u64 > number(&refusal["capacity"]));
    assert_eq!(admit(&import), None, "an import is not bounded by the sync message");
    retire_raster_mutation(import);
}

/// 🎨️ A stroke of `points` with the fixture brush `brush`.
fn brushed(brush: &serde_json::Value, points: Vec<RasterStrokePoint>) -> PaintStroke {
    let real = |name: &str| brush[name].as_f64().expect("a brush number");
    let color = brush["color"].as_array().expect("a brush colour").iter().map(|channel| channel.as_f64().expect("a channel")).collect();
    PaintStroke { layer_id: LAYER.into(), target: "pixels".into(), tool: "brush".into(), brush: RasterBrush { pressure_size: false, pressure_opacity: false, size: real("size"), hardness: real("hardness"), opacity: real("opacity"), color }, points, selection: None, split: None }
}

/// 🖼️ The pixels `mutations` paint on `base`, applied one after the other.
fn painted(base: &RasterSnapshot, mutations: &[RasterMutation]) -> Vec<u8> {
    let mut held: Option<RasterSnapshot> = None;
    for mutation in mutations {
        let next = semio_s_artifact_raster_raster_mutations::text::apply_raster_mutation(held.as_ref().unwrap_or(base), mutation).expect("the mutation applies");
        if let Some(previous) = held.replace(next) {
            semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(previous);
        }
    }
    let after = held.expect("a mutation");
    let rgba = pixels_of(&after);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(after);
    rgba
}

/// 🐍️ The longest stroke: rows of the canvas walked back and forth, each sample off the whole pixel by a grid fraction.
fn longest(split: &serde_json::Value) -> Vec<RasterStrokePoint> {
    let path = &split["path"];
    let origin = path["origin"].as_f64().expect("origin");
    let (row_length, rows, row_step, fraction) = (number(&path["row"]), number(&path["rows"]), number(&path["rowStep"]), number(&path["fraction"]));
    (0..number(&split["points"]))
        .map(|index| {
            let (row, column) = (index / row_length, index % row_length);
            let across = if row % 2 == 0 { column } else { row_length - 1 - column };
            let off = (index % fraction) as f64 / fraction as f64;
            RasterStrokePoint::on_grid(origin + across as f64 + off, origin + (row * row_step % rows) as f64 + off)
        })
        .collect()
}

#[semio_framework_async_macros::async_test]
async fn the_longest_stroke_saves_reopens_undoes_in_one_step_and_converges() {
    let fixture = fixture();
    let split = &fixture["split"];
    assert_eq!(RASTER_STROKE_PART_POINTS as u64, number(&split["partPoints"]));
    let files = blank_document(number(&fixture["canvas"]) as u32).await;
    let (mut a, mut b) = (open(&files, "author-a").await, open(&files, "author-b").await);
    let mut seen: std::collections::HashSet<String> = a.event_log().expect("the shared log").into_iter().map(|envelope| envelope.mutation_id.0).collect();
    apply(&mut a, dab(number(&fixture["diameter"]), 256, 256, &[0, 0, 255, 255])).await;
    let before = pixels(&a);

    let points = longest(split);
    assert_eq!(stroke_parts(points.len()).len() as u64, number(&split["parts"]));
    let whole = RasterMutation::PaintStroke(brushed(&split["brush"], points));
    let expected = painted(a.snapshot_ref(), std::slice::from_ref(&whole));
    assert_ne!(expected, before, "the stroke paints");
    let mutations = authored_parts(vec![whole], "longest");
    assert_eq!(mutations.len() as u64, number(&split["parts"]) + 1, "the parts and the end of the edit");
    for mutation in &mutations {
        assert_eq!(admit(mutation), None, "every operation fits one sync message");
    }
    let edits = a.envelope().vcs.edits.len();
    run(&mut a, ArtifactCommand::Apply { mutations, transaction: None }).await;
    assert_eq!(a.envelope().vcs.edits.len(), edits + 1, "one entry in the history");
    assert!(pixels(&a) == expected, "the parts paint what the unsplit stroke paints");
    assert!(a.snapshot_ref().assets.get(&stroke_original_key("longest")).is_none(), "the kept original leaves with the edit");

    relay(&a, &mut b, &mut seen).await;
    assert!(pixels(&b) == expected, "the second replica shows the same pixels");
    assert_eq!(a.snapshot_ref(), b.snapshot_ref());

    let saved = store::os_store::text_format::print_document_pack(a.envelope()).await.expect("the stroke saves");
    semio_os_store_test_support::close_plain_test_store(&mut a);
    let mut a = open(&saved, "author-a").await;
    assert!(pixels(&a) == expected, "the reopened document shows the saved pixels");

    run(&mut a, ArtifactCommand::Undo).await;
    assert!(pixels(&a) == before, "one undo step takes the whole stroke away");
    relay(&a, &mut b, &mut seen).await;
    assert!(pixels(&b) == before, "both replicas agree after undo");
    assert_eq!(a.snapshot_ref(), b.snapshot_ref());

    run(&mut a, ArtifactCommand::Redo).await;
    assert!(pixels(&a) == expected, "one redo step brings the whole stroke back");
    relay(&a, &mut b, &mut seen).await;
    assert!(pixels(&b) == expected, "both replicas agree after redo");
    assert_eq!(a.snapshot_ref(), b.snapshot_ref());
    semio_os_store_test_support::close_plain_test_store(&mut a);
    semio_os_store_test_support::close_plain_test_store(&mut b);
}

/// ✂️ `stroke` authored in the parts the fixture cuts it into, as one edit.
fn cut(stroke: &PaintStroke, cuts: &[usize]) -> Vec<RasterMutation> {
    let mut from = 0;
    let mut mutations: Vec<RasterMutation> = cuts.iter().copied().chain([stroke.points.len() - 1]).enumerate().map(|(index, to)| {
        let part = stroke_part(stroke, stroke.points[from..=to].to_vec(), index, "seam");
        from = to;
        part
    }).collect();
    mutations.push(stroke_end("seam"));
    mutations
}

#[semio_framework_async_macros::async_test]
async fn a_soft_half_opaque_stroke_shows_no_seam_where_its_parts_meet() {
    let fixture = fixture();
    let seam = &fixture["seam"];
    let points: Vec<RasterStrokePoint> = seam["points"].as_array().expect("points").iter().map(|point| RasterStrokePoint::on_grid(point[0].as_f64().expect("x"), point[1].as_f64().expect("y"))).collect();
    let cuts: Vec<usize> = seam["cuts"].as_array().expect("cuts").iter().map(|cut| number(cut) as usize).collect();
    let mut store = open(&blank_document(number(&fixture["canvas"]) as u32).await, "painter").await;
    let base = store.snapshot_ref();

    let soft = brushed(&seam["brush"], points);
    let unsplit = painted(base, &[RasterMutation::PaintStroke(soft.clone())]);
    assert!(painted(base, &cut(&soft, &cuts)) == unsplit, "the parts paint what the unsplit stroke paints");
    let mut from = 0;
    let apart: Vec<RasterMutation> = cuts.iter().copied().chain([soft.points.len() - 1]).map(|to| {
        let points = soft.points[from..=to].to_vec();
        from = to;
        RasterMutation::PaintStroke(PaintStroke { points, ..soft.clone() })
    }).collect();
    assert!(painted(base, &apart) != unsplit, "separate strokes would darken the joints");

    let mut hard = soft.clone();
    hard.brush.hardness = 1.0;
    let rgba = painted(base, &cut(&hard, &cuts));
    for probe in seam["hardProbes"].as_array().expect("probes") {
        let at = (number(&probe["y"]) * number(&fixture["canvas"]) + number(&probe["x"])) as usize * 4;
        assert_eq!(u64::from(rgba[at + 3]), number(&probe["alpha"]), "probe {},{}", probe["x"], probe["y"]);
    }
    semio_os_store_test_support::close_plain_test_store(&mut store);
}
