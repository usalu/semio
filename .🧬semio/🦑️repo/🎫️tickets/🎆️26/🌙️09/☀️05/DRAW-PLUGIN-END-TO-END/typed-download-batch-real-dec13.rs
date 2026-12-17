
#[test]
fn funded_batch_preserves_pages_budgets_and_terminal_owner() {
 use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
 use semio_framework_value::retained_clone::{RetainedCloneGrant,RetainedCloneProgress};
 use semio_plugin_decl_media::{ArtifactOutputChunks,ArtifactDownloadOutput,TypedDownloadToken,TypedDownloadRead,ARTIFACT_TYPED_DOWNLOAD_BATCH_PAGES};
 fn clock()->Option<u64>{Some(1000)}
 fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:134217728,maximum_capacity_bytes:268435456,maximum_release_bytes:536870912,maximum_depth:4096}}
 let mut parent=OriginalJobFixtureCaller::admit(OperationId(807),Generation(3),stock(),clock,1500,32768);
 let mut media=MediaTransfers {segmented_downloads:ArtifactFixedRegistry::new(),segmented_closures:ArtifactFixedRegistry::new()};
 let token=TypedDownloadToken{receiver:7,operation:42,generation:3,sequence:5,attempt:1};
 let queue=ArtifactOutputChunks::new(20*4096);
 let source:Vec<Vec<u8>>=(0..20u8).map(|i|vec![i;(i as usize+1)*101]).collect();
 for page in &source {queue.push(page.clone()).unwrap();} queue.seal().unwrap();
 let mut owner=ArtifactDownloadOutput::new("x","text/plain",None,queue).unwrap();owner.typed_download_origin=Some(token);
 media.segmented_downloads.insert_admitted(token.operation,owner);
 let mut cx=parent.lend_context();let before=cx.retained_progress();
 let deny=RetainedCloneGrant{maximum_capacity_bytes:0,..stock()};
 let mut denied=None;cx.with_retained_loan(deny,|cx|{denied=Some(media.take_typed_download_chunk(token,cx)?);Ok(())}).unwrap();
 assert!(matches!(denied,Some(TypedDownloadRead::Pending)));
 assert_eq!(cx.retained_progress(),before);
 assert_eq!(media.segmented_downloads.get(token.operation).unwrap().chunks.chunks_remaining(),20);
 let head=std::mem::size_of::<Vec<Vec<u8>>>();
 let per=std::mem::size_of::<Vec<u8>>()+4*std::mem::size_of::<usize>()+std::mem::size_of::<bool>();
 for shortage in [
  RetainedCloneGrant{maximum_items:1,..stock()},
  RetainedCloneGrant{maximum_copy_bytes:head+per-1,..stock()},
  RetainedCloneGrant{maximum_capacity_bytes:std::mem::size_of::<Vec<u8>>()-1,..stock()},
  RetainedCloneGrant{maximum_depth:0,..stock()},
 ] {
  let before=cx.retained_progress();let fuel=cx.fuel_remaining();let mut result=None;
  cx.with_retained_loan(shortage,|cx|{result=Some(media.take_typed_download_chunk(token,cx)?);Ok(())}).unwrap();
  assert!(matches!(result,Some(TypedDownloadRead::Pending)));
  assert_eq!(cx.retained_progress(),before);assert_eq!(cx.fuel_remaining(),fuel);
  assert_eq!(media.segmented_downloads.get(token.operation).unwrap().chunks.chunks_remaining(),20);
 }
 let before=cx.retained_progress();let limited=RetainedCloneGrant{maximum_items:4,..stock()};
 let mut received=None;cx.with_retained_loan(limited,|cx|{received=Some(media.take_typed_download_chunk(token,cx)?);Ok(())}).unwrap();
 let Some(TypedDownloadRead::Chunks(first))=received else {panic!("missing limited batch")};
 assert_eq!(first.len(),3);
 assert_eq!(serde_json::to_string(&first).unwrap(),serde_json::to_string(&source.iter().take(3).collect::<Vec<_>>()).unwrap());
 assert_eq!(cx.retained_progress(),before.checked_add(RetainedCloneProgress{copied_items:4,copied_bytes:std::mem::size_of::<Vec<Vec<u8>>>()+3*per,retained_capacity_bytes:first.capacity()*std::mem::size_of::<Vec<u8>>(),..Default::default()}).unwrap());
 let TypedDownloadRead::Chunks(next)=media.take_typed_download_chunk(token,&mut cx).unwrap() else {panic!("missing full batch")};
 assert_eq!(next.len(),ARTIFACT_TYPED_DOWNLOAD_BATCH_PAGES);
 assert_eq!(serde_json::to_string(&next).unwrap(),serde_json::to_string(&source.iter().skip(3).take(16).collect::<Vec<_>>()).unwrap());
 let TypedDownloadRead::Chunks(last)=media.take_typed_download_chunk(token,&mut cx).unwrap() else {panic!("missing final page")};
 assert_eq!(last.len(),1);assert_eq!(last[0],source[19]);
 assert!(matches!(media.take_typed_download_chunk(token,&mut cx).unwrap(),TypedDownloadRead::Complete));
 let mut close=media.segmented_closures.remove(token.operation).unwrap();
 for _ in 0..65536 {if close.terminal_is_empty(){break}close.close_step(&mut cx,stock()).unwrap();}
 assert!(close.terminal_is_empty());drop(close);drop(cx);parent.retire(stock());
}

