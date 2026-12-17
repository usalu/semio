//! 🧪️ Drives actual shared list pages with one-unit effects.
use owned_byte_list::{PagedList, SharedPagedListReader, StablePagedListField};
use semio_framework_value_testing_effect_bank::{
    EffectBank, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome,
    ValueError, Wallet,
};
use std::sync::Arc;

const N: usize = { usize::MAX };
type List = PagedList<u32, N>;
struct Fixture(List);

unsafe impl StablePagedListField<u32, N> for Fixture {
    fn stable_paged_list(&self) -> &List { &self.0 }
}

type Reader = SharedPagedListReader<Fixture, u32, N>;

fn bank() -> EffectBank {
    EffectBank::new(Wallet::new(
        RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 22, ..grant() }, 100000))
}

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1024, maximum_capacity_bytes: 0,
        maximum_release_bytes: 0, maximum_depth: 1 }
}

fn turn<T>(bank: &mut EffectBank, units: u64, grant: RetainedCloneGrant,
           run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<(T, RetainedCloneProgress), ValueError>)
    -> (T, u128)
{
    let result = bank.run_outcome(grant, units, |effect| {
        let result=run(effect);
        assert!(effect.actual().is_none());
        assert!(effect.remaining_work_units().is_ok());
        RetainedWorkOutcome { result, work: effect.performed_work() }
    });
    let (value, progress) = result.result.unwrap();
    assert!(progress.fits(grant));
    assert_eq!(bank.take_admitted(), (result.work > 0).then_some(true));
    if result.work == 0 { assert_eq!(progress, Default::default()); }
    (value, result.work)
}

fn fixture() -> (Arc<Fixture>, Vec<usize>) {
    let v: serde_json::Value = serde_json::from_str(include_str!("READER_FIXTURE")).unwrap();
    let mut list=List::with_payload_page_bytes(v["pageBytes"].as_u64().unwrap() as usize).unwrap();
    for triple in v["samples"].as_array().unwrap() { list.try_push(triple.as_u64().unwrap() as u32).unwrap(); }
    let indices=v["indices"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as usize).collect();
    (Arc::new(Fixture(list)), indices)
}

#[test]
fn one_unit_reads_reuse_leaf_and_release_only_extra_arc() {
    let (owner, indices) = fixture();
    let mut bank=bank();
    assert!(turn(&mut bank, 0, grant(), |effect| Reader::begin(&owner,effect)).0.is_none());
    assert_eq!(Arc::strong_count(&owner), 1);
    let mut reader=turn(&mut bank, 1, grant(), |effect| Reader::begin(&owner,effect)).0.unwrap();
    assert_eq!(Arc::strong_count(&owner), 2);
    let mut count=0;
    let mut atomic=0;
    for index in indices.into_iter().chain(0..owner.0.len()) {
        let mut read = false;
        atomic += owner.0.get_source_work_demand(index).unwrap();
        for _ in 0..32 {
            let quote=reader.read_demand(index).unwrap();
            let denied=RetainedCloneGrant { maximum_copy_bytes: quote.copy_bytes-1, ..grant() };
            assert_eq!(turn(&mut bank, 1, denied, |effect| {
                let (progress,value)=reader.step(index,effect)?;
                Ok((value,progress))
            }), (None,0));
            let (value,spent)=turn(&mut bank, 1, grant(), |effect| {
                let (progress,value)=reader.step(index,effect)?;
                Ok((value,progress))
            });
            assert_eq!(spent,1);
            count+=1;
            if let Some(value)=value {
                assert_eq!(value,*owner.0.get(index).unwrap());
                read = true;
                break;
            }
        }
        assert!(read, "index {index} did not complete");
    }
    assert!(count < atomic);
    assert_eq!(turn(&mut bank, 0, grant(), |effect| reader.close(&owner,effect)), (false,0));
    assert_eq!(Arc::strong_count(&owner),2);
    assert_eq!(turn(&mut bank, 1, grant(), |effect| reader.close(&owner,effect)), (true,1));
    assert_eq!(Arc::strong_count(&owner),1);
    eprintln!("521 sequential values and 10 disjoint requests, {count} paid steps versus {atomic} atomic lookup Work");
}

#[test]
fn cancellation_can_return_shared_header_before_each_lookup_transition() {
    let (owner, _) = fixture();
    let mut bank=bank();
    for cut in 0..8 {
        let mut reader=turn(&mut bank, 1, grant(), |effect| Reader::begin(&owner,effect)).0.unwrap();
        for _ in 0..cut {
            let (value,spent)=turn(&mut bank,1,grant(), |effect|{
                let (progress,value)=reader.step(519,effect)?;
                Ok((value,progress))
            });
            assert_eq!(spent,1);
            if value.is_some(){ break; }
        }
        let (other, _) = fixture();
        let mismatch=bank.run_outcome(grant(),1,|effect| {
            let result=reader.close(&other,effect);
            RetainedWorkOutcome { result, work:effect.performed_work() }
        });
        assert!(mismatch.result.is_err());
        assert_eq!(mismatch.work,0);
        let _=bank.take_admitted();
        assert_eq!(turn(&mut bank,1,grant(),|effect|reader.close(&owner,effect)),(true,1));
        assert_eq!(Arc::strong_count(&owner),1);
    }
}
