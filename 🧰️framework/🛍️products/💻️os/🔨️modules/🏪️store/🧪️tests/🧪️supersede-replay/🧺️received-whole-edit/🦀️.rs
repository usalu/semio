// 🧺️ Received whole edit laws: the operations of one commit that arrive together are one edit at the receiver.

//#region 🧪️ReceivedWholeEditLaws
/// 📮️ Hands every batch the author sent to the receiver.
async fn relay(author: &ChannelBackboneRemote, receiver: &ChannelBackboneRemote) {
    for message in drain_channel_for_test(author).expect("drain the author").into_iter().filter(|message| matches!(message, BackboneMessage::Mutations { .. })) {
        receiver.push(message).await.expect("relay");
    }
}

/// 🧺️ Two commits of one author, one of them of two operations, are two edits at the receiver, and the author's undo of
/// the grouped one is one step there too.
#[semio_framework_async_macros::async_test]
async fn a_received_commit_is_one_edit() {
    let (channel, remote) = ChannelBackbone::pair("received-edit-author").await;
    let mut author = demo_store("received-edit", Some(0)).await;
    author.attach_backbone(Backbones::Channel(channel)).await.expect("attach the author");
    let (inlet, outlet) = ChannelBackbone::pair("received-edit-receiver").await;
    let mut receiver = demo_store("received-edit", Some(0)).await;
    receiver.attach_backbone(Backbones::Channel(inlet)).await.expect("attach the receiver");
    apply(&mut author, vec![add(1)]).await;
    apply(&mut author, vec![add(3), add(4)]).await;
    let authored = author.event_log().expect("log");
    assert!(authored.iter().all(|envelope| envelope.dependencies.is_empty()), "no operation of a commit can wait without the others");
    relay(&remote, &outlet).await;
    receiver.tick().await.expect("the receiver folds");
    assert_eq!(receiver.envelope().vcs.edits.len(), author.envelope().vcs.edits.len());
    assert_eq!(receiver.snapshot_ref().n, Some(8));
    fixture_author(&mut author, ArtifactCommand::Undo).await.expect("undo the grouped commit");
    relay(&remote, &outlet).await;
    receiver.tick().await.expect("the receiver folds the undo");
    assert_eq!(receiver.snapshot_ref().n, Some(1));
    assert_eq!(receiver.snapshot_ref().n, author.snapshot_ref().n);
}
//#endregion 🧪️ReceivedWholeEditLaws
