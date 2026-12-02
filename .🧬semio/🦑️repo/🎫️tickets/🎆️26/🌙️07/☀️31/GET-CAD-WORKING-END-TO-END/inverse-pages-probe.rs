use semio_framework_value_paged_list::{PagedList, PagedListReservationOutcome};
use semio_framework_value_paged_list::retained_clone::{AuthoringWallet, RetainedCloneGrant, RetainedCloneProgress};

fn reserve(list: &mut PagedList<u32, 16>, limit: usize) {
    let grant = RetainedCloneGrant {
        maximum_items: 1,
        maximum_copy_bytes: 4096,
        maximum_capacity_bytes: 4096,
        maximum_release_bytes: 4096,
        maximum_depth: 64,
    };
    let stock = RetainedCloneGrant { maximum_items: 17, maximum_copy_bytes: 69_632, maximum_capacity_bytes: 69_632, ..grant };
    let mut wallet = AuthoringWallet::new(stock, 32_768);
    for _ in 0..16 {
        if list.capacity() >= limit { return; }
        let step = wallet.run(grant, 2048, |effect| list.reserve_capacity_one(limit, effect))
            .expect("authorize reservation")
            .expect("funded reservation")
            .output;
        let PagedListReservationOutcome::Ready(progress) = step.result.expect("reserve the selected page") else { panic!("reservation denied") };
        assert!(progress.progressed);
        wallet.post(RetainedCloneProgress { copied_items: 1, copied_bytes: progress.placed_bytes, retained_capacity_bytes: progress.allocated_bytes, ..Default::default() }).unwrap();
    }
    panic!("reservation did not reach its declared capacity");
}

fn main() {
    let initial = || {
        let mut list = PagedList::with_page_items(2);
        for value in [1, 2] { list.try_push(value).unwrap(); }
        list
    };
    let mut partial = initial();
    reserve(&mut partial, 3);
    partial.push_reserved(3).unwrap();
    assert!(partial.next_capacity_allocation_bytes(4).is_err());
    let mut extendable = initial();
    let capacity = extendable.whole_page_extent(3);
    reserve(&mut extendable, capacity);
    for value in [3, 4] { extendable.push_reserved(value).unwrap(); }
    assert_eq!(extendable.iter().copied().collect::<Vec<_>>(), vec![1, 2, 3, 4]);
    println!("exact partial page refused the next append and the whole-page reservation preserved all four rows");
}
