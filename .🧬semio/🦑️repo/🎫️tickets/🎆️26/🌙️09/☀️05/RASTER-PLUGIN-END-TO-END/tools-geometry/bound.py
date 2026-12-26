import pathlib,difflib,sys
T=pathlib.Path(sys.argv[1]); B='🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/'
files={}
def edit(rel,pairs):
    f=pathlib.Path(rel); old=f.read_text(encoding='utf-8'); new=old
    for a,b in pairs:
        assert new.count(a)==1,(rel,a); new=new.replace(a,b)
    f.write_text(new,encoding='utf-8'); files[rel]=(old,new)
edit(B+'🧵️operation-wire/📦️output/🦀️.rs',[('    pub(crate) fn maximum_payload_bytes(&self)->usize{self.maximum_payload_bytes}\n','    pub(crate) fn maximum_payload_bytes(&self)->usize{self.maximum_payload_bytes}\n    pub(crate) fn maximum_capacity_bytes(&self)->usize{self.maximum_capacity_bytes}\n')])
edit(B+'🧵️operation-wire/📤️edit/🦀️.rs',[('ArtifactOriginalOperationBytes::admit_paged(&mut self.projection,self.wire,262144,1<<20,g)?','ArtifactOriginalOperationBytes::admit_paged(&mut self.projection,self.wire,self.output.maximum_payload_bytes(),self.output.maximum_capacity_bytes(),g)?')])
edit(B+'🕰️history/🏁️replay/📬️publication/🦀️.rs',[('OriginalHistoryBatchMessage::new(semio_os_spr::DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES,16*1024*1024)?','OriginalHistoryBatchMessage::new(semio_os_spr::DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES,4*semio_os_spr::DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES)?')])
law='''
/// 📦️ Edit sizes around and far above one causal page, up to a photograph's.
const EDIT_BYTES: [usize; 4] = [100 << 10, 300 << 10, 1_400_000, 20 << 20];

/// 🛫️ Publishes one replacement as an outbound batch and delivers what it queued.
fn outbound_publish(store: &mut TextStore, operation: u64, text: &str) {
    let mut receiving_fixture = FixtureStoreReceiving::new(physical_test_close_grant());
    let factory: Arc<dyn ArtifactStoreOneItemPreparationFactory<RetainedTextSnapshot, RetainedTextMutation>> = semio_os_store_paged_one_item::cold_mutation_apply_preparation_factory::<RetainedTextSnapshot, RetainedTextMutation>("retained-text");
    let mut publication = store
        .begin_outbound_apply_batch(semio_framework_job::OperationId(operation), store.generation_now(), store.content_revision_now(), store.local_actor_id().0.clone(), vec![set_text(text)], Some(&factory), None)
        .unwrap_or_else(|rejected| panic!("{}: outbound batch admission: {}", text.len(), rejected.reason));
    let grant = batch_turn_grant();
    let mut published = false;
    for _ in 0..4_194_304 {
        if let ArtifactStoreOneItemAdvance::Published(_, _) = receiving_fixture.receive_with_work(|receiving| store.advance_apply_batch(&mut publication, physical_test_close_grant().maximum_copy_bytes, grant, receiving)).unwrap_or_else(|error| panic!("{}: publication refused: {error}", text.len())) {
            published = true;
            break;
        }
    }
    assert!(published && publication.acknowledge(), "{}: the batch publishes", text.len());
    publication.begin_close();
    close_batch(|close| semio_os_store_testing_doubles::store::closed_with(close, |effect| publication.close_step(effect)));
    assert!(publication.terminal_is_empty(), "a closed publication keeps nothing");
    for _ in 0..4_194_304 {
        if semio_framework_value::testing::fx(physical_test_close_grant(), |effect| store.advance_original_outbound(effect)).expect("the queued announcement delivers").is_none() {
            return;
        }
    }
    panic!("the queued announcement never drains");
}

/// 🔁️ A bound store publishes an edit of any admitted size, undoes and redoes it twice, and publishes the next edit.
#[semio_framework_async_macros::async_test]
async fn a_bound_store_publishes_every_edit_size_through_undo_redo_and_the_next_edit() {
    for bytes in EDIT_BYTES {
        let mut store = text_store(1).await;
        let owners = semio_os_store_engine_owners::funded_bounded_artifact_store_owners::<RetainedTextSnapshot, RetainedTextMutation>().expect("funded document owners");
        let mut owners = owners;
        owners.operation_wire = semio_os_store_operation_wire::original_edit::with_original_edit_message(owners.operation_wire);
        store.install_document_store_owners_exact(owners);
        let (channel, remote) = ChannelBackbone::pair("edit-sizes").await;
        store.attach_backbone(Backbones::Channel(channel)).await.expect("attach");
        drain_announced(&remote);
        let (first, second) = ("y".repeat(bytes), "z".repeat(bytes));
        outbound_publish(&mut store, 1, &first);
        assert_eq!(store.snapshot_ref().text.len(), bytes, "{bytes}: applied");
        assert_eq!(drain_announced(&remote).0.len(), 1, "{bytes}: announced");
        for round in 1..=2 {
            test_support::dispatch_test_command(&mut store, ArtifactCommand::Undo).await.unwrap_or_else(|error| panic!("{bytes}: undo {round} refused: {error}"));
            assert_eq!(store.snapshot_ref().text, "x", "{bytes}: undo {round}");
            test_support::dispatch_test_command(&mut store, ArtifactCommand::Redo).await.unwrap_or_else(|error| panic!("{bytes}: redo {round} refused: {error}"));
            assert!(store.snapshot_ref().text == first, "{bytes}: redo {round}");
        }
        drain_announced(&remote);
        outbound_publish(&mut store, 2, &second);
        assert!(store.snapshot_ref().text == second, "{bytes}: the edit after redo applies");
        assert_eq!(drain_announced(&remote).0.len(), 1, "{bytes}: the edit after redo is announced");
        assert_eq!(store.applied_edit_ids().len(), 2, "{bytes}: both edits are in history");
    }
}
'''
P=B+'🧪️tests/🧪️published-reload/🦀️.rs'
f=pathlib.Path(P); old=f.read_text(encoding='utf-8'); new=old.rstrip('\n')+'\n'+law; f.write_text(new,encoding='utf-8'); files[P]=(old,new)
(T/'operation-bound-follows-edit-on-l2n.patch').write_text(''.join(''.join(difflib.unified_diff(o.splitlines(True),n.splitlines(True),'a/'+r,'b/'+r)) for r,(o,n) in files.items()),encoding='utf-8')
