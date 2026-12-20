pub(crate) struct MemberReceiptOperation(pub(crate) String);
impl store::ArtifactCanonicalJson for MemberReceiptOperation {
    fn canonical_json_node(&self, path: &[usize]) -> Result<store::ArtifactCanonicalJsonNode<'_>, semio_framework_value::ValueError> { if path.is_empty() { Ok(store::ArtifactCanonicalJsonNode::String(&self.0)) } else { Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "neutral receipt operation has only its original string root")) } }
}
pub(crate) struct MemberReceiptPublication { pub edit: String, pub forward: Vec<MemberReceiptOperation>, pub inverse: Vec<MemberReceiptOperation>, pub metadata: Vec<protocol::MutationMeta>, pub schemas: Vec<(String,String)> }
impl store::os_store::one_item_publication::ErasedMemberStoreOneItemPublication for MemberReceiptPublication {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
    fn phase(&self) -> store::os_store::one_item_publication::ArtifactStoreOneItemPublicationPhase { store::os_store::one_item_publication::ArtifactStoreOneItemPublicationPhase::Publishing }
    fn progress(&self) -> store::os_store::one_item::ArtifactStoreOneItemCheckpoint { Default::default() }
    fn prepared_edit_id(&self) -> Option<&str> { Some(&self.edit) }
    fn prepared_operation_count(&self, inverse: bool) -> Option<usize> { Some(if inverse { self.inverse.len() } else { self.forward.len() }) }
    fn prepared_operation(&self, inverse: bool, index: usize) -> Option<&dyn std::any::Any> { (if inverse { &self.inverse } else { &self.forward }).get(index).map(|operation| operation as &dyn std::any::Any) }
    fn prepared_operation_metadata(&self, index: usize) -> Option<&protocol::MutationMeta> { self.metadata.get(index) }
    fn prepared_operation_envelope_actor(&self, index: usize) -> Option<&str> {
        self.forward.get(index)?;
        Some(self.metadata.get(index).and_then(|meta| meta.author_id.as_ref().map(|author| author.0.as_str())).unwrap_or("unknown"))
    }
    fn prepared_operation_schema_parts(&self, index: usize) -> Option<(&str, &str)> { self.schemas.get(index).map(|(entity,kind)| (entity.as_str(),kind.as_str())) }
    fn prepared_operation_wire_source(&self, inverse: bool, index: usize) -> Option<store::ArtifactPreparedOperationSource<'_>> { (if inverse { &self.inverse } else { &self.forward }).get(index).map(|body| store::ArtifactPreparedOperationSource::CanonicalJson { header: &[1,7], body }) }
    fn next_group_byte_demand(&self) -> usize { 0 }
    fn retirement_demands(&self, _: usize) -> Result<semio_framework_value::RetirementDemand, ValueError> { Ok(Default::default()) }
    fn fault(&self) -> Option<&str> { None }
    fn preparation_refusal(&self) -> Option<&ValueError> { None }
    fn retry(&mut self) -> bool { false }
    fn acknowledge(&mut self) -> bool { false }
    fn begin_close(&mut self) {}
    fn admit_original_origins(&mut self, _: &mut Option<std::collections::VecDeque<protocol::MutationOrigin>>, _: RetainedCloneGrant) -> Result<store::RetainedCloneStep, ValueError> { Ok(store::RetainedCloneStep::Progress(Default::default())) }
    fn requires_receiving_close(&self) -> bool { false }
    fn receiving_close_demand(&self, _: usize) -> Result<semio_framework_value::RetirementDemand, ValueError> { Ok(Default::default()) }
    fn pending_receiving_recovery(&mut self) -> Option<semio_framework_value::native_decoding::construction::NativeRecoveryLoan<'_>> { None }
    fn close_receiving_native(&mut self, _: &mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>, _: usize, _: RetainedCloneGrant) -> semio_framework_value::RetainedWorkOutcome<RetainedCloneProgress, semio_framework_value::OriginalReceivingPrimary> { semio_framework_value::RetainedWorkOutcome { result: Ok(Default::default()), work: 0 } }
    fn receiving_preparation_refusal(&self) -> Option<&semio_framework_value::OriginalReceivingPrimary> { None }
    fn close_original_step(&mut self, _: &mut semio_framework_value::OriginalRetirementCloseLoan<'_>, _: &mut RetainedAllocationEffect<'_>) -> Result<store::RetainedCloneStep, semio_framework_value::RetirementPollExit> { Ok(store::RetainedCloneStep::Progress(Default::default())) }
    fn close_step(&mut self, _: &mut RetainedAllocationEffect<'_>) -> Result<store::RetainedCloneStep, semio_framework_value::RetirementPollExit> { Ok(store::RetainedCloneStep::Progress(Default::default())) }
    fn terminal_is_empty(&self) -> bool { false }
}
pub(crate) fn member_receipt_fixture(fixture: &serde_json::Value, count: usize, inverse_count: usize) -> MemberReceiptPublication {
    let operation = |text: &str| { let mut original = String::with_capacity(fixture["payloadCapacity"].as_u64().unwrap() as usize); original.push_str(text); MemberReceiptOperation(original) };
    MemberReceiptPublication {
        edit: fixture["editId"].as_str().unwrap().into(),
        forward: fixture["operations"].as_array().unwrap().iter().take(count).map(|row| operation(row["text"].as_str().unwrap())).collect(),
        inverse: fixture["inverseTexts"].as_array().unwrap().iter().take(inverse_count).map(|text| operation(text.as_str().unwrap())).collect(),
        schemas: fixture["operations"].as_array().unwrap().iter().take(count).map(|row| { let schema = format!("{}{}", row["schema"].as_str().unwrap(), row["suffix"].as_str().unwrap()); let (entity,kind) = schema.rsplit_once('.').unwrap(); (entity.into(),kind.into()) }).collect(),
        metadata: fixture["operations"].as_array().unwrap().iter().take(count).map(|row| protocol::MutationMeta { mutation_id: Some(MutationId(row["id"].as_str().unwrap().into())), dependencies: row["dependencies"].as_array().unwrap().iter().map(|id| MutationId(id.as_str().unwrap().into())).collect(), base_version: row["baseVersion"].as_u64().unwrap(), author_id: row["author"].as_str().map(|id| ActorId(id.into())), timestamp: HybridLogicalTimestamp { actor: row["clock"][0].as_u64().unwrap(), physical_ms: row["clock"][1].as_u64().unwrap(), logical: row["clock"][2].as_u64().unwrap() }, undo_policy: UndoPolicy::ExactBaseOnly, payload_hash: None, semantic_kind: None, label: None, group_id: Some(fixture["groupId"].as_str().unwrap().into()), origin: protocol::MutationOrigin::Owner, transaction: None }).collect(),
    }
}
pub(crate) fn member_receipt_source<'a>(fixture: &'a serde_json::Value, publication: &'a MemberReceiptPublication, _index: usize) -> MountedMemberReceiptSource<'a> {
    MountedMemberReceiptSource { publication, document: ArtifactHandle(fixture["document"].as_u64().unwrap() as u128), invocation_id: fixture["invocationId"].as_str().unwrap(), group_id: fixture["groupId"].as_str().unwrap(), fallback_author: fixture["fallbackAuthor"].as_str().unwrap() }
}
fn member_receipt_close(owner: &mut MountedMemberReceipt) {
    for _ in 0..1000 {
        if owner.terminal_is_empty() { return; }
        let bytes = owner.next_close_byte_demand().unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: crate::funded_copy(64), maximum_capacity_bytes: 0, maximum_release_bytes: bytes, maximum_depth: 64 };
        for denied in [RetainedCloneGrant { maximum_items: 0, ..grant }, RetainedCloneGrant { maximum_release_bytes: bytes.saturating_sub(1), ..grant }] {
            if denied.maximum_items != 0 && bytes == 0 { continue; }
            let step = crate::driven(denied, |effect| owner.close_step(effect)).unwrap();
            assert_eq!(step.progress(), Default::default()); 
        }
        let step = crate::driven(grant, |effect| owner.close_step(effect)).unwrap();
        assert!(step.progress().fits(grant)); 
    }
    panic!("member receipt must reach exact terminal emptiness after admitted original owner retirement");
}
fn member_receipt_drive(owner: &mut MountedMemberReceipt, fixture: &serde_json::Value, publication: &MemberReceiptPublication, turns: usize) {
    let mut last=None;let mut frozen=0;
    for turn in 0..turns {
        if owner.is_complete() { return; }
        if turn%1024==0{let stamp=(owner.phase,owner.index,owner.edit_offset,owner.group_offset,owner.forward.as_ref().map(|f|(f.output.bytes.len(),f.output.copied,f.pending_offset)),owner.inverse_encoder.as_ref().map(|i|(i.index,i.phase as u8,i.output.bytes.len(),i.payload_offset)),owner.kernel.as_ref().map(|k|(k.phase as u8,k.field,k.offset)));if last==Some(stamp){frozen+=1}else{frozen=0}assert!(frozen<2,"actual member receipt numerical/source cursors stopped advancing");last=Some(stamp);}
        let source = member_receipt_source(fixture, publication, owner.operation_index().unwrap_or(0));
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: if owner.next_minimum_copy_bytes()>64{32768}else{64}, maximum_capacity_bytes: owner.next_capacity_byte_demand(&source).unwrap(), maximum_release_bytes: owner.next_release_byte_demand(&source).unwrap(), maximum_depth: 64 };
        let step = crate::driven(RetainedCloneGrant { maximum_items: 0, ..grant }, |effect| owner.advance(&source, effect)).unwrap(); assert_eq!(step.progress(), Default::default()); 
        if grant.maximum_capacity_bytes > 0 || grant.maximum_release_bytes > 0 { let step = crate::driven(RetainedCloneGrant { maximum_capacity_bytes: grant.maximum_capacity_bytes.saturating_sub(1), maximum_release_bytes: grant.maximum_release_bytes.saturating_sub(1), ..grant }, |effect| owner.advance(&source, effect)).unwrap(); assert_eq!(step.progress(), Default::default()); }
        let step = crate::driven(grant, |effect| owner.advance(&source, effect)).unwrap();
        assert!(step.progress().fits(grant)); 
    }
}
#[test]
fn mounted_member_receipt_preserves_ordered_multiple_operations_and_original_causal_owners() {
    let fixture: serde_json::Value = crate::fixture_json("🧾️receipt/📦️group/👤️member/🧪️tests/🧫️fixtures/🔣️.json");
    assert_eq!(fixture["maximumCopyBytes"],64);assert_eq!(fixture["maximumCapacityBytes"],MOUNTED_RECEIPT_MAXIMUM_BYTES);assert_eq!(fixture["operations"][0]["text"].as_str().unwrap().len(),8194);
    for (count,inverse_count) in [(0,0),(1,0),(2,2)] {
        let publication = member_receipt_fixture(&fixture,count,inverse_count); let original: Vec<_> = publication.forward.iter().map(|body| (body.0.as_ptr(),body.0.capacity())).collect();
        let source = member_receipt_source(&fixture,&publication,0);
        let (mut owner,heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| MountedMemberReceipt::new(&source).unwrap()); 
        let body_bytes=publication.forward.iter().chain(publication.inverse.iter()).map(|body|serde_json::to_vec(&body.0).unwrap().len()).sum::<usize>();let source_turn_bound=body_bytes*8+4096;member_receipt_drive(&mut owner,&fixture,&publication,source_turn_bound); assert!(owner.is_complete(),"member count={count} inverse={inverse_count} phase={} index={} nextcopy={} forwardbytes={} inversebytes={}",owner.phase,owner.index,owner.next_minimum_copy_bytes(),owner.forward.as_ref().map_or(0,|f|f.output.bytes.len()),owner.inverse.len()); assert_eq!(owner.operation_count(),count); assert_eq!(owner.ready_document(),Some(source.document)); assert_eq!(owner.ready_edit_id(),Some(publication.edit.as_str()));
        let inverses: Vec<_> = publication.inverse.iter().map(|body| { let mut encoded=vec![1,7];encoded.extend(serde_json::to_vec(&body.0).unwrap());encoded }).collect(); let inverse = protocol::encode_ops_vec(&inverses); assert_eq!(inverse.iter().map(|byte| format!("{byte:02x}")).collect::<String>(), fixture[if inverse_count == 0 { "zeroInverseWireHex" } else { "inverseWireHex" }].as_str().unwrap());
        let grant = RetainedCloneGrant { maximum_items:1,maximum_copy_bytes:crate::funded_copy(64),maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:64 };
        let (denied, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| owner.take_next_triple(RetainedCloneGrant { maximum_items: 0, ..grant })); assert!(denied.is_none()); assert_eq!((heap.requested_bytes, heap.released_bytes), (0,0)); assert_eq!(owner.triples.len(), count);
        for (index,row) in fixture["operations"].as_array().unwrap().iter().take(count).enumerate() {
            let (triple,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(|| owner.take_next_triple(grant).unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
            let (mutation,id,undo)=triple;let meta=&publication.metadata[index];
            assert_eq!(mutation.id.0,row["id"].as_str().unwrap());assert_eq!(id,mutation.id);assert_eq!(undo,mutation.inverse);assert_eq!(mutation.document,source.document);assert_eq!(mutation.invocation_id.0,source.invocation_id);assert_eq!(mutation.base_version,ArtifactVersion(meta.base_version));assert_eq!(mutation.timestamp,meta.timestamp);assert_eq!(mutation.author.0.as_str(),row["author"].as_str().unwrap_or(source.fallback_author));assert_eq!(mutation.diff.schema.0,format!("{}{}",row["schema"].as_str().unwrap(),row["suffix"].as_str().unwrap()));
            let mut encoded=vec![1,7];encoded.extend(serde_json::to_vec(&publication.forward[index].0).unwrap());assert!(mutation.diff.payload.iter().eq(encoded.iter().copied()));assert!(mutation.inverse.inverse_diff.payload.iter().eq(inverse.iter().copied()));assert!(undo.inverse_diff.payload.iter().eq(inverse.iter().copied()));assert_eq!(mutation.dependencies,meta.dependencies);assert_eq!(mutation.inverse.dependencies,meta.dependencies);assert_eq!(undo.dependencies,meta.dependencies);assert_eq!(mutation.inverse.undo_policy,meta.undo_policy);
            assert_eq!(owner.ready_edit_id(),Some(publication.edit.as_str())); assert_eq!(publication.forward[index].0.as_ptr(),original[index].0);assert_eq!(publication.forward[index].0.capacity(),8194);
        }
        assert!(owner.take_next_triple(grant).is_none());member_receipt_close(&mut owner);let (_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(|| drop(owner));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
    }
}
#[test]
fn mounted_member_receipt_cancellation_preserves_every_original_owner_and_partial_transfer() {
    let fixture: serde_json::Value = crate::fixture_json("🧾️receipt/📦️group/👤️member/🧪️tests/🧫️fixtures/🔣️.json");
    for turns in fixture["cancelTurns"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()as usize).chain([12000]) {
        let publication=member_receipt_fixture(&fixture,2,2);let source=member_receipt_source(&fixture,&publication,0);let mut owner=MountedMemberReceipt::new(&source).unwrap();member_receipt_drive(&mut owner,&fixture,&publication,turns);
        if owner.is_complete() { let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:crate::funded_copy(64),maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:64};let (triple,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.take_next_triple(grant).unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(triple.0.id.0,"mutation:one");drop(triple);assert_eq!(owner.triples.len(),1); }
        member_receipt_close(&mut owner);let (_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(owner));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
    }
}
#[test]
fn mounted_member_receipt_refuses_missing_original_metadata_before_acknowledgment() {
    let fixture:serde_json::Value=crate::fixture_json("🧾️receipt/📦️group/👤️member/🧪️tests/🧫️fixtures/🔣️.json");
    for refusal in 0..4 { let mut publication=member_receipt_fixture(&fixture,2,2);match refusal {0=>publication.metadata[0].mutation_id=None,1=>publication.metadata[0].group_id=Some("foreign-group".into()),2=>publication.metadata.clear(),_=>publication.metadata[0].group_id=Some("x".repeat(fixture["groupId"].as_str().unwrap().len()))};let source=member_receipt_source(&fixture,&publication,0);let mut owner=MountedMemberReceipt::new(&source).unwrap();if refusal == 3 { let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:crate::funded_copy(64),maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:64};assert_eq!(owner.next_capacity_byte_demand(&source).unwrap(),0);assert!(crate::driven(grant,|effect|owner.advance(&source,effect)).is_err()); } else { assert!(owner.next_capacity_byte_demand(&source).is_err()); } assert!(!owner.is_complete());assert_eq!(publication.forward.len(),2);member_receipt_close(&mut owner); }
}
