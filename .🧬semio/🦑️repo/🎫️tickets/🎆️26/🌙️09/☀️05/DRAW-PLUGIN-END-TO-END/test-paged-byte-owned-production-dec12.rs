//! 🧪️ Exercises the actual staged byte list, controller and ownership return.
use owned_byte_list::{PagedList,PagedByteOwnedCursor};
use semio_framework_value_testing_effect_bank::{
    EffectBank, Wallet, RetainedCloneGrant, RetainedCloneProgress, RetainedAllocationEffect, RetainedWorkOutcome, ValueError,
};

const SMALL: &[u8] = include_bytes!("CANCELLATION_FILE");
const LARGE: &[u8] = include_bytes!("BULK_FILE");
type Source = PagedList<u8, 16384>;

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096 + 512,
        maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 }
}

fn bank() -> EffectBank {
    EffectBank::new(Wallet::new(RetainedCloneGrant { maximum_items: 1 << 22, maximum_copy_bytes: 1 << 30,
        maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 }, 1 << 20))
}

fn run<T>(bank: &mut EffectBank, work: u64, grant: RetainedCloneGrant,
          f: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<(T, RetainedCloneProgress), ValueError>) -> (T, u128) {
    let turn = bank.run_outcome(grant, work, |effect| {
        let result = f(effect);
        assert!(effect.remaining_work_units().is_ok());
        RetainedWorkOutcome { result, work: effect.performed_work() }
    });
    let (value, progress) = turn.result.unwrap();
    assert!(progress.fits(grant));
    assert_eq!(bank.take_admitted(), (turn.work > 0).then_some(true));
    if turn.work == 0 { assert_eq!(progress, RetainedCloneProgress::default()); }
    (value, turn.work)
}

fn source(page: usize, bytes: &[u8]) -> Source {
    let mut source = Source::with_payload_page_bytes(page).unwrap();
    for &byte in bytes { source.try_push(byte).unwrap(); }
    source
}

fn step(cursor: &mut PagedByteOwnedCursor<16384>, data: &mut [u8],
        effect: &mut RetainedAllocationEffect<'_>) -> Result<(usize, RetainedCloneProgress), ValueError> {
    let (progress, size) = cursor.step(data, effect)?;
    Ok((size, progress))
}

#[test]
fn one_unit_cancel_restores_every_cut() {
    let mut cuts = 0;
    for cut in 0..400 {
        let mut source = source(CANCELLATION_PAGE, SMALL);
        let location = std::ptr::from_ref(source.get(0).unwrap());
        let mut bank = bank();
        assert!(run(&mut bank, 0, grant(), |effect| PagedByteOwnedCursor::begin(&mut source,effect)).0.is_none());
        assert_eq!(source.len(), SMALL.len());
        let mut cursor = run(&mut bank, 1, grant(), |effect| PagedByteOwnedCursor::begin(&mut source,effect)).0.unwrap();
        assert!(source.terminal_is_empty());
        let mut result = Vec::new();
        let mut byte = [0];
        let mut complete = false;
        for _ in 0..cut {
            if cursor.ready() { complete = true; break; }
            assert_eq!(run(&mut bank, 0, grant(), |effect| step(&mut cursor,&mut byte,effect)), (0,0));
            let (size,spent) = run(&mut bank, 1, grant(), |effect| step(&mut cursor,&mut byte,effect));
            assert_eq!(spent, 1);
            result.extend_from_slice(&byte[..size]);
        }
        cursor.cancel();
        while !cursor.ready() {
            assert_eq!(run(&mut bank, 0, grant(), |effect| step(&mut cursor,&mut [],effect)), (0,0));
            assert_eq!(run(&mut bank, 1, grant(), |effect| step(&mut cursor,&mut [],effect)), (0,1));
        }
        assert_eq!(run(&mut bank, 0, grant(), |effect| cursor.return_into(&mut source,effect)), (false,0));
        assert_eq!(run(&mut bank, 1, grant(), |effect| cursor.return_into(&mut source,effect)), (true,1));
        assert_eq!(std::ptr::from_ref(source.get(0).unwrap()),location);
        assert!(source.iter().copied().eq(SMALL.iter().copied()));
        assert_eq!(&result[..],&SMALL[..result.len()]);
        cuts += 1;
        if complete {
            assert_eq!(&result[..],SMALL);
            break;
        }
    }
    assert!(cuts>120 && cuts<400);
    eprintln!("{cuts} cuts restored exact bytes and payload address");
}

#[test]
fn contiguous_reads_are_bounded_by_work_copy_and_page() {
    let mut source = source(BULK_PAGE,LARGE);
    let mut bank = bank();
    let mut cursor = run(&mut bank,1,grant(),|effect|PagedByteOwnedCursor::begin(&mut source,effect)).0.unwrap();
    let mut result=[0; LARGE.len()];
    let mut at=0;
    let mut burst=0;
    let mut strides=0;
    while !cursor.ready() {
        let demand=cursor.demand().unwrap();
        let mut physical=grant();
        physical.maximum_copy_bytes=demand.copy_bytes-1;
        assert_eq!(run(&mut bank,4096,physical,|effect|step(&mut cursor, &mut result[at..], effect)),(0,0));
        let (size,spent)=run(&mut bank,997,grant(),|effect|step(&mut cursor, &mut result[at..], effect));
        assert!(spent>=1 && spent<=997);
        if size!=0 { assert_eq!(spent, size as u128); }
        at+=size;
        burst=burst.max(size);
        strides+=1;
        assert!(strides<40);
    }
    assert_eq!(run(&mut bank,1,grant(),|effect|cursor.return_into(&mut source,effect)),(true,1));
    assert_eq!(at,LARGE.len());
    assert_eq!(burst,997);
    assert_eq!(&result[..],LARGE);
    assert!(source.iter().copied().eq(LARGE.iter().copied()));
    eprintln!("{at} bytes in {strides} paid traversal turns, maximum contiguous burst {burst}");
}

#[test]
fn empty_source_with_reserved_backing_keeps_its_capacity() {
    let mut source = source(2,&[]);
    for _ in 0..4 {
        if source.has_reserved_slot() { break; }
        source.reserve_one_cold(1 << 20).unwrap();
    }
    let capacity = source.capacity();
    assert!(capacity > 0);
    let mut bank = bank();
    let mut cursor = run(&mut bank,1,grant(),|effect|PagedByteOwnedCursor::begin(&mut source,effect)).0.unwrap();
    assert!(cursor.ready());
    assert!(source.terminal_is_empty());
    assert_eq!(run(&mut bank,1,grant(),|effect|cursor.return_into(&mut source,effect)),(true,1));
    assert!(source.is_empty());
    assert_eq!(source.capacity(),capacity);
}
