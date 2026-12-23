/// 🔓️ An edit after a checkout is applied on the checked-out state: with nothing after the checkpoint the line continues, with
/// later work the edit starts a new line, the old one keeps every edit, and a tool transaction starts it like an apply.
#[semio_framework_async_macros::async_test]
async fn an_edit_after_a_checkout_is_shown_and_keeps_the_later_work_on_its_line() {
    let add = |delta: i32| vec![DemoMutation::AddN(AddN { delta })];
    let commit = || ArtifactCommand::CommitCheckpoint { message: None, authors: Vec::new() };
    for streamed in [false, true] {
        let mut store = fresh("checkout-then-edit", Some(0)).await;
        let trunk = store.trunk_alternative_id();
        test_support::dispatch_test_command(&mut store, ArtifactCommand::Apply { mutations: add(1), transaction: None }).await.expect("first edit");
        test_support::dispatch_test_command(&mut store, commit()).await.expect("first checkpoint");
        let first = store.envelope().vcs.checkpoints[0].id.clone();
        test_support::dispatch_test_command(&mut store, ArtifactCommand::CheckoutCheckpoint { checkpoint_id: first.clone() }).await.expect("checkout of the latest checkpoint");
        test_support::dispatch_test_command(&mut store, ArtifactCommand::Apply { mutations: add(10), transaction: None }).await.expect("an edit with nothing after the checkpoint");
        assert_eq!((store.snapshot_ref().n, store.active_line_id(), store.envelope().viewer_checkpoint_id.clone(), store.envelope().vcs.alternatives.len()), (Some(11), trunk.clone(), None, 0));
        test_support::dispatch_test_command(&mut store, commit()).await.expect("second checkpoint");
        test_support::dispatch_test_command(&mut store, ArtifactCommand::CheckoutCheckpoint { checkpoint_id: first }).await.expect("checkout of an older checkpoint");
        assert_eq!(store.snapshot_ref().n, Some(1));
        if streamed {
            let transaction = protocol::TransactionRef { id: "tx-0123456789abcdef".into(), tool: "demo#drag".into() };
            test_support::dispatch_test_command(&mut store, ArtifactCommand::AppendTransaction { mutations: add(100), transaction: transaction.clone() }).await.expect("a tool tick after a checkout");
            test_support::dispatch_test_command(&mut store, ArtifactCommand::CommitTransaction { transaction_id: transaction.id }).await.expect("the transaction commits");
        } else {
            test_support::dispatch_test_command(&mut store, ArtifactCommand::Apply { mutations: add(100), transaction: None }).await.expect("an edit after a checkout");
        }
        let branch = store.active_line_id();
        assert_eq!((store.snapshot_ref().n, store.envelope().viewer_checkpoint_id.clone(), store.applied_edit_ids().len()), (Some(101), None, 2));
        assert!(branch != trunk && store.envelope().vcs.alternatives.iter().any(|alternative| alternative.id == branch), "the edit names its new line");
        test_support::dispatch_test_command(&mut store, ArtifactCommand::SwitchAlternative { alternative_id: trunk }).await.expect("the old line");
        assert_eq!(store.snapshot_ref().n, Some(11));
        test_support::dispatch_test_command(&mut store, ArtifactCommand::SwitchAlternative { alternative_id: branch }).await.expect("the new line");
        assert_eq!(store.snapshot_ref().n, Some(101));
    }
}
