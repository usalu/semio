use super::*;

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageLaw {
    items: usize,
    item_bytes: usize,
    page_items: usize,
    page_slots: Vec<usize>,
    page_release_bytes: Vec<usize>,
    maximum_release_bytes: usize,
}

/// 🧮️ Keeps an edit in order across page boundaries and releases each exact physical backing independently.
#[test]
fn mutation_pages_keep_order_and_bound_each_backing_release() {
    type Mutation = [u8; 256];
    let law: PageLaw = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    assert_eq!(law.page_items, PAGE_ITEMS);
    assert_eq!(law.item_bytes, size_of::<Mutation>());

    let mut pages = ArtifactMutationPages::<Mutation>::new(law.items).unwrap();
    let directory_bytes = pages.directory_bytes();
    assert_eq!(directory_bytes, ArtifactMutationPages::<Mutation>::directory_demand(law.items).capacity_bytes);
    let mut expected = 0;
    let mut admitted_bytes = 0;
    for slots in law.page_slots {
        let demand = pages.next_page_demand().unwrap();
        assert_eq!(demand.capacity_bytes, slots * law.item_bytes);
        let grant = RetainedCloneGrant {
            maximum_items: 1,
            maximum_copy_bytes: demand.copy_bytes,
            maximum_capacity_bytes: demand.capacity_bytes,
            maximum_release_bytes: 0,
            maximum_depth: demand.depth,
        };
        assert_eq!(pages.admit_page(RetainedCloneGrant { maximum_capacity_bytes: demand.capacity_bytes - 1, ..grant }).unwrap(), Default::default());
        assert!(pages.push([0; 256]).is_err());
        let receipt = pages.admit_page(grant).unwrap();
        assert_eq!(receipt.retained_capacity_bytes, demand.capacity_bytes);
        admitted_bytes += receipt.retained_capacity_bytes;
        for _ in 0..slots {
            pages.push([expected as u8; 256]).unwrap();
            expected += 1;
        }
    }
    assert_eq!(pages.iter().map(|item| usize::from(item[0])).collect::<Vec<_>>(), (0..law.items).collect::<Vec<_>>());
    assert!(admitted_bytes > law.maximum_release_bytes);
    assert_eq!(pages.next_page_demand(), None);

    for expected in 0..law.items {
        assert_eq!(pages.get(0).unwrap()[0], expected as u8);
        assert_eq!(pages.get(pages.len() - 1).unwrap()[0], (law.items - 1) as u8);
        let item = pages.pop_front().unwrap();
        pages.restore_front(item);
        assert_eq!(pages.pop_front().unwrap()[0], expected as u8);
    }
    let mut released_bytes = 0;
    for release in law.page_release_bytes.into_iter().chain([directory_bytes]) {
        assert_eq!(pages.empty_release_bytes(), release);
        assert!(release <= law.maximum_release_bytes);
        pages.release_empty_backing();
        released_bytes += release;
    }
    assert!(pages.backing_is_empty());
    assert_eq!(released_bytes, admitted_bytes + directory_bytes);
}

fn pay<T>(grant: RetainedCloneGrant, work: u64, step: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> T) -> (T, u128) {
    let mut turn = semio_framework_job::OriginalRetirementPump::new().turn(work, u64::MAX, || Some(0), grant).unwrap();
    turn.with_effect(step).unwrap().unwrap()
}

