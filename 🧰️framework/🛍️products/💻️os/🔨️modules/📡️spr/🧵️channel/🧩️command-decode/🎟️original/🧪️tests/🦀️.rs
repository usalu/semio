//! 🧪️ Actual Source command cursors match their binary encoder and retire all original allocations.
use semio_os_channel::*;
use protocol::wire::command_ingress::{CommandPageSet,FixedCommandPage,PagedCommand,COMMAND_PAGE_MAXIMUM_BYTES};
use semio_framework_job::{OperationId,Generation,RetainedCloneGrant};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
fn clock()->Option<u64>{Some(1)}
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:128,maximum_copy_bytes:32768,maximum_capacity_bytes:1048576,maximum_release_bytes:1048576,maximum_depth:256}}
fn observed<T>(run:impl FnOnce()->T)->(T,(usize,usize)){let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(run);(result,(heap.requested_bytes,heap.released_bytes))}
fn run(bytes:&[u8],expected:Option<&AppCommand>){
 let(cursor,heap)=observed(||{let mut pages=CommandPageSet::try_new(bytes.len().div_ceil(COMMAND_PAGE_MAXIMUM_BYTES)).unwrap();for page in bytes.chunks(COMMAND_PAGE_MAXIMUM_BYTES){pages.try_push(FixedCommandPage::try_copy_from(page).unwrap()).unwrap()}PagedAppCommandDecodeCursor::new(PagedCommand::try_from_pages(pages).unwrap())});run_cursor(cursor,heap,expected)
}
fn run_encoded(command:&AppCommand){let(cursor,heap)=observed(||PagedAppCommandDecodeCursor::new(semio_framework_async::block_on(encode_app_command(command)).unwrap()));run_cursor(cursor,heap,Some(command))}
fn run_cursor(mut cursor:PagedAppCommandDecodeCursor,heap:(usize,usize),expected:Option<&AppCommand>){
 let stock=grant();let authority=RetainedCloneGrant{maximum_items:1000000,maximum_copy_bytes:268435456,..stock};let mut caller=OriginalJobFixtureCaller::admit(OperationId(818),Generation(1),authority,clock,10000000,10000000);
 let(mut born,mut freed)=heap;let mut output=None;let mut failed=false;
 for _ in 0..100000{if output.is_some(){break}for denied in [RetainedCloneGrant{maximum_items:0,..stock},RetainedCloneGrant{maximum_depth:0,..stock},RetainedCloneGrant{maximum_copy_bytes:0,..stock}]{let before=format!("{cursor:?}");let(result,heap)=observed(||caller.turn(denied,|cx|cursor.step_original(&mut output,cx)));if let Ok(ready)=result{assert!(!ready)}assert_eq!(heap,(0,0));assert_eq!(caller.receipt(),Default::default());assert_eq!(format!("{cursor:?}"),before);assert!(output.is_none())}
  let(result,heap)=observed(||caller.turn(stock,|cx|cursor.step_original(&mut output,cx)));assert_eq!(heap,(caller.receipt().retained_capacity_bytes,caller.receipt().released_bytes));born+=heap.0;freed+=heap.1;if result.is_err(){failed=true;break}
 }
 assert_eq!(!failed,expected.is_some());if let Some(expected)=expected{assert_eq!(output.as_ref().unwrap().original_command(),Some(expected))}
 if let Some(owner)=output.as_mut(){let mut complete=false;for _ in 0..100000{let(result,heap)=observed(||caller.turn(stock,|cx|owner.close_original_step(cx)));assert_eq!(heap,(caller.receipt().retained_capacity_bytes,caller.receipt().released_bytes));born+=heap.0;freed+=heap.1;if result.unwrap(){complete=true;break}}assert!(complete);assert!(owner.terminal_is_empty())}
 let mut complete=false;for _ in 0..100000{let(result,heap)=observed(||caller.turn(stock,|cx|cursor.close_original_step(cx)));assert_eq!(heap,(caller.receipt().retained_capacity_bytes,caller.receipt().released_bytes));born+=heap.0;freed+=heap.1;if result.unwrap(){complete=true;break}}assert!(complete);assert!(cursor.terminal_is_empty());let(result,heap)=observed(||caller.turn(stock,|cx|cursor.close_original_step(cx)));assert!(result.unwrap());assert_eq!(heap,(0,0));assert_eq!(caller.receipt(),Default::default());assert_eq!(born,freed);caller.retire(stock);
}
#[test]
fn original_cursor_decodes_actual_binary_commands_and_keeps_refused_originals(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let seed=[AppCommand::ReadDocument{seq:1},AppCommand::CommandText{seq:300,line:"€".into()},AppCommand::LoadConfig{seq:2,pack:vec![1,2],spr:vec![3]}];
 for(command,row)in seed.iter().zip(law["cases"].as_array().unwrap()){let encoded=semio_framework_async::block_on(encode_app_command(command)).unwrap();let fixture:Vec<u8>=row["wire"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap()as u8).collect();assert_eq!(encoded.page_len(),1);assert_eq!(encoded.front_page().unwrap().as_slice(),fixture);run(&fixture,Some(command));run_encoded(command);let mut trailing=fixture;trailing.push(0);run(&trailing,None)}
 let commands=[
 AppCommand::ConfigCommand{seq:1,command:vec![1;5000]},AppCommand::Command{seq:2,command:vec![1;17],view_state:vec![2;31]},AppCommand::ContextMenu{seq:3,request:vec![1;7]},AppCommand::ArtifactCommand{seq:4,command:vec![1;9]},
 AppCommand::PureCommand{seq:5,command:vec![1;3],head:vec![2;5]},AppCommand::MediaIn{seq:6,port:"é".into(),descriptor:vec![1;7],data:vec![2;11]},AppCommand::MediaOut{seq:7,port:"o".into(),request:vec![1;13]},AppCommand::MediaFingerprint{seq:8,port:"f".into()},
 AppCommand::TransactionPrepare{seq:9,txn_id:"t".into(),mutation_id:"m".into(),payload:vec![1;17],prepared_ops:vec![vec![1;3],vec![2;5]],origin:vec![3;7],prepared_child_ops:vec![4;11]},AppCommand::TransactionCommit{seq:10,txn_id:"t".into()},AppCommand::TransactionRollback{seq:11,txn_id:"t".into()},AppCommand::TransactionUndo{seq:12,group_id:"g".into()},AppCommand::TransactionRedo{seq:13,group_id:"g".into()},
 AppCommand::LoadWindowConfig{seq:14,entry:WindowConfigPackEntry{window_id:"w".into(),window_kind_id:"k".into(),envelope_pack:vec![1;23]}},
 AppCommand::LoadDocumentArchive{seq:15,archive:DocumentArchivePack{parent_pack:vec![1;3],parent_spr:vec![2;5],members:vec![OwnedDocumentMemberPackEntry{ordinal:7,envelope_pack:vec![3;11],..Default::default()}]}},AppCommand::MergeDocumentArchive{seq:16,archive:DocumentArchivePack::default()},
 AppCommand::SubmitMediaExport{seq:17,port:"p".into(),expected_parent_document_id:"d".into(),expected_base_revision:8,checkpoint_id:Some("😀".into()),variant:4294967295},AppCommand::SubmitMediaExport{seq:18,port:"p".into(),expected_parent_document_id:"d".into(),expected_base_revision:8,checkpoint_id:None,variant:0},
 AppCommand::PollMediaExport{seq:19,handle:MediaExportHandleWire{app_instance_id:4,parent_document_id:"d".into(),operation_id:1,base_revision:2,generation:3}},AppCommand::LocalInteractionQuery{seq:20,command:protocol::LocalInteractionQueryCommand::Read{request_id:9}},
 AppCommand::ReadConfig{seq:21},AppCommand::ReadChildren{seq:22},AppCommand::ReadHistory{seq:23},AppCommand::ReadDraft{seq:25},AppCommand::ReadState{seq:32,query:br#"{"part":"config"}"#.to_vec()},AppCommand::SetMergePolicy{seq:33,policy:2},AppCommand::ResolveConflict{seq:34,conflict_id:"conflict-ä".into(),resolution:1},AppCommand::ApplyViewOps{seq:26,held:9,config_ops:vec![1,2],draft_ops:vec![3]},AppCommand::ReadConflicts{seq:24},AppCommand::ReadWindowConfigs{seq:25},AppCommand::ReadDocumentArchive{seq:26},AppCommand::ReadDocumentIdentity{seq:27},AppCommand::ReadChildHeads{seq:28},AppCommand::PollDocumentArchiveLoad{seq:29,operation:2},AppCommand::CancelDocumentArchiveLoad{seq:30,operation:2},AppCommand::AcknowledgeDocumentArchiveLoad{seq:31,operation:2}
 ];
 for command in commands{run_encoded(&command)}
 run(&[2,1,2,0xc0,0x80],None);run(&[7,128,128,128,128,128,128,128,128,128,2],None);run(&[37,1,1,b'p',1,b'd',0,2],None);
}
#[test]
fn a_field_larger_than_the_finite_stock_faults_typed_within_bounded_turns(){
 let stock=RetainedCloneGrant{maximum_items:128,maximum_copy_bytes:32768,maximum_capacity_bytes:65536,maximum_release_bytes:1048576,maximum_depth:256};
 let command=AppCommand::ConfigCommand{seq:1,command:vec![7;200_000]};
 let mut cursor=PagedAppCommandDecodeCursor::new(semio_framework_async::block_on(encode_app_command(&command)).unwrap());
 let authority=RetainedCloneGrant{maximum_items:1000000,maximum_copy_bytes:268435456,..stock};let mut caller=OriginalJobFixtureCaller::admit(OperationId(819),Generation(1),authority,clock,10000000,10000000);
 let mut output=None;let mut fault=None;
 for turn in 0..64{match caller.turn(stock,|cx|cursor.step_original(&mut output,cx)){Err(failure)=>{fault=Some((turn,failure));break},Ok(ready)=>assert!(!ready)}}
 let(turn,failure)=fault.expect("an unaffordable field reservation faults instead of idling");
 assert!(turn<16,"the fault surfaces promptly, not after {turn} turns");
 assert_eq!(failure.primary_value().map(|error|error.kind),Some(semio_framework_value::ValueRefusalKind::OwnershipLimit));
 assert!(output.is_none());
 let mut closed=false;for _ in 0..100000{if caller.turn(stock,|cx|cursor.close_original_step(cx)).unwrap(){closed=true;break}}assert!(closed);caller.retire(stock);
}

/// 📦️ A large Pack or SPR retains its exact bytes while closing each page under the mounted grant.
#[test]
fn large_load_parent_is_paged_and_retires_under_the_close_grant() {
    use semio_framework_value::ByteReadSource;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let law = &fixture["largeArchiveParent"];
    let period = law["period"].as_u64().unwrap();
    let stock = RetainedCloneGrant { maximum_release_bytes: law["releaseBytes"].as_u64().unwrap() as usize, ..grant() };
    let authority = RetainedCloneGrant {
        maximum_items: 1_000_000, maximum_copy_bytes: 268_435_456,
        maximum_capacity_bytes: 8 << 20, maximum_release_bytes: 8 << 20, ..stock
    };
    for (index, case) in law["cases"].as_array().unwrap().iter().enumerate() {
        let pack: Vec<_> = (0..case["packBytes"].as_u64().unwrap()).map(|i| (i % period) as u8).collect();
        let spr: Vec<_> = (0..case["sprBytes"].as_u64().unwrap()).map(|i| ((i + 1) % period) as u8).collect();
        let paged_pack = case["pagedPack"].as_bool().unwrap();
        let archive = DocumentArchivePack { parent_pack: pack.clone(), parent_spr: spr.clone(), members: Vec::new() };
        let copy = case["command"] == "copy";
        let command = if copy { AppCommand::CopyDocumentArchive { seq: 15, archive } } else { AppCommand::LoadDocumentArchive { seq: 15, archive } };
        let encoded = semio_framework_async::block_on(encode_app_command(&command)).unwrap();
        let mut cursor = PagedAppCommandDecodeCursor::new(encoded);
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(820 + index as u64), Generation(1), authority, clock, 1_000_000, 40_000_000);
        let mut output = None;
        for _ in 0..100_000 {
            if caller.turn(stock, |cx| cursor.step_original(&mut output, cx)).unwrap() { break; }
        }
        let owner = output.as_mut().expect("large load must decode");
        let archive = match owner.original_command().unwrap() {
            AppCommand::LoadDocumentArchive { archive, .. } if !copy => archive,
            AppCommand::CopyDocumentArchive { archive, .. } if copy => archive,
            _ => panic!("wrong command"),
        };
        assert_eq!(archive.parent_pack.as_slice(), if paged_pack { &[] } else { pack.as_slice() });
        let paged_spr = paged_pack || spr.len() > law["releaseBytes"].as_u64().unwrap() as usize;
        assert_eq!(archive.parent_spr.as_slice(), if paged_spr { &[] } else { spr.as_slice() });
        assert_eq!(owner.archive_parent_pages_mut().is_some(), paged_spr, "case {index}");
        if let Some(pages) = owner.archive_parent_pages_mut() {
            assert_eq!(pages.pack.len(), if paged_pack { pack.len() } else { 0 });
            assert_eq!(pages.spr.len(), spr.len());
            if paged_pack {
                assert!(pack.iter().enumerate().all(|(i, b)| pages.pack.byte_at(i) == Some(*b)));
            }
            assert!(spr.iter().enumerate().all(|(i, b)| pages.spr.byte_at(i) == Some(*b)));
        }
        assert!((0..100_000).any(|_| caller.turn(stock, |cx| owner.close_original_step(cx)).unwrap()));
        assert!(owner.terminal_is_empty());
        assert!((0..100_000).any(|_| caller.turn(stock, |cx| cursor.close_original_step(cx)).unwrap()));
        assert!(cursor.terminal_is_empty());
        caller.retire(stock);
    }
}

#[test]
fn replay_coverage_original_body_retains_exact_scope_and_refuses_trailing() {
 let valid = [54, 7, 3, 3, 1, 1];
 let command = AppCommand::ReplayCoverage { seq: 7, body: vec![3, 1, 1] };
 run(&valid, Some(&command));
 run_encoded(&command);
 run(&[54, 0x87, 0, 3, 3, 1, 1], None);
 run(&[54, 7, 0x83, 0, 3, 1, 1], None);
 run(&[54, 7, 4, 3, 1, 1, 0], None);
 run(&[54, 7, 3, 3, 1, 1, 0], None);
}
