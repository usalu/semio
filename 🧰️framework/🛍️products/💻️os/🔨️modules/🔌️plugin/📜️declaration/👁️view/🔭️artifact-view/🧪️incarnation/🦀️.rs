//! 🧪️ Only a committed mounted snapshot exposes its document incarnation.
use super::*;

#[test]
fn committed_incarnation_requires_a_mounted_committed_snapshot() {
    let history = HistoryView::empty();
    let snapshot = ();
    let grant = semio_framework_value::RetainedCloneGrant::default();
    let policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: grant, maintenance: grant, close: grant };
    let operation = AppRenderOperationContext { app_instance_id: 1, base_revision: semio_framework_job::RevisionId(4), generation: semio_framework_job::Generation(4), canonical_base_revision: [5; 32], mounted_policy: policy };
    let view = ArtifactView::new(&snapshot, &history).with_committed_render_snapshot(Some(7));
    assert_eq!(view.committed_document_incarnation(), None);
    let mut view = ArtifactView::new(&snapshot, &history);
    view.render_operation = Some(operation);
    let view = view.with_committed_render_snapshot(Some(7));
    assert_eq!(view.committed_document_incarnation(), Some(7));
    let view = view.with_committed_render_snapshot(None);
    assert_eq!(view.committed_document_incarnation(), None);
}

#[test]
fn pending_incarnation_requires_the_exact_leased_snapshot() {
    let source = Box::new([1u8]);
    let equal_but_distinct = Box::new([1u8]);
    assert_eq!(exact_pending_incarnation(source.as_ref(), Some(source.as_ref()), Some(7)), Some(7));
    assert_eq!(exact_pending_incarnation(source.as_ref(), Some(equal_but_distinct.as_ref()), Some(7)), None);
    assert_eq!(exact_pending_incarnation(source.as_ref(), None, Some(7)), None);
    assert_eq!(exact_pending_incarnation(source.as_ref(), Some(source.as_ref()), None), None);
}
