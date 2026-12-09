use super::*;

#[test]
fn original_triplet_csr_matches_portable_sparse_matrix_and_closes_every_page() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧮️triplet-csr/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut entries = PagedList::default();
        for entry in case["entries"].as_array().unwrap() {
            while !entries.has_reserved_slot() {
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: entries.next_reserve_copy_byte_demand().unwrap(), maximum_capacity_bytes: entries.next_allocation_bytes().unwrap(), maximum_release_bytes: 0, maximum_depth: entries.next_reserve_depth_demand().unwrap() };
                semio_s_fem_test_support::granted(grant, |effect| entries.reserve_one_funded(effect)).result.unwrap();
            }
            entries.push_reserved(SparseTriplet { sequence: entry["sequence"].as_u64().unwrap(), row: entry["row"].as_u64().unwrap() as u32, col: entry["column"].as_u64().unwrap() as u32, value: entry["value"].as_f64().unwrap() }).unwrap();
        }
        let n = case["order"].as_u64().unwrap() as usize;
        let mut build = CsrTripletBuild::new(n, entries);
        let mut complete = false;
        for _ in 0..4096 {
            let demand = build.next_demands().unwrap();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: 0, maximum_depth: demand.depth };
            let before = (build.stage, build.allocated_bytes(), build.sort);
            if build.stage != CsrTripletBuildStage::Complete {
                for axis in fixture["deniedAxes"].as_array().unwrap() {
                    let axis = axis.as_str().unwrap();
                    if axis == "capacityBytes" && demand.capacity_bytes == 0 { continue; }
                    let mut denied = grant;
                    match axis { "items" => denied.maximum_items = 0, "copyBytes" => denied.maximum_copy_bytes -= 1, "capacityBytes" => denied.maximum_capacity_bytes -= 1, _ => denied.maximum_depth -= 1 }
                    assert_eq!(build.step_one_funded(denied).unwrap(), (false, RetainedCloneProgress::default()));
                    assert_eq!((build.stage, build.allocated_bytes(), build.sort), before);
                }
            }
            let (done, progress) = build.step_one_funded(grant).unwrap();
            assert!(progress.fits(grant));
            assert_eq!(progress.retained_capacity_bytes, build.allocated_bytes() - before.1);
            if done { complete = true; break; }
        }
        assert!(complete, "{} bounded completion", case["id"]);
        let demand = build.take_demands().expect("original matrix output demand");
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
        let before = build.matrix.as_ref().map(|matrix| (matrix as *const Csr, matrix.allocated_bytes()));
        let mut denied = grant;
        denied.maximum_copy_bytes -= 1;
        assert!(build.take_complete(denied).is_none());
        assert_eq!(build.matrix.as_ref().map(|matrix| (matrix as *const Csr, matrix.allocated_bytes())), before);
        let (mut matrix, progress) = build.take_complete(grant).expect("funded original matrix output");
        assert!(progress.fits(grant));
        for row in 0..n {
            for column in 0..n {
                let mut actual = 0.0;
                for offset in matrix.indptr(row).unwrap() as usize..matrix.indptr(row + 1).unwrap() as usize {
                    if matrix.index(offset).unwrap() as usize == column { actual += matrix.value(offset).unwrap(); }
                }
                assert_eq!(actual, case["matrix"][row * n + column].as_f64().unwrap());
            }
        }
        let mut closed = false;
        for _ in 0..4096 { if build.close_step(4096).0 { closed = true; break; } }
        assert!(closed);
        let mut closed = false;
        for _ in 0..4096 { if matrix.close_step(4096).0 { closed = true; break; } }
        assert!(closed && matrix.terminal_is_empty());
    }
}

fn paged_triplets(triplets: &[SparseTriplet]) -> PagedList<SparseTriplet, { usize::MAX }> {
    let mut entries = PagedList::default();
    for triplet in triplets {
        while !entries.has_reserved_slot() {
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: entries.next_reserve_copy_byte_demand().unwrap(), maximum_capacity_bytes: entries.next_allocation_bytes().unwrap(), maximum_release_bytes: 0, maximum_depth: entries.next_reserve_depth_demand().unwrap().max(1) };
            semio_s_fem_test_support::granted(grant, |effect| entries.reserve_one_funded(effect)).result.unwrap();
        }
        entries.push_reserved(*triplet).unwrap();
    }
    entries
}

fn heap_sort_units(length: usize) -> usize {
    let mut cursor = HeapSortCursor::new(length);
    let mut units = 0;
    while cursor.next() != HeapSortWork::Complete {
        cursor.advance(matches!(cursor.next(), HeapSortWork::Compare { .. }).then_some(std::cmp::Ordering::Less)).unwrap();
        units += 1;
    }
    units
}

/// 🪣️ LAW: row bucketing then per-row heap sorting yields the exact CSR of one global `(row, column, sequence)` sort (a standard-library sort is the independent oracle, duplicate sums included bit for bit), in a fraction of the funded turns a global heap sort of every triplet needs.
#[test]
fn row_bucketed_csr_equals_the_global_sort_in_far_fewer_turns() {
    let (n, per_row) = (96usize, 48usize);
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = || { state ^= state << 13; state ^= state >> 7; state ^= state << 17; state };
    let triplets: Vec<SparseTriplet> = (0..n * per_row).map(|sequence| {
        let row = (next() % n as u64) as u32;
        let col = (next() % 24) as u32 + row.saturating_sub(12).min(n as u32 - 24);
        SparseTriplet { sequence: sequence as u64, row, col, value: (next() % 2_000) as f64 / 7.0 - 100.0 }
    }).collect();
    let mut oracle = triplets.clone();
    oracle.sort_by_key(|triplet| (triplet.row, triplet.col, triplet.sequence));
    let mut expected: Vec<(u32, u32, f64)> = Vec::new();
    for triplet in &oracle {
        match expected.last_mut() {
            Some(last) if (last.0, last.1) == (triplet.row, triplet.col) => last.2 += triplet.value,
            _ => expected.push((triplet.row, triplet.col, triplet.value)),
        }
    }
    let mut build = CsrTripletBuild::new(n, paged_triplets(&triplets));
    let (mut turns, mut complete) = (0usize, false);
    while !complete {
        turns += 1;
        assert!(turns < 200_000, "bounded completion");
        let demand = build.next_demands().unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes.max(1 << 16), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: 1 << 20, maximum_depth: demand.depth.max(64) };
        complete = build.step_one_funded(grant).unwrap().0;
    }
    let demand = build.take_demands().expect("matrix output demand");
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
    let (matrix, _) = build.take_complete(grant).expect("funded matrix output");
    let mut actual = Vec::new();
    for row in 0..n {
        for offset in matrix.indptr(row).unwrap() as usize..matrix.indptr(row + 1).unwrap() as usize {
            actual.push((row as u32, matrix.index(offset).unwrap(), matrix.value(offset).unwrap()));
        }
    }
    assert_eq!(actual.len(), expected.len());
    for (got, want) in actual.iter().zip(&expected) {
        assert_eq!((got.0, got.1), (want.0, want.1));
        assert_eq!(got.2.to_bits(), want.2.to_bits(), "duplicate sums keep the assembly sequence order");
    }
    let global = heap_sort_units(triplets.len());
    let sort_turns = global.div_ceil(256);
    eprintln!("CSR-LAW turns {turns} global-heap-sort-turns {sort_turns} triplets {}", triplets.len());
    assert!(turns * 5 <= sort_turns * 4, "{turns} turns of the whole build against {sort_turns} turns of a global heap sort alone");
}
