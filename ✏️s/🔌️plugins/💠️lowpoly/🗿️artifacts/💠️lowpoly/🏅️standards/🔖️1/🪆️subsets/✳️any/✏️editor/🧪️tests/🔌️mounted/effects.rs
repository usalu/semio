//! 📤️ The mounted host retains effects while the framework settles each operation and acknowledges its pages.
use super::context;
use semio_framework::kernel::Effect;
use semio_plugin::{PluginApp, artifact_app_laws, MountedOwnerPolicyV1};

pub(super) async fn collect(app: &mut context::LowpolyApp) -> Vec<Effect> {
    let (effects, faults) = collect_with_faults(app).await;
    assert!(faults.is_empty(), "mounted operation faults: {faults:?}");
    effects
}

pub(super) async fn collect_with_faults(app: &mut context::LowpolyApp) -> (Vec<Effect>, Vec<String>) {
    let mut effects = Vec::new();
    while let Some(effect) = app.take_typed_operation_effect() {
        effects.push(effect);
    }
    let mut identity = artifact_app_laws::fixture_identity();
    let policy = MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    match artifact_app_laws::settle_registered_typed_operation(&mut app.0, context::INSTANCE, policy, &mut identity, app.1.cx()).await {
        Ok(receipt) => {
            effects.extend(receipt.effects);
            (effects, Vec::new())
        }
        Err(failure) => {
            let fault = failure.contained_fault().unwrap_or_else(|| panic!("mounted operation settlement: {failure:?}"));
            while let Some(effect) = app.take_typed_operation_effect() {
                effects.push(effect);
            }
            (effects, vec![fault.code.0])
        }
    }
}

/// 📜️ A host request can log an unapplied command without changing the editable document history.
pub(super) fn assert_unchanged_edits(before: &semio_framework::kernel::HistoryPatch, mut after: semio_framework::kernel::HistoryPatch, command: &str, kind: &str) {
    after.upserts.retain(|entry| {
        if entry.action_id != command {
            return true;
        }
        assert_eq!(entry.kind, kind);
        assert!(!entry.applied && !entry.revertible && entry.edit_id.is_none());
        assert!(entry.mutations.is_empty() && entry.op_count == 0);
        false
    });
    assert_eq!(after.upserts, before.upserts);
}
