fn bytes_page(page: usize, offset: usize) -> PagedList<u8, {usize::MAX}> {
    fn path(page: usize, height: usize, offset: usize) -> Vec<Page<u8>> {
        if height == 0 {
            let mut items = Vec::with_capacity(PAGE_BYTES);
            items.resize(offset, 0x5a);
            return vec![Page::Leaf {items, slots: PAGE_BYTES}];
        }
        let slot = PagedList::<u8, {usize::MAX}>::slot(page, height);
        let mut children = std::array::from_fn(|_| Vec::new());
        children[slot] = path(page, height-1, offset);
        vec![Page::Branch{height, children}]
    }
    let height = if page == 0 {0} else if page < 16 {1} else {2};
    PagedList { root: path(page,height,offset), length: page*PAGE_BYTES+offset, capacity: (page+1)*PAGE_BYTES,
        allocated: 0, payload_page_bytes: PAGE_BYTES, reservation_epoch: 0 }
}
fn leaf<const N: usize>(list: &PagedList<u8,N>, page: usize) -> &[u8] {
    let mut link = &list.root;
    for height in (0..=list.height()).rev() {
        match &link[0] {
            Page::Branch {children,..} => link=&children[PagedList::<u8,N>::slot(page,height)],
            Page::Leaf { items,.. } => return items,
        }
    }
    panic!("missing leaf")
}
fn exercise(page: usize, offset: usize, length: usize, expected: usize) {
    let mut list=bytes_page(page,offset);
    let bytes=(0..length).map(|i| (i*137+page) as u8).collect::<Vec<_>>();
    let address=bytes.as_ptr();
    let backing=leaf(&list,page).as_ptr();
    let count_before=list.length;
    let quote=list.next_bulk_append_demand(length).unwrap();
    if expected==0 {
        assert!(quote.is_none());
        let turn=list.append_borrowed_effect(&bytes,&mut effect(full(),0,None));
        assert_eq!(turn.work,0);
        assert_eq!(turn.result.unwrap(),(0,Default::default()));
        return;
    }
    let (count,demand,work)=quote.unwrap();
    assert_eq!(count,expected);
    assert_eq!(demand.copy_bytes,count+size_of::<usize>());
    for (g,fuel) in [(RetainedCloneGrant{maximum_items:0,..full()},work),
        (RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..full()},work),
        (RetainedCloneGrant{maximum_depth:demand.depth-1,..full()},work),(full(),work-1)] {
        let turn=list.append_borrowed_effect(&bytes,&mut effect(g,fuel,None));
        assert_eq!(turn.work,0);
        assert_eq!(turn.result.unwrap(),(0,Default::default()));
        assert_eq!(list.length,count_before);
        assert_eq!(leaf(&list,page).len(),offset);
        assert_eq!(leaf(&list,page).as_ptr(),backing);
    }
    for refusal_point in 0..work {
        let turn=list.append_borrowed_effect(&bytes,&mut effect(full(),work,Some(u128::from(refusal_point))));
        assert!(turn.result.is_err());
        assert_eq!(turn.work,u128::from(refusal_point));
        assert_eq!(list.length,count_before);
        assert_eq!(leaf(&list,page).len(),offset);
    }
    let exact=RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes,maximum_depth:demand.depth,..full()};
    let turn=list.append_borrowed_effect(&bytes,&mut effect(exact,work,None));
    assert_eq!(turn.work,u128::from(work));
    let (published,receipt)=turn.result.unwrap();
    assert_eq!(published,count);
    assert_eq!(receipt,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()});
    assert_eq!(list.length,count_before+count);
    assert_eq!(leaf(&list,page).as_ptr(),backing);
    assert_eq!(&leaf(&list,page)[offset..],&bytes[..count]);
    assert!(leaf(&list,page)[..offset].iter().all(|byte|*byte==0x5a));
    assert_eq!(bytes.as_ptr(),address);
}
#[test]
fn neutral_ranges_and_every_work_refusal() { TESTS }

#[test]
fn work_for_actual_single_byte_append_vs_one_borrowed_leaf() {
    let source = [0x93;PAGE_BYTES];
    for page in [0,1,16] {
        let mut atom = bytes_page(page,0);
        let mut bulk = bytes_page(page,0);
        let mut single_work = 0;
        let mut single_copied = 0;
        for byte in source {
            let w = atom.push_reserved_source_work_demand().unwrap();
            let turn = atom.push_reserved_effect(&mut Some(byte),&mut effect(full(),w,None));
            let RetainedCloneStep::Complete(output) = turn.result.unwrap() else { panic!("original byte append refused") };
            single_work += turn.work;
            single_copied += output.copied_bytes;
        }
        let (_,_,work) = bulk.next_bulk_append_demand(source.len()).unwrap().unwrap();
        let turn = bulk.append_borrowed_effect(&source,&mut effect(full(),work,None));
        let (count,output) = turn.result.unwrap();
        assert_eq!(count,PAGE_BYTES);
        assert_eq!(single_work,turn.work * PAGE_BYTES as u128);
        assert_eq!(leaf(&atom,page),leaf(&bulk,page));
        println!("page {page}: path Work {single_work} -> {}; quoted copy {single_copied} -> {}",turn.work,output.copied_bytes);
    }
}
