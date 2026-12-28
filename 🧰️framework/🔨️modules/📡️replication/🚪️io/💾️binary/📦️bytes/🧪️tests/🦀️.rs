use super::operation_bytes::{OperationByteCloseStep, OperationBytePreparation, OwnedOperationBytes};
use semio_framework_value::{ErasedSnapshotRetirement as _, RetainedAllocationEffect, RetainedCloneGrant, RetainedWorkOutcome, ValueError};
use semio_framework_value_testing_effect_bank::{EffectBank, Wallet};
use std::cell::RefCell;

thread_local! {
    static BANK: RefCell<EffectBank> = RefCell::new(EffectBank::new(Wallet::new(RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX }, u64::MAX)));
}

/// 🪙️ Builds the thread's finite Source stock outside any heap-observed region.
fn warm() { BANK.with(|_| ()); }

/// ⚖️ Runs one operation under a real original action and inspects its Work verdict, which must not be a refusal.
fn run_settled<T, E>(grant: RetainedCloneGrant, work: u64, operation: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<T, E>) -> RetainedWorkOutcome<T, E> {
    BANK.with(|bank| {
        let mut bank = bank.borrow_mut();
        let turn = bank.run_outcome(grant, work, operation);
        assert_ne!(bank.take_admitted(), Some(false));
        turn
    })
}

/// ♻️ Runs one byte close turn under a real original action that grants exactly the given items and bytes and the quoted work.
fn close_turn(owner: &mut OwnedOperationBytes, items: usize, bytes: usize) -> RetainedWorkOutcome<OperationByteCloseStep, ValueError> {
    let grant = RetainedCloneGrant { maximum_items: items, maximum_copy_bytes: bytes, maximum_release_bytes: bytes, ..Default::default() };
    let work = owner.next_computational_work(0).unwrap();
    run_settled(grant, work, |effect| owner.close_one(effect))
}

/// ♻️ Runs one prepared-bytes close turn under a real original action granting exactly the given items and bytes and one quoted work unit while open.
fn close_prepared(prepared: &mut OperationBytePreparation, items: usize, bytes: usize) -> OperationByteCloseStep {
    let grant = RetainedCloneGrant { maximum_items: items, maximum_copy_bytes: bytes, maximum_release_bytes: bytes, ..Default::default() };
    let work = u64::from(!prepared.terminal_is_empty());
    run_settled(grant, work, |effect| prepared.close_one(effect)).result.unwrap()
}

/// ♻️ Runs one byte close turn and requires it to succeed.
fn close_one(owner: &mut OwnedOperationBytes, items: usize, bytes: usize) -> OperationByteCloseStep { close_turn(owner, items, bytes).result.unwrap() }