#[test]
fn paid_append_keeps_the_original_until_a_funded_slot_is_available() {
    type Mutation = Box<[u8; 32]>;
    let rows: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/paid-moves.json")).unwrap();
    let demand = ArtifactMutationPages::<Mutation>::append_original_demand();
    let full = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 16384, maximum_release_bytes: 4096, maximum_depth: 64 };
    for row in rows.as_array().unwrap() {
        let count = row["count"].as_u64().unwrap() as usize;
        let page_items = row["pageItems"].as_u64().unwrap() as usize;
        assert_eq!(PAGE_ITEMS, page_items);
        assert_eq!(row["unchangedWhenDenied"].as_bool(), Some(true));
        let mut pages = ArtifactMutationPages::new(count).unwrap();
        for (index, value) in row["expected"].as_array().unwrap().iter().enumerate() {
            let number = value.as_u64().unwrap() as u8;
            let mut original: Option<Mutation> = Some(Box::new([number; 32]));
            let address = original.as_ref().unwrap().as_ptr();
            if index % page_items == 0 {
                let (denied, work) = pay(full, 1, |effect| pages.append_original(&mut original, effect));
                assert!(denied.unwrap().is_none());
                assert_eq!(work, 0);
                assert_eq!(original.as_ref().unwrap().as_ptr(), address);
                assert_eq!(pages.len(), index);
                assert!(pages.admit_page(full).unwrap().retained_capacity_bytes > 0);
            }
            for (grant, work) in [(RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..full }, 1), (full, 0)] {
                let (denied, spent) = pay(grant, work, |effect| pages.append_original(&mut original, effect));
                assert!(denied.unwrap().is_none());
                assert_eq!(spent, 0);
                assert_eq!(original.as_ref().unwrap().as_ptr(), address);
                assert_eq!(pages.len(), index);
            }
            let (appended, work) = pay(full, 1, |effect| pages.append_original(&mut original, effect));
            let receipt = appended.unwrap().unwrap();
            assert_eq!(receipt.copied_items, 1);
            assert_eq!(receipt.copied_bytes, demand.copy_bytes);
            assert_eq!(receipt.retained_capacity_bytes, 0);
            assert_eq!(work, 1);
            assert!(original.is_none());
            assert_eq!(pages.iter().last().unwrap().as_ptr(), address);
        }
        assert_eq!(pages.iter().map(|value| value[0] as u64).collect::<Vec<_>>(), row["expected"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap()).collect::<Vec<_>>());
        let mut extra = Some(Box::new([0; 32]));
        let (full_page, spent) = pay(full, 1, |effect| pages.append_original(&mut extra, effect));
        assert!(full_page.is_err());
        assert_eq!(spent, 0);
        assert!(extra.is_some());
    }
}

#[test]
fn cancel_releases_original_mutations_and_both_preview_pages() {
    use semio_framework_value::{RetainedWorkPoll, admit_owned_retirement, close_factory_ticket, factory_ticket_demands};
    type Mutation = Box<[u8; 32]>;
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/paid-moves.json")).unwrap();
    let case = law.as_array().unwrap().iter().find(|row| row["count"].as_u64() == Some(PAGE_ITEMS as u64 + 1)).unwrap();
    let count = case["count"].as_u64().unwrap() as usize;
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 16384, maximum_release_bytes: 4096, maximum_depth: 64 };
    let mut pages = ArtifactMutationPages::<Mutation>::new(count).unwrap();
    let mut held_bytes = count * size_of::<[u8; 32]>() + pages.directory_bytes();
    for (index, row) in case["expected"].as_array().unwrap().iter().enumerate() {
        if index % PAGE_ITEMS == 0 { held_bytes += pages.admit_page(grant).unwrap().retained_capacity_bytes; }
        let mut original = Some(Box::new([row.as_u64().unwrap() as u8; 32]));
        let (receipt, _) = pay(grant, 1, |effect| pages.append_original(&mut original, effect));
        assert!(receipt.unwrap().is_some());
    }
    let mut original = Some(pages);
    let (birth, _) = pay(grant, 4096, |effect| admit_owned_retirement(&mut original, effect));
    let (ticket, progress) = birth.result.unwrap().unwrap();
    assert!(original.is_none());
    let mut ticket = Some(ticket);
    let mut allocated = progress.retained_capacity_bytes;
    let mut released = 0;
    for _ in 0..4096 {
        let Some(owner) = ticket.as_ref() else { break };
        let demand = factory_ticket_demands(owner, grant.maximum_copy_bytes).unwrap();
        assert!(semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand));
        let (poll, _) = pay(grant, 4096, |effect| close_factory_ticket(&mut ticket, grant.maximum_copy_bytes, effect));
        if let RetainedWorkPoll::Complete(turn) = poll {
            let progress = turn.result.unwrap().progress();
            allocated += progress.retained_capacity_bytes;
            released += progress.released_bytes;
        }
    }
    assert!(ticket.is_none());
    assert_eq!(released - allocated, held_bytes);
}
