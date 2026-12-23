use super::*;
use semio_framework_test_fixtures::fixture_text;

fn bytes(amount: &serde_json::Value) -> usize {
    let of = |key: &str| amount[key].as_u64().unwrap_or(0) as usize;
    of("pages") * PAGE * size_of::<u64>() + of("entries") * size_of::<Box<[u64]>>() - of("less")
}

#[test]
fn growth_and_release_match_the_shared_accounting_cases() {
    let rows: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🎬️scene/🧱️paged-nodes/🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let mut table = PagedNodes::<u64>::new();
        for step in row["steps"].as_array().unwrap() {
            let grant = bytes(&step["grant"]);
            let result = if step["op"] == "grow" { table.grow(grant) } else { table.release(grant) };
            let expected = if step["done"].is_object() { Ok(bytes(&step["done"])) } else { Err(bytes(&step["needed"])) };
            assert_eq!(result, expected, "{}", row["name"]);
        }
        assert_eq!(table.allocated_bytes(), bytes(&row["allocated"]), "{}", row["name"]);
        assert_eq!(table.capacity(), row["capacity"].as_u64().unwrap() as usize, "{}", row["name"]);
    }
}

#[test]
fn a_table_and_a_bit_set_agree_with_std_collections_for_50000_nodes() {
    let (mut table, mut bits, mut set) = (PagedNodes::<u32>::new(), PagedBits::new(), std::collections::BTreeSet::new());
    for at in 0..50_000_u32 {
        if let Err(value) = table.push(at) {
            table.grow(usize::MAX).unwrap();
            table.push(value).unwrap();
        }
    }
    while bits.capacity() < 50_000 {
        bits.grow(usize::MAX).unwrap();
    }
    for step in 0..20_000_usize {
        let at = step * 7919 % 50_000;
        if step % 3 == 0 {
            bits.remove(at);
            set.remove(&at);
        } else {
            assert!(bits.insert(at));
            set.insert(at);
        }
    }
    assert_eq!(table.len(), 50_000);
    assert!((0..50_000).all(|at| table.get(at) == Some(&(at as u32)) && bits.contains(at) == set.contains(&at)));
    assert!(!bits.insert(bits.capacity()) && table.get(50_000).is_none());
}