#[test]
fn owned_operation_byte_pages_preserve_8194_words_and_return_each_actual_backing_under_4096() { warm();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let source = &fixture["source"];
    let expected: Vec<u8> = source["prefixUtf8"].as_str().unwrap().bytes().chain(std::iter::repeat_n(source["paddingByte"].as_u64().unwrap() as u8, source["paddingCount"].as_u64().unwrap() as usize)).collect();
    let maximum = fixture["maximumBytes"].as_u64().unwrap() as usize;
    let (constructed, requested, released) = semio_framework_trace_memory_testing::observe_backing(|| OwnedOperationBytes::try_new(fixture["maximumPayloadBytes"].as_u64().unwrap() as usize, fixture["maximumAllocationBytes"].as_u64().unwrap() as usize));
    let mut owner = constructed.expect("real bounded byte owner constructor");
    assert_eq!((requested, released), (0, 0));
    let (zero, requested, released) = semio_framework_trace_memory_testing::observe_backing(|| owner.reserve_one(0));
    assert!(!zero.unwrap().progressed);
    assert_eq!((requested, released), (0, 0));
    for &byte in &expected {
        while !owner.has_reserved_slot() {
            let required = owner.next_allocation_bytes().unwrap();
            assert!(required <= maximum);
            let (narrow, requested, released) = semio_framework_trace_memory_testing::observe_backing(|| owner.reserve_one(required - 1));
            assert!(!narrow.unwrap().progressed);
            assert_eq!((requested, released), (0, 0));
            let (progress, requested, released) = semio_framework_trace_memory_testing::observe_backing(|| owner.reserve_one(maximum));
            let progress = progress.unwrap();
            assert!(progress.progressed);
            assert_eq!(progress.allocated_bytes, requested);
            assert_eq!(released, 0);
            assert!(requested <= maximum);
        }
        let (appended, requested, released) = semio_framework_trace_memory_testing::observe_backing(|| owner.push_reserved(byte));
        appended.expect("one source-owned reserved byte");
        assert_eq!((requested, released), (0, 0));
    }
    assert_eq!(owner.len(), fixture["expected"]["payloadBytes"].as_u64().unwrap() as usize);
    assert!(owner.iter().eq(expected.iter().copied()));
    assert_eq!(serde_json::to_value(&owner).unwrap(), serde_json::to_value(&expected).unwrap());
    let retained = owner.allocated_bytes();
    let rejected = fixture["expected"]["overflowByteReturned"].as_u64().unwrap() as u8;
    let (refusal, requested, released) = semio_framework_trace_memory_testing::observe_backing(|| owner.push_reserved(rejected));
    assert_eq!(refusal.unwrap_err().byte, rejected);
    assert_eq!((requested, released), (0, 0));
    assert!(owner.iter().eq(expected.iter().copied()));
    for (items, bytes) in [(0, maximum), (1, 0)] {
        let (step, requested, released) = semio_framework_trace_memory_testing::observe_backing(|| close_one(&mut owner, items, bytes));
        assert_eq!(step, OperationByteCloseStep::Pending { released_items: 0, released_bytes: 0 });
        assert_eq!((requested, released), (0, 0));
        assert_eq!(owner.allocated_bytes(), retained);
        assert!(owner.iter().eq(expected.iter().copied()));
    }
    let mut total = 0;
    for _ in 0..fixture["maximumCloseSteps"].as_u64().unwrap() {
        let (step, requested, released) = semio_framework_trace_memory_testing::observe_backing(|| close_one(&mut owner, 1, maximum));
        assert_eq!(requested, 0);
        assert!(released <= maximum);
        match step {
            OperationByteCloseStep::Pending { released_items, released_bytes } => {
                assert!(released_items <= 1);
                assert_eq!(released_bytes, released);
                total += released;
            }
            OperationByteCloseStep::Complete => { assert_eq!(released, 0); break; }
        }
    }
    assert!(owner.terminal_is_empty());
    assert_eq!(owner.allocated_bytes(), fixture["expected"]["terminalAllocatedBytes"].as_u64().unwrap() as usize);
    assert_eq!(total, retained);
    assert!(total >= expected.len());
}