#[test]
fn full_wire_batch_is_bounded_and_fuel_shortage_preserves_queue() {
 use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
 use semio_framework_value::retained_clone::RetainedCloneGrant;
 use semio_plugin_decl_media::{ArtifactOutputChunks,ArtifactDownloadOutput,TypedDownloadToken,TypedDownloadRead};
 fn clock()->Option<u64>{Some(1000)}
 fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:134217728,maximum_capacity_bytes:268435456,maximum_release_bytes:536870912,maximum_depth:4096}}
 let mut parent=OriginalJobFixtureCaller::admit(OperationId(807),Generation(3),stock(),clock,1500,1);
 let mut media=MediaTransfers {segmented_downloads:ArtifactFixedRegistry::new(),segmented_closures:ArtifactFixedRegistry::new()};
 let token=TypedDownloadToken{receiver:7,operation:42,generation:3,sequence:5,attempt:1};
 let queue=ArtifactOutputChunks::new(16*4096);
 for i in 0..16u8{queue.push(vec![i;4096]).unwrap();}queue.seal().unwrap();
 let mut owner=ArtifactDownloadOutput::new("x","text/plain",None,queue).unwrap();owner.typed_download_origin=Some(token);
 media.segmented_downloads.insert_admitted(token.operation,owner);
 let mut cx=parent.lend_context();let before=cx.retained_progress();
 assert!(matches!(media.take_typed_download_chunk(token,&mut cx).unwrap(),TypedDownloadRead::Pending));
 assert_eq!(cx.retained_progress(),before);
 assert_eq!(media.segmented_downloads.get(token.operation).unwrap().chunks.chunks_remaining(),16);
 drop(cx);parent.fund_fuel(65536);let mut cx=parent.lend_context();
 let before=cx.retained_progress();let fuel=cx.fuel_remaining();let mut result=None;
 let host=RetainedCloneGrant{maximum_items:17,maximum_copy_bytes:16384,maximum_capacity_bytes:16*std::mem::size_of::<Vec<u8>>(),..stock()};
 cx.with_retained_loan(host,|cx|{result=Some(media.take_typed_download_chunk(token,cx)?);Ok(())}).unwrap();
 let Some(TypedDownloadRead::Chunks(pages))=result else {panic!("missing full batch")};
 let spent=cx.retained_progress();assert_eq!(spent.copied_items-before.copied_items,17);
 assert_eq!(spent.retained_capacity_bytes-before.retained_capacity_bytes,pages.capacity()*std::mem::size_of::<Vec<u8>>());
 assert_eq!(fuel-cx.fuel_remaining(),17);

 assert_eq!(pages.len(),16);assert_eq!(pages.iter().map(Vec::len).sum::<usize>(),65536);
 assert!(pages.iter().enumerate().all(|(i,page)|page.iter().all(|b|*b==i as u8)));
 assert!(matches!(media.take_typed_download_chunk(token,&mut cx).unwrap(),TypedDownloadRead::Complete));
 let mut close=media.segmented_closures.remove(token.operation).unwrap();
 for _ in 0..65536 {if close.terminal_is_empty(){break}close.close_step(&mut cx,stock()).unwrap();}
 assert!(close.terminal_is_empty());drop(close);drop(cx);parent.retire(stock());
}
