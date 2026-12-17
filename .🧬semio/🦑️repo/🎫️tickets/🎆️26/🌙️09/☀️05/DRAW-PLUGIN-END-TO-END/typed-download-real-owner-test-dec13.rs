
#[test]
fn exact_custody_reads_and_retires_original_queue() {
    use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    use semio_plugin_decl_media::{ArtifactOutputChunks,ArtifactDownloadOutput,TypedDownloadToken,TypedDownloadRead,TypedDownloadRetirement};
    fn clock()->Option<u64>{Some(1000)}
    fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:134217728,maximum_capacity_bytes:268435456,maximum_release_bytes:536870912,maximum_depth:4096}}
    let mut parent=OriginalJobFixtureCaller::admit(OperationId(807),Generation(3),stock(),clock,1500,32768);
    let mut media=MediaTransfers { segmented_downloads: ArtifactFixedRegistry::new(), segmented_closures: ArtifactFixedRegistry::new() };
    let token=TypedDownloadToken{receiver:7,operation:42,generation:3,sequence:5,attempt:1};
    let chunks=ArtifactOutputChunks::new(4096);
    let bytes=vec![7u8,8,9];
    let expected=serde_json::to_string(&bytes).unwrap();
    chunks.push(bytes).unwrap();
    chunks.seal().unwrap();
    let mut output=ArtifactDownloadOutput::new("x","text/plain",None,chunks).unwrap();
    output.typed_download_origin=Some(token);
    media.segmented_downloads.insert_admitted(token.operation,output);
    let mut cx=parent.lend_context();
    for wrong in [TypedDownloadToken{receiver:8,..token},TypedDownloadToken{generation:4,..token},TypedDownloadToken{sequence:6,..token},TypedDownloadToken{attempt:2,..token}] {
        assert_eq!(media.retire_typed_download(wrong,&mut cx).unwrap(),TypedDownloadRetirement::Unknown);
        assert!(matches!(media.take_typed_download_chunk(wrong,&mut cx).unwrap(),TypedDownloadRead::Unknown));
    }
    let before=cx.retained_progress();
    let denied=RetainedCloneGrant{maximum_copy_bytes:0,..stock()};
    assert_eq!(cx.with_retained_loan(denied,|cx|media.retire_typed_download(token,cx)).unwrap(),TypedDownloadRetirement::Pending);
    assert_eq!(cx.retained_progress(),before);
    assert!(media.segmented_downloads.get(token.operation).is_some());
    let TypedDownloadRead::Chunk(actual)=media.take_typed_download_chunk(token,&mut cx).unwrap() else { panic!("missing chunk") };
    assert_eq!(serde_json::to_string(&actual).unwrap(),expected);
    assert!(matches!(media.take_typed_download_chunk(token,&mut cx).unwrap(),TypedDownloadRead::Complete));
    assert!(media.segmented_downloads.get(token.operation).is_none());
    assert!(matches!(media.take_typed_download_chunk(token,&mut cx).unwrap(),TypedDownloadRead::Unknown));
    assert_eq!(media.retire_typed_download(token,&mut cx).unwrap(),TypedDownloadRetirement::Unknown);
    let mut closure=media.segmented_closures.remove(token.operation).unwrap();
    for _ in 0..65536 {
        if closure.terminal_is_empty(){break}
        closure.close_step(&mut cx,stock()).unwrap();
    }
    assert!(closure.terminal_is_empty());
    drop(closure);drop(cx);parent.retire(stock());
}