#[test]
fn owned_operation_byte_pages_borrowed_reader_keeps_the_same_8194_source_without_flattening() { warm();
    use crate::{ByteReader, ByteSpan};
    use super::operation_bytes::OperationByteOutput;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let expected: Vec<u8> = fixture["source"]["prefixUtf8"].as_str().unwrap().bytes().chain(std::iter::repeat_n(32, 8192)).collect();
    let mut owner = OwnedOperationBytes::try_new(8194, 65536).unwrap();
    let mut allow = |_| true;
    let mut control = semio_framework_value::NativeEncodeControl::new(65536, &mut allow);
    owner.write_bytes(&expected, &mut control).unwrap();
    let ((), allocated, returned) = semio_framework_trace_memory_testing::observe_backing(|| {
        let span = ByteSpan::from_source(&owner);
        assert_eq!(span.len(), expected.len());
        assert!(span.iter().eq(expected.iter().copied()));
        assert_eq!(span.get(4096), owner.byte_at(4096));
        let mut reader = ByteReader::from_source(&owner);
        assert_eq!(reader.read_u16_le().unwrap(), 0x3731);
        reader.read_span(4092).unwrap();
        assert_eq!(reader.read_u64_le().unwrap(), 0x2020202020202020);
        assert_eq!(reader.position(), 4102);
        let mut fork = reader.fork();
        assert_eq!(fork.read_f64_le().unwrap().to_bits(), 0x2020202020202020);
        assert_eq!(reader.position(), 4102);
        let mut refused = ByteReader::from_source(&owner);
        let error = refused.read_bytes(8194).unwrap_err();
        assert_eq!(error.kind(), semio_framework_value::ValueRefusalKind::UnsupportedOwner);
        assert!(matches!(error, semio_framework_pack_error::PackRefusal::RetainedMalformed { offset: 0, .. }));
        assert_eq!(refused.position(), 0);
        assert!(refused.read_span(8195).is_err());
        assert_eq!(refused.position(), 0);
        let tail = span.slice(8190, 4).unwrap();
        assert!(tail.iter().eq([32; 4]));
    });
    assert_eq!((allocated, returned), (0, 0));
    for _ in 0..8322 {
        if close_one(&mut owner, 1, 4096) == OperationByteCloseStep::Complete { break; }
    }
    assert!(owner.terminal_is_empty());
}

#[test]
fn owned_operation_byte_pages_canonical_comparison_retains_exact_source_and_first_difference_without_allocation(){ warm();
    use super::operation_bytes::{OperationByteComparison,OperationByteOutput};
    use crate::ByteSpan;
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let expected:Vec<u8>=fixture["source"]["prefixUtf8"].as_str().unwrap().bytes().chain(std::iter::repeat_n(32,8192)).collect();
    let mut source=OwnedOperationBytes::try_new(expected.len(),65536).unwrap();
    let mut allow=|_|true;
    let mut control=semio_framework_value::NativeEncodeControl::new(65536,&mut allow);
    source.write_bytes(&expected,&mut control).unwrap();
    let retained=source.allocated_bytes();
    for span in [ByteSpan::from_slice(&expected),ByteSpan::from_source(&source)]{
        let mut allow=|_|true;
        let mut control=semio_framework_value::NativeEncodeControl::new(65536,&mut allow);
        let(result,requested,released)=semio_framework_trace_memory_testing::observe_backing(||{
            let mut comparison=OperationByteComparison::new(span);
            comparison.write_bytes(&expected[..4095],&mut control)?;
            comparison.write_bytes(&expected[4095..],&mut control)?;
            comparison.finish()
        });
        result.unwrap();
        assert_eq!((requested,released),(0,0));
        let mut allow=|_|true;
        let mut control=semio_framework_value::NativeEncodeControl::new(65536,&mut allow);
        let mut comparison=OperationByteComparison::new(span);
        comparison.write_bytes(&expected[..4095],&mut control).unwrap();
        let(error,requested,released)=semio_framework_trace_memory_testing::observe_backing(||comparison.write_bytes(&[255],&mut control));
        let semio_framework_pack_error::PackRefusal::RetainedMalformed{kind,offset,..}=error.unwrap_err()else{panic!("exact typed mismatch lost")};
        assert_eq!(kind,semio_framework_value::ValueRefusalKind::InvalidValue);
        assert_eq!(offset,4095);
        assert_eq!(comparison.position(),4095);
        assert_eq!((requested,released),(0,0));
        assert!(comparison.write_bytes(&expected[4095..],&mut control).is_err());
        assert!(comparison.finish().is_err());
        let mut comparison=OperationByteComparison::new(span);
        comparison.write_bytes(&expected[..expected.len()-1],&mut control).unwrap();
        assert!(comparison.finish().is_err());
        let mut comparison=OperationByteComparison::new(span);
        comparison.write_bytes(&expected,&mut control).unwrap();
        assert!(comparison.write_bytes(&[0],&mut control).is_err());
        assert!(comparison.finish().is_err());
        let mut canceled=|progress:semio_framework_value::native_encoding::NativeEncodeProgress|progress.completed<256;
        let mut control=semio_framework_value::NativeEncodeControl::new(65536,&mut canceled);
        let mut comparison=OperationByteComparison::new(span);
        let refusal=comparison.write_bytes(&expected,&mut control).unwrap_err();
        assert_eq!(refusal.kind(),semio_framework_value::ValueRefusalKind::Canceled);
        assert_eq!(comparison.position(),256);
    }
    assert_eq!(source.allocated_bytes(),retained);
    assert_eq!(serde_json::to_value(&source).unwrap(),serde_json::to_value(&expected).unwrap());
    for _ in 0..fixture["maximumCloseSteps"].as_u64().unwrap(){if close_one(&mut source, 1, 4096)==OperationByteCloseStep::Complete{break;}}
    assert!(source.terminal_is_empty());
}

