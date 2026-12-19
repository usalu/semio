use super::*;
use semio_framework_value::retained_clone::{OriginalEffectAuthority, OriginalEffectProducer, OriginalSourceTurnIdentity};
use semio_framework_value::{RetainedCloneGrant, RetainedWorkOutcome, RetainedWorkPoll};
use semio_framework_value_testing_allocator::observe_retirement_allocations as observe;
use semio_framework_value_testing_effect_bank::{EffectBank, Wallet};

struct Driver;
struct Context<'a> {
    table: &'a mut StoreTable<String, String>,
    turn: TableTurn,
    body: usize,
    source: OriginalSourceTurnIdentity,
}
impl OriginalEffectProducer for Driver {
    type Output = RetainedCloneStep;
    type Failure = OriginalRetirementFailure;
    type Context<'a, 'b>
        = Context<'a>
    where
        'b: 'a;
    fn validate_context<'a, 'b>(&self, _: &Context<'a>) -> Result<(), ValueError>
    where
        'b: 'a,
    {
        Ok(())
    }
    fn source_turn<'a, 'b>(&self, c: &Context<'a>) -> Option<OriginalSourceTurnIdentity>
    where
        'b: 'a,
    {
        Some(c.source)
    }
    fn receive<'r, 'a, 'b>(&mut self, c: &mut Context<'a>, e: &mut RetainedAllocationEffect<'_>, r: Reply<'r>) -> Result<Complete<'r>, ValueError>
    where
        'b: 'a,
    {
        c.table.drive(c.body, c.turn, false, None, e, r)
    }
    fn recover<'r, 'a, 'b>(&mut self, c: &mut Context<'a>, e: &mut RetainedAllocationEffect<'_>, r: Reply<'r>) -> Result<Complete<'r>, ValueError>
    where
        'b: 'a,
    {
        c.table.drive(c.body, c.turn, true, None, e, r)
    }
}
fn grant(d: RetirementDemand) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth }
}
fn paid_simple(bank: &mut EffectBank, d: RetirementDemand, call: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), ValueError>) {
    let g = grant(d);
    let ((poll, actual), done, heap) = {
        let mut done = false;
        let (r, heap) = observe(|| {
            bank.run(g, 1, |effect| {
                let (ok, progress) = call(effect).unwrap();
                done = ok;
                RetainedWorkPoll::Complete(RetainedWorkOutcome::<_, ValueError> { result: Ok(progress), work: if ok { 1 } else { 0 } })
            })
        });
        (r, done, heap)
    };
    let RetainedWorkPoll::Complete(turn) = poll else { panic!("simple turn stayed pending") };
    let progress = turn.result.unwrap();
    assert!(done);
    assert_ne!(bank.take_admitted(), Some(false));
    assert_eq!(actual.unwrap_or(0), heap.0);
    assert_eq!(heap, (progress.retained_capacity_bytes, progress.released_bytes));
    bank.post(progress, g, heap);
}
fn paid_drive(bank: &mut EffectBank, authority: &mut OriginalEffectAuthority<Driver>, context: &mut Context<'_>, d: RetirementDemand, units: u64, deny: bool) {
    let g = if deny { RetainedCloneGrant { maximum_items: 0, ..grant(d) } } else { grant(d) };
    let (mut action, mut output) = (None, None);
    let before_work = *bank.wallet().original_work();
    let mut heap = (0, 0);
    for _ in 0..128 {
        let ((poll, actual), observed) = observe(|| {
            bank.run(g, units, |effect| {
                let before = effect.performed_boundary();
                let done = authority.drive(context, effect, &mut action).unwrap();
                let work = effect.performed_since(before).unwrap();
                if done {
                    RetainedWorkPoll::Complete(RetainedWorkOutcome::<(), ValueError> { result: Ok(()), work })
                } else {
                    RetainedWorkPoll::Pending { work }
                }
            })
        });
        heap.0 += observed.0;
        heap.1 += observed.1;
        if let Some(actual) = actual {
            assert_eq!(actual, heap.0);
        }
        if matches!(poll, RetainedWorkPoll::Pending { .. }) {
            continue;
        }
        let progress = action.as_ref().unwrap().recorded_reply().unwrap().as_ref().unwrap().progress();
        if deny {
            assert_eq!(progress, RetainedCloneProgress::default());
            assert_eq!(heap, (0, 0));
            assert_eq!(*bank.wallet().original_work(), before_work);
        }
        assert_ne!(bank.take_admitted(), Some(false));
        assert_eq!(heap, (progress.retained_capacity_bytes, progress.released_bytes));
        bank.post(progress, g, heap);
        let d = OriginalEffectAuthority::<Driver>::transfer_reply_demand().unwrap();
        let g = grant(d);
        let ((poll, actual), heap) = observe(|| bank.run(g, 1, |effect| RetainedWorkPoll::Complete(authority.transfer_reply_into(context, &mut action, &mut output, effect))));
        let RetainedWorkPoll::Complete(turn) = poll else { panic!("reply stayed pending") };
        let progress = turn.result.unwrap().unwrap();
        assert_ne!(bank.take_admitted(), Some(false));
        assert_eq!(actual.unwrap_or(0), heap.0);
        assert_eq!(heap, (progress.retained_capacity_bytes, progress.released_bytes));
        bank.post(progress, g, heap);
        if progress == RetainedCloneProgress::default() {
            assert!(output.take().unwrap().is_ok());
            return;
        }
        let d = OriginalEffectAuthority::<Driver>::reply_release_demand().unwrap();
        let g = grant(d);
        let ((poll, actual), heap) = observe(|| {
            bank.run(g, 1, |effect| {
                assert!(effect.performed(1).unwrap());
                let result = output.take().unwrap();
                assert!(result.is_ok());
                RetainedWorkPoll::Complete(RetainedWorkOutcome::<_, ValueError> { result: Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() }), work: 1 })
            })
        });
        let RetainedWorkPoll::Complete(turn) = poll else { panic!("reply release stayed pending") };
        assert_ne!(bank.take_admitted(), Some(false));
        let progress = turn.result.unwrap();
        assert_eq!(actual.unwrap_or(0), heap.0);
        assert_eq!(heap, (progress.retained_capacity_bytes, progress.released_bytes));
        bank.post(progress, g, heap);
        return;
    }
    panic!("original cursor action stayed pending")
}
#[test]
fn cancellation_keeps_driving_until_the_original_table_returns() {
    let laws: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for law in laws.as_array().unwrap() {
        let mut map = RetainedOrderedMap::new();
        map.cold_insert(String::from("old"), String::from("original"));
        let original_ptr = map.get("old").unwrap().as_ptr();
        let mut table = StoreTable::from_cold(map);
        let mut key = Some(String::from("new"));
        let mut value = Some(String::from("candidate"));
        let mut bank = EffectBank::new(Wallet::new(RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 26, maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 26, maximum_depth: 256 }, 1 << 30));
        let denied_grant = RetainedCloneGrant { maximum_items: 0, ..grant(StoreTable::<String, String>::begin_demand()) };
        let ((poll, actual), heap) = observe(|| {
            bank.run(denied_grant, 1, |effect| {
                let (done, progress) = table.begin(&mut key, &mut value, effect).unwrap();
                assert!(!done);
                RetainedWorkPoll::Complete(RetainedWorkOutcome::<_, ValueError> { result: Ok(progress), work: 0 })
            })
        });
        let RetainedWorkPoll::Complete(denied) = poll else { panic!("denied birth stayed pending") };
        let denied = denied.result.unwrap();
        assert_eq!(denied, RetainedCloneProgress::default());
        assert_eq!((actual, heap), (None, (0, 0)));
        assert_ne!(bank.take_admitted(), Some(false));
        bank.post(denied, denied_grant, heap);
        assert!(key.is_some() && value.is_some() && table.read().is_some());
        paid_simple(&mut bank, StoreTable::<String, String>::begin_demand(), |e| table.begin(&mut key, &mut value, e));
        assert!(table.read().is_none());
        let cut = law["cancelAt"].as_u64();
        let mut authority = OriginalEffectAuthority::new(Driver);
        let mut did_cancel = false;
        for n in 0..10000 {
            if !did_cancel && cut.is_some_and(|cut| n >= cut) {
                let d = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() };
                paid_simple(&mut bank, d, |e| table.cancel(e));
                did_cancel = true;
            }
            if table.read().is_some() {
                break;
            }
            let (turn, d, work) = table.quote(64).unwrap();
            let source = bank.source_witness().identity();
            paid_drive(&mut bank, &mut authority, &mut Context { table: &mut table, turn, body: 64, source }, d, work, true);
            assert_eq!(table.quote(64).unwrap(), (turn, d, work));
            assert!(table.read().is_none());
            let source = bank.source_witness().identity();
            paid_drive(&mut bank, &mut authority, &mut Context { table: &mut table, turn, body: 64, source }, d, work, false);
        }
        assert!(authority.into_producer().is_ok());
        let got = table.read().expect("store must return the table");
        assert_eq!(got.get("old").unwrap().as_ptr(), original_ptr);
        let actual: Vec<_> = got.keys().cloned().collect();
        let expected: Vec<_> = law["expected"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
        assert_eq!(actual, expected);
        assert_eq!(table.cancelled(), cut.is_some());
        let mut out = None;
        let d = RetirementDemand { copy_bytes: 2 * size_of::<Option<RetainedOrderedMap<String, String>>>(), depth: 1, ..Default::default() };
        paid_simple(&mut bank, d, |e| table.take_table(&mut out, e));
        drop(out.take().unwrap().into_entries().collect::<Vec<_>>());
    }
}
