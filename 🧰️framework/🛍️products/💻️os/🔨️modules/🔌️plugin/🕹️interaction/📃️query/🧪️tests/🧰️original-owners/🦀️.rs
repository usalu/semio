/// 🧰️ Original interaction owner installation shared by the query laws and the facade dispatch laws; the includer provides `Wallet`, `InteractionStore` and `interaction_store_owners`.
#[doc(hidden)]
pub fn original_receiving_recipient() -> Wallet {
    let law:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/📨️authority.json")).unwrap();
    Wallet::new(serde_json::from_value(law["wholeOperationGrant"].clone()).unwrap())
}

#[doc(hidden)]
pub fn install_original_interaction_owners(store:&mut InteractionStore,recipient:&mut Wallet){
    let(result,physical)=semio_framework_trace::observe_heap_allocations_on_this_thread(||interaction_store_owners(recipient.remaining_grant()));
    let(mut owners,progress)=match result{Ok(received)=>received,Err(error)=>panic!("original interaction catalog refused: {}",error.error)};
    recipient.record_progress(progress).unwrap();assert_eq!((physical.requested_bytes,physical.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));
    while !owners.constructor_is_complete(){
        let(result,physical)=semio_framework_value::testing::fx(recipient.remaining_grant(),|effect|semio_framework_trace::observe_heap_allocations_on_this_thread(||owners.admit_constructor(effect)));let progress=result.unwrap_or_else(|(error,_)|panic!("original interaction catalog ticket refused: {error}"));recipient.record_progress(progress).unwrap();assert_eq!((physical.requested_bytes,physical.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));assert_ne!(progress,Default::default());
    }
    store.install_document_store_owners_exact(owners).unwrap_or_else(|(error,_)|panic!("original interaction catalog installation refused: {error}"));
}

/// 🧾️ Drives one retained close turn inside one actual original effect over the recipient's remaining grant and records its exact physical receipt.
#[doc(hidden)]
pub fn original_close_turn(recipient:&mut Wallet,close:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll)->semio_framework_value::RetainedCloneStep{
    let(poll,physical)=semio_framework_value::testing::fx(recipient.remaining_grant(),|effect|semio_framework_trace::observe_heap_allocations_on_this_thread(||semio_framework_value::retirement::__control::invoke_original(effect,None,close).expect("original close invocation opens")));
    let step=match semio_framework_value::testing::settled(poll).result{Ok(step)=>step,Err(error)=>panic!("original retirement turn refused: {error:?}")};
    let progress=step.progress();recipient.record_progress(progress).unwrap();assert_receipt_covers(physical,progress);step
}

/// 🔗️ Admits one cold shared original root for a law that observes no allocation of its own.
#[doc(hidden)]
pub fn admit_shared_root<T:Send+Sync+'static>(value:T)->semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage<T>{
    semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage::from_cold(value)
}

/// 🧾️ The package's receipt law: heap requests match the receipt exactly and heap releases are never undercut; only standard map node backing, the framework's one documented unpriced allocation, may release more than the receipt, which only the retirement of an owned interaction state does.
#[doc(hidden)]
pub fn assert_receipt_covers(physical:semio_framework_trace::HeapAllocationObservation,progress:semio_framework_value::RetainedCloneProgress){
    assert_eq!(physical.requested_bytes,progress.retained_capacity_bytes);assert!(physical.released_bytes>=progress.released_bytes,"a receipt must never claim more bytes than were released: physical {} receipt {}",physical.released_bytes,progress.released_bytes);
}