#[test]
fn owned_operation_byte_pages_complete_operation_limit_counts_header_and_returns_refused_prefix(){ warm();
    use super::operation_bytes::{OperationByteLimitedOutput,OperationByteOutput};
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let expected:Vec<u8>=fixture["source"]["prefixUtf8"].as_str().unwrap().bytes().chain(std::iter::repeat_n(32,8192)).collect();
    let close=|source:&mut OwnedOperationBytes|{for _ in 0..fixture["maximumCloseSteps"].as_u64().unwrap(){if close_one(source, 1, 4096)==OperationByteCloseStep::Complete{break;}}assert!(source.terminal_is_empty());assert_eq!(source.allocated_bytes(),0);};
    for maximum in [expected.len(),expected.len()-1]{
        let mut source=OwnedOperationBytes::try_new(expected.len(),65536).unwrap();
        let mut allow=|_|true;
        let mut control=semio_framework_value::NativeEncodeControl::new(65536,&mut allow);
        let completed={
            let mut limited=OperationByteLimitedOutput::new(&mut source,maximum as u64);
            limited.write_bytes(&expected[..2],&mut control).unwrap();
            let result=limited.write_bytes(&expected[2..],&mut control);
            if maximum==expected.len(){result.unwrap();assert_eq!(limited.completed_bytes(),expected.len()as u64);}else{
                let semio_framework_pack_error::PackRefusal::RetainedMalformed{kind,offset,..}=result.unwrap_err()else{panic!("whole operation typed ceiling lost")};
                assert_eq!(kind,semio_framework_value::ValueRefusalKind::OwnershipLimit);
                assert_eq!(offset,2);
                assert!(limited.write_bytes(&[],&mut control).is_err());
                assert_eq!(limited.completed_bytes(),2);
            }
            limited.completed_bytes()as usize
        };
        assert!(source.iter().eq(expected[..completed].iter().copied()));
        assert_eq!(serde_json::to_value(&source).unwrap(),serde_json::to_value(&expected[..completed]).unwrap());
        close(&mut source);
    }
    let mut source=OwnedOperationBytes::try_new(expected.len(),65536).unwrap();
    let mut allow=|_|true;
    let mut control=semio_framework_value::NativeEncodeControl::new(65536,&mut allow);
    {
        let mut limited=OperationByteLimitedOutput::new(&mut source,expected.len()as u64);
        limited.write_bytes(&expected[..2],&mut control).unwrap();
        let mut cancel=|progress:semio_framework_value::native_encoding::NativeEncodeProgress|progress.completed<256;
        let mut control=semio_framework_value::NativeEncodeControl::new(65536,&mut cancel);
        assert_eq!(limited.write_bytes(&expected[2..],&mut control).unwrap_err().kind(),semio_framework_value::ValueRefusalKind::Canceled);
        assert_eq!(limited.completed_bytes(),2);
        assert!(limited.write_bytes(&[],&mut control).is_err());
    }
    assert_eq!(source.len(),258);
    assert!(source.iter().eq(expected[..258].iter().copied()));
    close(&mut source);
}

