//! 📈️ Load budget of the CAD editor unit tests: how many records a whole-document load of the bundled Demo costs, counted by the load's own status (never by wall clock). See [`super`].

use super::*;

/// 🧮️ The records one Demo load may cost, `completed` of `total` of the load's terminal status. Measured in the browser (prototype wasm, 2026-11-29): 65 247. Lower it to the measured native count after each win; never raise it.
const DEMO_LOAD_RECORD_BUDGET: u64 = 65_247;

async fn measured_load(snapshot: CadSnapshot) -> semio_plugin::artifact_app_laws::DocumentLoadMeasure {
    let envelope = store::os_store::document_materialize::create_document_envelope::<CadSnapshot, CadMutation>(CAD_DOCUMENT_SCHEMA, "cad-play", snapshot, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let files = store::os_store::text_format::print_document_pack(&envelope).await.expect("print document pack");
    envelope.retire_unadopted();
    let mut app = new_app().await;
    let measure = load_document_measured(&mut app.0, &files, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("the document loads");
    close(&mut app);
    measure
}

/// 📈️ LAW: loading the bundled Demo finishes (`completed` equals `total`) within [`DEMO_LOAD_RECORD_BUDGET`] records, and costs no fewer records than the empty default document it replaces.
#[semio_framework_async_macros::async_test]
async fn the_demo_document_loads_within_its_record_budget() {
    let demo = <CadSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(semio_s_artifact_cad_cad_examples::PRIMARY_TEXT).expect("the Demo parses");
    let default = measured_load(default_document()).await;
    let demo = measured_load(demo).await;
    assert_eq!(demo.completed, demo.total, "a ready load did all its work: {demo:?}");
    assert!(demo.total <= DEMO_LOAD_RECORD_BUDGET, "the Demo load cost {demo:?} records, budget {DEMO_LOAD_RECORD_BUDGET}; the default document cost {default:?}");
    assert!(default.total <= demo.total, "the default document ({default:?}) must not cost more than the Demo ({demo:?})");
}
