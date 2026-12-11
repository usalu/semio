//! 📬 Drives an authored mutation through the registered XLSX Store and pays closing custody.

use semio_os_kernel::os_store::ArtifactStore;
use semio_plugin::artifact_app_laws::OriginalFixtureScope;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation;

pub(crate) fn publish_mutation(
    store: &mut ArtifactStore<XlsxSnapshot, XlsxMutation>, scope: &mut OriginalFixtureScope, mutation: XlsxMutation,
) {
    use semio_os_kernel::os_store::one_item::{ArtifactStoreOneItemAdvance, ArtifactStoreOneItemGrant};

    let operation = scope.cx().operation();
    let mut publication = store.begin_member_apply_batch(operation, store.generation_now(), store.content_revision_now(),
        store.local_actor_id().0.clone(), vec![mutation]).unwrap_or_else(|refused| panic!("registered XLSX mutation admission: {}", refused.reason));
    let published = (0..262_144).any(|_| {
        let cx = scope.cx();
        semio_plugin::artifact_app_laws::fixture_next_host_turn(cx).expect("XLSX mutation publication turn");
        let phase = publication.phase();
        let ceiling = cx.original_turn_ceiling().0;
        let mut outcome = None;
        let mut step = None;
        if !cx.with_native_receiving(&mut outcome, |native, issued| {
            let grant = ArtifactStoreOneItemGrant::from_retained(issued);
            step = Some(store.advance_apply_batch_with_turn_ceiling(&mut publication, issued.maximum_copy_bytes, grant, ceiling, native));
            Ok(())
        }).expect("XLSX mutation receiving scope") { return false; }
        cx.settle_receiving_scope().expect("XLSX mutation receiving settlement");
        let outcome = outcome.expect("XLSX mutation receiving outcome");
        assert!(outcome.source_refusal.is_none() && outcome.call.is_ok(), "XLSX receiving refused in {phase:?}: source={:?}, call={:?}, step={step:?}", outcome.source_refusal, outcome.call);
        cx.consume_fuel(publication.last_turn_work());
        let step = step.expect("XLSX mutation publication step").expect("XLSX mutation publication");
        assert!(!matches!(step, ArtifactStoreOneItemAdvance::PreparationRefused), "XLSX mutation preparation refused in {phase:?}: {:?} ({:?})", publication.fault(), publication.receiving_preparation_refusal());
        matches!(step, ArtifactStoreOneItemAdvance::Published(_, _))
    });
    assert!(published, "XLSX mutation publication stalled at {:?}", publication.phase());
    assert!(publication.acknowledge());
    for _ in 0..4096 {
        if !publication.holds_store_custody() { break; }
        let cx = scope.cx();
        semio_plugin::artifact_app_laws::fixture_next_host_turn(cx).expect("XLSX mutation close turn");
        let grant = cx.retained_grant();
        if let Some((receipt, work)) = cx.with_original_source_effect(grant, |_, effect| store.prepare_apply_batch_close(&mut publication, effect)).unwrap() {
            cx.consume_fuel(u64::try_from(work).unwrap());
            if let Some(progress) = receipt.unwrap() { cx.consume_retained(progress).unwrap(); }
        }
    }
    assert!(!publication.holds_store_custody());
    let mut publication = Some(publication);
    assert!(store.handoff_batch_publication_close(&mut publication).unwrap() && publication.is_none());
}