#[test]
fn owned_operation_byte_pages_fund_complete_backing_across_hops_before_actual_emission(){ warm();
    use super::operation_bytes::{OperationBytePreparation,OperationByteFundingStep,OperationByteOutput};
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let expected:Vec<u8>=fixture["source"]["prefixUtf8"].as_str().unwrap().bytes().chain(std::iter::repeat_n(32,8192)).collect();
    let maximum=fixture["maximumBytes"].as_u64().unwrap()as usize;
    for canceled in [false,true]{
        let mut prepared=OperationBytePreparation::try_new(expected.len(),65536).unwrap();
        let mut allow=|_|true;let control=semio_framework_value::NativeEncodeControl::new(65536,&mut allow);
        let mut receipt=control.pause().unwrap();
        for _ in 0..fixture["maximumCloseSteps"].as_u64().unwrap(){
            let mut allow=|_|true;let mut control=semio_framework_value::NativeEncodeControl::resume(receipt,&mut allow).unwrap();
            let (zero,requested,released)=semio_framework_trace_memory_testing::observe_backing(||prepared.fund_one(1,0,&mut control));
            assert_eq!(zero.unwrap(),OperationByteFundingStep::Pending{prepared_items:0,allocated_bytes:0});assert_eq!((requested,released),(0,0));
            let required=prepared.next_funding_byte_demand().unwrap();
            let (narrow,requested,released)=semio_framework_trace_memory_testing::observe_backing(||prepared.fund_one(1,required.saturating_sub(1),&mut control));
            assert_eq!(narrow.unwrap(),OperationByteFundingStep::Pending{prepared_items:0,allocated_bytes:0});assert_eq!((requested,released),(0,0));
            let (step,requested,released)=semio_framework_trace_memory_testing::observe_backing(||prepared.fund_one(1,maximum,&mut control));
            assert_eq!(released,0);assert!(requested<=maximum);
            match step.unwrap(){OperationByteFundingStep::Pending{prepared_items,allocated_bytes}=>{assert!(prepared_items<=1);assert_eq!(allocated_bytes,requested);},OperationByteFundingStep::Ready=>{assert_eq!(requested,0);}}
            assert_eq!(prepared.accepted_prefix().unwrap().len(),0);
            assert_eq!(control.owned_bytes(),prepared.allocated_bytes());
            receipt=control.pause().unwrap();
            if prepared.is_funded(){break;}
        }
        assert!(prepared.is_funded());
        let retained=prepared.allocated_bytes();
        let mut callback=|progress:semio_framework_value::native_encoding::NativeEncodeProgress|!canceled||progress.completed<256;
        let mut control=semio_framework_value::NativeEncodeControl::resume(receipt,&mut callback).unwrap();
        if canceled{
            assert_eq!(prepared.write_bytes(&expected,&mut control).unwrap_err().kind(),semio_framework_value::ValueRefusalKind::Canceled);
            let prefix=prepared.accepted_prefix().unwrap();assert_eq!(prefix.len(),256);assert!(prefix.iter().eq(expected[..256].iter().copied()));
            assert!(prepared.take_ready().is_none());
            for _ in 0..fixture["maximumCloseSteps"].as_u64().unwrap(){if close_prepared(&mut prepared, 1, maximum)==OperationByteCloseStep::Complete{break;}}
            assert!(prepared.terminal_is_empty());assert_eq!(prepared.allocated_bytes(),0);
        }else{
            let (emitted,requested,released)=semio_framework_trace_memory_testing::observe_backing(||prepared.write_bytes(&expected,&mut control));
            emitted.unwrap();assert_eq!((requested,released),(0,0));assert_eq!(prepared.allocated_bytes(),retained);
            assert!(prepared.accepted_prefix().unwrap().iter().eq(expected.iter().copied()));
            let mut source=prepared.take_ready().unwrap();assert!(prepared.terminal_is_empty());
            assert_eq!(source.allocated_bytes(),retained);assert_eq!(serde_json::to_value(&source).unwrap(),serde_json::to_value(&expected).unwrap());
            for _ in 0..fixture["maximumCloseSteps"].as_u64().unwrap(){if close_one(&mut source, 1, maximum)==OperationByteCloseStep::Complete{break;}}
            assert!(source.terminal_is_empty());assert_eq!(source.allocated_bytes(),0);
        }
    }
}

