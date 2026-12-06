//! 🔀️ Two CAD editors on one document converge on the same composed archive after a short drop: B misses A's real CAD edits, then catches up and holds the same member identities and bytes.

use semio_plugin::PluginApp;
use semio_plugin::artifact_app_laws::{admit_document_archive_load, dispatch_original_fixture_command, fixture_identity, settle_document_archive_load};
use semio_s_artifact_cad_cad_editor_fixture_dispatch::{close, command_from_action, meta, new_app, settle};

/// 📸️ Whether two apps hold the same CAD snapshot: every archive member with the same identity, owner and exact bytes.
async fn same_cad_snapshot(left: &impl PluginApp, right: &impl PluginApp) -> bool {
    let left = PluginApp::document_archive(left).await.expect("left composed archive");
    let right = PluginApp::document_archive(right).await.expect("right composed archive");
    left.members.len() == right.members.len() && left.members.iter().all(|member| right.members.iter().any(|other| other.reference == member.reference && other.owner == member.owner && other.envelope_pack == member.envelope_pack))
}

#[semio_framework_async_macros::async_test]
async fn cad_editors_converge_after_a_short_connection_drop() {
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut a = new_app().await;
    let mut b = new_app().await;
    for _ in 0..2 {
        dispatch_original_fixture_command(&mut a.0, &command_from_action("addObject", None), &meta("local"), policy, &mut fixture_identity(), a.1.cx()).await.expect("A commits a CAD edit while B is away");
        settle(&mut a).await;
    }
    assert!(!same_cad_snapshot(&a.0, &b.0).await, "B missed A's CAD edits while disconnected");
    let archive = PluginApp::document_archive(&a.0).await.expect("A's archive for the catch-up");
    admit_document_archive_load(&mut b.0, 81, archive, b.1.cx()).expect("B admits A's CAD state on reconnect");
    settle_document_archive_load(&mut b.0, 81, &mut fixture_identity(), b.1.cx()).await.expect("B restores A's CAD state");
    assert!(same_cad_snapshot(&a.0, &b.0).await, "after the reconnect both CAD snapshots are equal");
    dispatch_original_fixture_command(&mut b.0, &command_from_action("addObject", None), &meta("local"), policy, &mut fixture_identity(), b.1.cx()).await.expect("B edits after the reconnect");
    settle(&mut b).await;
    assert!(!same_cad_snapshot(&a.0, &b.0).await, "B's own edit moves its CAD snapshot on");
    close(&mut a);
    close(&mut b);
}
