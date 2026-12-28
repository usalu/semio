//! 🏋️ How long a whole drawing takes to open and save as its history grows, so the history bound can be chosen: under 5 s to
//! open with a head, else a lower bound. Prints a table and asserts nothing.
use semio_framework_trace::HeapWitness;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use std::time::Instant;

#[global_allocator]
static HEAP: HeapWitness = HeapWitness;

type BenchStore = store::ArtifactStore<DrawingSnapshot, DrawingMutation>;

fn golden() -> DrawingSnapshot {
    let record: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧊️first-release/🔣️.json")).expect("release record");
    semio_framework_pack_json::from_json_str(&record["golden"]["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the released document")
}

async fn one_shape_edit(document: &mut BenchStore, at: usize) -> bool {
    let opacity = if at % 2 == 0 { 0.25 } else { 0.75 };
    let json = format!("{{\"mutation\":\"setLayerOpacity\",\"layerId\":\"released-shape\",\"opacity\":{opacity}}}");
    let mutation: DrawingMutation = semio_framework_pack_json::from_json_str(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("a released mutation");
    let command = store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![mutation], transaction: None };
    document.dispatch(command, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.is_ok()
}

#[semio_framework_async_macros::async_test]
#[ignore = "bench: run with --ignored --nocapture"]
async fn a_whole_drawing_by_history_length() {
    println!("| edits | head | open ms | save ms | one more edit ms | pack+spr bytes | peak MiB |");
    println!("|---|---|---|---|---|---|---|");
    'sizes: for edits in [8_000_usize, 32_000, 65_000] {
        let envelope = store::os_store::document_materialize::create_document_envelope::<DrawingSnapshot, DrawingMutation>(semio_s_artifact_draw_drawing_model::DRAWING_DOCUMENT_SCHEMA, "bench", golden(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
        let mut built = store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("a document store");
        built.install_document_store_owners_exact(::semio_os_kernel::os_store::document_store_owners::funded_bounded_artifact_store_owners().expect("document owners"));
        for at in 0..edits {
            if !one_shape_edit(&mut built, at).await {
                println!("| {edits} | skipped: the history holds {at} edits |");
                semio_os_store_test_support::close_plain_test_store(&mut built);
                continue 'sizes;
            }
        }
        let files = built.snapshot_pack().await.expect("the pair saves");
        semio_os_store_test_support::close_plain_test_store(&mut built);
        let log = semio_os_kernel::os_spr::decode_history(&files.spr, &semio_os_kernel::os_spr::DecodeOptions::default()).await.expect("history decodes");
        let bare = semio_os_kernel::os_spr::encode_history(&log, &semio_os_kernel::os_spr::EncodeOptions { write_backwards_section: true, ..Default::default() }).await.expect("history encodes");
        for (head, spr) in [("yes", &files.spr), ("no", &bare)] {
            let before = semio_framework_trace::retained_heap_bytes();
            semio_framework_trace::reset_heap_peak();
            let started = Instant::now();
            let mut document = store::store_from_pair::<DrawingSnapshot, DrawingMutation>(&files.pack, spr, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), || ::semio_os_kernel::os_store::document_store_owners::funded_bounded_artifact_store_owners(), None, &mut |_| std::ops::ControlFlow::Continue(())).await.expect("the pair opens");
            let open = started.elapsed().as_millis();
            let started = Instant::now();
            let saved = document.snapshot_pack().await.expect("the pair saves again");
            let save = started.elapsed().as_millis();
            let started = Instant::now();
            let more = one_shape_edit(&mut document, edits).await;
            let edit = started.elapsed().as_millis();
            let peak = (semio_framework_trace::peak_heap_bytes() - before) as f64 / (1024.0 * 1024.0);
            let edit = if more { edit.to_string() } else { "full".to_string() };
            println!("| {edits} | {head} | {open} | {save} | {edit} | {} | {peak:.1} |", saved.pack.len() + saved.spr.len());
            semio_os_store_test_support::close_plain_test_store(&mut document);
        }
    }
}