#[test]
fn owned_operation_byte_pages_empty_prepaid_handback_keeps_exact_zero_payload_authority(){ warm();
    use super::operation_bytes::OperationBytePreparation;
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let mut prepared=OperationBytePreparation::try_new(fixture["emptyOperationLength"].as_u64().unwrap()as usize,65536).unwrap();
    assert!(prepared.is_funded());assert_eq!(prepared.accepted_prefix().unwrap().len(),0);
    let mut source=prepared.take_ready().unwrap();assert!(prepared.terminal_is_empty());assert_eq!(source.allocated_bytes(),0);
    assert_eq!(serde_json::to_value(&source).unwrap(),serde_json::json!([]));
    let demand=source.next_allocation_bytes();
    assert_eq!(close_one(&mut source, 1, 4096),OperationByteCloseStep::Complete);assert!(source.terminal_is_empty());
    assert_eq!(demand.expect_err("exact zero emitted operation cannot acquire a later payload allocation").kind,semio_framework_value::ValueRefusalKind::OwnershipLimit);
}

#[test]
fn owned_operation_byte_pages_measure_complete_operation_without_retaining_payload_or_resetting_control(){ warm();
    use super::operation_bytes::{OperationByteMeasurement,OperationByteOutput};
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let expected:Vec<u8>=fixture["source"]["prefixUtf8"].as_str().unwrap().bytes().chain(std::iter::repeat_n(32,8192)).collect();
    for maximum in [expected.len(),expected.len()-1]{
        let mut measured=OperationByteMeasurement::new(maximum as u64);
        let mut allow=|_|true;let mut control=semio_framework_value::NativeEncodeControl::new(65536,&mut allow);
        let (result,requested,released)=semio_framework_trace_memory_testing::observe_backing(||{
            measured.write_bytes(&expected[..2],&mut control)?;
            measured.write_bytes(&expected[2..],&mut control)
        });
        assert_eq!((requested,released),(0,0));assert_eq!(control.owned_bytes(),0);
        if maximum==expected.len(){result.unwrap();assert_eq!(measured.exact_length().unwrap(),expected.len());}else{
            assert_eq!(result.unwrap_err().kind(),semio_framework_value::ValueRefusalKind::OwnershipLimit);
            assert!(measured.exact_length().is_err());assert!(measured.write_bytes(&[],&mut control).is_err());
        }
    }
    let mut measured=OperationByteMeasurement::new(expected.len()as u64);
    let mut allow=|_|true;let mut control=semio_framework_value::NativeEncodeControl::new(65536,&mut allow);
    measured.write_bytes(&expected[..2],&mut control).unwrap();
    let receipt=control.pause().unwrap();
    let mut cancel=|progress:semio_framework_value::native_encoding::NativeEncodeProgress|progress.completed==0;
    let mut control=semio_framework_value::NativeEncodeControl::resume(receipt,&mut cancel).unwrap();
    assert_eq!(measured.write_bytes(&expected[2..],&mut control).unwrap_err().kind(),semio_framework_value::ValueRefusalKind::Canceled);
    assert_eq!(control.owned_bytes(),0);assert!(measured.exact_length().is_err());
    assert_eq!(serde_json::to_value(&expected).unwrap().as_array().unwrap().len(),fixture["expected"]["payloadBytes"].as_u64().unwrap()as usize);
}