#[test]
fn early_abort_transfers_unread_owner_and_preserves_successor() {
    use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    use semio_plugin_decl_media::{ArtifactOutputChunks,ArtifactDownloadOutput,TypedDownloadToken,TypedDownloadRead,TypedDownloadRetirement};
    fn clock()->Option<u64>{Some(1000)}
    fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:134217728,maximum_capacity_bytes:268435456,maximum_release_bytes:536870912,maximum_depth:4096}}
    fn finish(mut close:media_export::MediaDownloadRetirement,cx:&mut semio_framework_job::StepContext<'_>) {
        for _ in 0..65536 { if close.terminal_is_empty(){break} close.close_step(cx,stock()).unwrap(); }
        assert!(close.terminal_is_empty());
    }
    let mut parent=OriginalJobFixtureCaller::admit(OperationId(807),Generation(3),stock(),clock,1500,32768);
    let mut media=MediaTransfers { segmented_downloads: ArtifactFixedRegistry::new(), segmented_closures: ArtifactFixedRegistry::new() };
    let token=TypedDownloadToken{receiver:7,operation:42,generation:3,sequence:5,attempt:1};
    let chunks=ArtifactOutputChunks::new(8192);
    chunks.push(vec![1;4096]).unwrap();chunks.push(vec![2;4096]).unwrap();chunks.seal().unwrap();
    let mut output=ArtifactDownloadOutput::new("x","text/plain",None,chunks).unwrap();
    output.typed_download_origin=Some(token);
    media.segmented_downloads.insert_admitted(token.operation,output);
    let mut cx=parent.lend_context();
    assert_eq!(media.retire_typed_download(token,&mut cx).unwrap(),TypedDownloadRetirement::Accepted);
    let original=media.segmented_closures.get(token.operation).unwrap().original.as_ref().unwrap();
    assert_eq!((original.chunks.chunks_remaining(),original.chunks.bytes_remaining()),(2,8192));
    assert!(matches!(media.take_typed_download_chunk(token,&mut cx).unwrap(),TypedDownloadRead::Unknown));
    finish(media.segmented_closures.remove(token.operation).unwrap(),&mut cx);
    let next=TypedDownloadToken{generation:4,..token};
    let chunks=ArtifactOutputChunks::new(4096);
    chunks.push(vec![3;4096]).unwrap();chunks.seal().unwrap();
    let mut output=ArtifactDownloadOutput::new("y","text/plain",None,chunks).unwrap();
    output.typed_download_origin=Some(next);
    media.segmented_downloads.insert_admitted(next.operation,output);
    assert_eq!(media.retire_typed_download(token,&mut cx).unwrap(),TypedDownloadRetirement::Unknown);
    assert_eq!(media.segmented_downloads.get(next.operation).unwrap().chunks.chunks_remaining(),1);
    assert_eq!(media.retire_typed_download(next,&mut cx).unwrap(),TypedDownloadRetirement::Accepted);
    finish(media.segmented_closures.remove(next.operation).unwrap(),&mut cx);
    drop(cx);parent.retire(stock());
}

#[test]
fn cancelled_caller_can_still_transfer_funded_cleanup() {
    use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    use semio_plugin_decl_media::{ArtifactOutputChunks,ArtifactDownloadOutput,TypedDownloadToken,TypedDownloadRetirement};
    fn clock()->Option<u64>{Some(1000)}
    fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:134217728,maximum_capacity_bytes:268435456,maximum_release_bytes:536870912,maximum_depth:4096}}
    let mut parent=OriginalJobFixtureCaller::admit(OperationId(807),Generation(3),stock(),clock,1500,32768);
    let mut media=MediaTransfers { segmented_downloads: ArtifactFixedRegistry::new(), segmented_closures: ArtifactFixedRegistry::new() };
    let token=TypedDownloadToken{receiver:7,operation:42,generation:3,sequence:5,attempt:1};
    let chunks=ArtifactOutputChunks::new(4096);
    chunks.push(vec![1;4096]).unwrap();chunks.seal().unwrap();
    let mut output=ArtifactDownloadOutput::new("x","text/plain",None,chunks).unwrap();
    output.typed_download_origin=Some(token);
    media.segmented_downloads.insert_admitted(token.operation,output);
    parent.cancel().cancel_now();
    let mut cx=parent.lend_context();
    let result=media.retire_typed_download(token,&mut cx).unwrap();
    if result == TypedDownloadRetirement::Accepted {
       let mut close=media.segmented_closures.remove(token.operation).unwrap();
       for _ in 0..65536 {if close.terminal_is_empty(){break} close.close_step(&mut cx,stock()).unwrap();}
       assert!(close.terminal_is_empty());
    } else {
       assert_eq!(result,TypedDownloadRetirement::Pending);
       assert!(media.segmented_downloads.get(token.operation).is_some());
       let output=media.segmented_downloads.remove(token.operation).unwrap();
       let mut close=media_export::MediaDownloadRetirement::pending(output);
       for _ in 0..65536 {if close.terminal_is_empty(){break} close.close_step(&mut cx,stock()).unwrap();}
       assert!(close.terminal_is_empty());
    }
    drop(cx);parent.retire(stock());
    assert_eq!(result,TypedDownloadRetirement::Accepted);
}
