use super::*;
use semio_framework_test_fixtures::fixture_text;
use std::collections::HashMap;

fn build(ids: &[String], seed: u32) -> IdIndex {
    let mut index = IdIndex::new(seed);
    for (at, id) in ids.iter().enumerate() {
        while index.advance(usize::MAX) != IdStep::Ready {}
        assert!(index.insert(id, at));
    }
    index
}

#[test]
fn lookups_match_the_shared_cases() {
    let rows: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🎬️scene/🗂️id-index/🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let ids: Vec<String> = serde_json::from_value(row["ids"].clone()).unwrap();
        for index in [0, 1, 0x9e37_79b9].map(|seed| build(&ids, seed)) {
        for query in row["queries"].as_array().unwrap() {
            let from = query["from"].as_u64().unwrap_or(0) as usize;
            let found = index.find(query["key"].as_str().unwrap(), |at| ids[at].as_str(), |at| at >= from);
            assert_eq!(found, query["first"].as_u64().map(|at| at as usize), "{}", row["name"]);
        }
        }
    }
}

#[test]
fn an_index_of_50000_ids_agrees_with_a_map_while_it_grows_and_frees_everything() {
    let ids: Vec<String> = (0..50_000).map(|at| format!("layer-{}", if at % 101 == 100 { at - 100 } else { at })).collect();
    let (mut index, mut map) = (IdIndex::new(0x5eed), HashMap::<&str, usize>::new());
    for (at, id) in ids.iter().enumerate() {
        loop {
            match index.advance(usize::MAX) {
                IdStep::Ready => break,
                IdStep::Grew(bytes) => assert!(bytes <= PAGE * 8 + 2048 * size_of::<Box<[u64]>>()),
                _ => {}
            }
            let probe = at / 2;
            assert_eq!(index.find(&ids[probe], |node| ids[node].as_str(), |_| true), map.get(ids[probe].as_str()).copied());
        }
        assert!(index.insert(id, at));
        map.entry(id).or_insert(at);
    }
    for id in &ids {
        assert_eq!(index.find(id, |node| ids[node].as_str(), |_| true), map.get(id.as_str()).copied());
    }
    assert!(index.allocated_bytes() < 2 * 1024 * 1024);
    assert_eq!(index.advance(0), IdStep::Ready);
    while index.release(usize::MAX) != Ok(0) {}
    assert_eq!(index.allocated_bytes(), 0);
}

#[test]
fn a_grant_too_small_changes_nothing_and_names_the_need() {
    let mut index = IdIndex::new(7);
    let IdStep::Needs(bytes) = index.advance(0) else { panic!("an empty index needs its first page") };
    assert_eq!(index.allocated_bytes(), 0);
    assert!(!index.insert("a", 0));
    assert_eq!(index.advance(bytes), IdStep::Grew(bytes));
    assert!(index.insert("a", 0));
}

#[test]
fn ids_crowded_into_one_slot_under_one_seed_spread_under_another() {
    let crowded: Vec<String> = (0..1_000_000).map(|at| format!("layer-{at}")).filter(|id| id_hash(1, id) & 1023 == 0).take(256).collect();
    let spread: std::collections::BTreeSet<u32> = crowded.iter().map(|id| id_hash(2, id) & 1023).collect();
    assert!(spread.len() > 200);
}