#[test]
fn operation_byte_comparison_preserves_enclosing_workload_on_acceptance_and_refusal(){ warm();
    use super::operation_bytes::{OperationByteComparison,OperationByteOutput};
    let f:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🧭️caller-stage.json")).unwrap();
    let source:Vec<u8>=serde_json::from_value(f["source"].clone()).unwrap();let foreign:Vec<u8>=serde_json::from_value(f["foreign"].clone()).unwrap();
    for candidate in [&source,&foreign]{
        let observed=std::cell::Cell::new((0,0));
        let mut accept=|progress:semio_framework_value::native_encoding::NativeEncodeProgress|{observed.set((progress.completed,progress.total));true};
        let mut control=semio_framework_value::NativeEncodeControl::new(0,&mut accept);
        let total=f["callerTotal"].as_u64().unwrap()as usize;control.begin_stage(total).unwrap();control.advance(f["callerBefore"].as_u64().unwrap()as usize).unwrap();
        let mut comparison=OperationByteComparison::new(crate::ByteSpan::from_slice(&source));
        let result=comparison.write_bytes(candidate,&mut control);
        if candidate==&source{result.unwrap();comparison.finish().unwrap();}else{assert_eq!(result.unwrap_err().kind(),semio_framework_value::ValueRefusalKind::InvalidValue);assert_eq!(comparison.position(),0);assert!(comparison.finish().is_err());}
        control.step().expect("exact enclosing caller stage survives nested sink workload");assert_eq!(observed.get(),(total,total));assert_eq!(control.owned_bytes(),0);
    }
}

