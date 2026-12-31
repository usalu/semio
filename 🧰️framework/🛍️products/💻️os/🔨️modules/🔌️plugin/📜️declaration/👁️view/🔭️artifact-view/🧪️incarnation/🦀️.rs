use super::*;

#[test]
fn committed_incarnation_requires_a_mounted_render() {
    let snapshot = ();
    let history = HistoryView::empty();
    let view = ArtifactView::new(&snapshot, &history).with_committed_render_snapshot(Some(7));
    assert_eq!(view.committed_document_incarnation(), None);
    assert!(view.committed_render_operation().is_none());
}

#[test]
fn committed_incarnation_retains_exact_render_authority() {
    let snapshot = ();
    let history = HistoryView::empty();
    let grant = RetainedCloneGrant::default();
    let operation = AppRenderOperationContext {
        app_instance_id: 23,
        base_revision: semio_framework_job::RevisionId(41),
        generation: semio_framework_job::Generation(59),
        canonical_base_revision: [73; 32],
        mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: grant, maintenance: grant, close: grant },
    };
    let mut view = ArtifactView::new(&snapshot, &history);
    view.render_operation = Some(operation);
    let view = view.with_committed_render_snapshot(Some(7));
    assert_eq!(view.committed_document_incarnation(), Some(7));
    let captured = view.committed_render_operation().unwrap();
    assert!(captured.matches_revision(operation.app_instance_id, operation.base_revision, operation.generation, &operation.canonical_base_revision));
    let cleared = view.with_committed_render_snapshot(None);
    assert_eq!(cleared.committed_document_incarnation(), None);
    assert!(cleared.committed_render_operation().is_none());
    assert!(cleared.render_operation().is_some());
}