#[test]
fn child_paged_operation_carrier_borrows_exact8194_and_returns_actual_pages_without_physical_credit(){ warm();
    use super::operation_bytes::{OperationSourceCollection,OperationByteReturnStep,OperationByteOutput};
    use semio_framework_value_persistent::list::PagedList;
    use semio_framework_value::retirement::allocation_return::{ParentAllocationReturn, AllocationReturnStep};
    let f:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🏠️child-carrier.json")).unwrap();
    let max=f["maximumBytes"].as_u64().unwrap()as usize;
    let mut operation=OwnedOperationBytes::try_new(f["maximumPayloadBytes"].as_u64().unwrap()as usize,f["maximumAllocationBytes"].as_u64().unwrap()as usize).unwrap();
    let mut allow=|_|true;let mut encoding=semio_framework_value::NativeEncodeControl::new(f["maximumAllocationBytes"].as_u64().unwrap()as usize,&mut allow);
    operation.write_bytes(f["wire"].as_str().unwrap().as_bytes(),&mut encoding).unwrap();
    for _ in 0..f["paddingBytes"].as_u64().unwrap(){operation.write_bytes(&[f["paddingByte"].as_u64().unwrap()as u8],&mut encoding).unwrap();}
    let retained=operation.allocated_bytes();assert_eq!(retained,encoding.owned_bytes());assert_eq!(operation.len(),f["wireBytes"].as_u64().unwrap()as usize);
    let mut collection=PagedList::<OwnedOperationBytes,8194>::empty();
    while !collection.has_reserved_slot(){let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:collection.next_reserve_copy_byte_demand().unwrap(),maximum_capacity_bytes:max,maximum_depth:collection.next_reserve_depth_demand().unwrap(),..Default::default()};let work=collection.reserve_one_work_demand().unwrap();let step=match run_settled(grant,work,|effect|collection.reserve_one(effect)).result.unwrap(){semio_framework_value_persistent::list::PagedListReservationOutcome::Ready(step)=>step,_=>panic!("funded page reservation was denied")};assert!(step.progressed&&step.allocated_bytes<=max);}
    assert!(collection.push_reserved(operation).is_ok());
    let collection_bytes=collection.allocated_bytes();
    let ((),allocated,released)=semio_framework_trace_memory_testing::observe_backing(||{
        let sources:&dyn OperationSourceCollection=&collection;assert_eq!(sources.len(),1);assert!(!sources.is_empty());assert!(sources.source_at(1).is_none());
        let span=sources.source_at(0).unwrap();assert_eq!(span.len(),8194);assert_eq!(span.get(0),Some(49));assert_eq!(span.get(1),Some(55));
        for index in 2..8194{assert_eq!(span.get(index),Some(32));assert_eq!(span.get(index),collection.get(0).unwrap().byte_at(index));}
    });assert_eq!((allocated,released),(0,0));
    let mut parent=ParentAllocationReturn::<1>::try_new(max,f["maximumAllocationBytes"].as_u64().unwrap()as usize).unwrap();
    let owner=collection.get_mut(0).unwrap();
    for (items,bytes)in[(0,max),(1,0)]{let(step,a,r)=semio_framework_trace_memory_testing::observe_backing(||owner.return_one(&mut parent,items,bytes));assert_eq!(step.unwrap(),OperationByteReturnStep::Pending{returned_items:0,returned_bytes:0});assert_eq!((a,r),(0,0));assert_eq!(owner.len(),8194);assert_eq!(owner.allocated_bytes(),retained);}
    let mut physical=0;let mut handed=0;
    for _ in 0..f["maximumTurns"].as_u64().unwrap(){
        if !parent.terminal_is_empty(){
            let demand=parent.next_close_byte_demand();
            let(step,a,r)=semio_framework_trace_memory_testing::observe_backing(||parent.close_step(1,demand-1));assert_eq!(step,AllocationReturnStep::Pending{released_items:0,released_bytes:0});assert_eq!((a,r),(0,0));
            let(step,a,r)=semio_framework_trace_memory_testing::observe_backing(||parent.close_step(1,max));assert_eq!(a,0);assert_eq!(step,AllocationReturnStep::Pending{released_items:1,released_bytes:demand});assert_eq!(r,demand);assert!(r<=max);physical+=r;
        }else{
            let(step,a,r)=semio_framework_trace_memory_testing::observe_backing(||owner.return_one(&mut parent,1,max));assert_eq!((a,r),(0,0));
            match step.unwrap(){OperationByteReturnStep::Pending{returned_items,returned_bytes}=>{assert!(returned_items<=1);assert_eq!(parent.retained_bytes(),returned_bytes);handed+=returned_bytes;if returned_bytes!=0&&owner.allocated_bytes()!=0{let kept=owner.allocated_bytes();let(step,a,r)=semio_framework_trace_memory_testing::observe_backing(||owner.return_one(&mut parent,1,max));assert_eq!(step.unwrap(),OperationByteReturnStep::Pending{returned_items:0,returned_bytes:0});assert_eq!((a,r),(0,0));assert_eq!(owner.allocated_bytes(),kept);assert_eq!(parent.retained_bytes(),returned_bytes);}},OperationByteReturnStep::Complete=>break}
        }
    }
    assert!(owner.terminal_is_empty()&&parent.terminal_is_empty());assert_eq!(handed,retained);assert_eq!(physical,retained);assert_eq!(owner.allocated_bytes(),0);
    let((),a,r)=semio_framework_trace_memory_testing::observe_backing(||{assert!(collection.pop().unwrap().terminal_is_empty());});assert_eq!((a,r),(0,0));
    let mut outer=0;
    while !collection.terminal_is_empty(){let(step,a,r)=semio_framework_trace_memory_testing::observe_backing(||collection.return_empty_page(&mut parent,1));let step=step.unwrap();assert!(step.progressed);assert_eq!((a,r),(0,0));assert_eq!(step.returned_allocation_bytes,parent.retained_bytes());let(drain,a,r)=semio_framework_trace_memory_testing::observe_backing(||parent.close_step(1,max));assert_eq!(a,0);assert!(r<=max);assert_eq!(drain,AllocationReturnStep::Pending{released_items:1,released_bytes:r});outer+=r;}
    assert!(parent.terminal_is_empty());assert_eq!(outer,collection_bytes);
}

