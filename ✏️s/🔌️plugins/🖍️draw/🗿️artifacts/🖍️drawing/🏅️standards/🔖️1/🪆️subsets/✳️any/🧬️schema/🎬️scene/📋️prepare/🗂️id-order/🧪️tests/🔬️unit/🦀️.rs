use super::*;

/// 🔀️ 1,024 ids in an order unrelated to their text order, every 100th repeated.
fn ids() -> Vec<String> {
    (0..ID_ORDER_CAPACITY).map(|at| format!("layer-{}", if at % 100 == 99 { at - 99 } else { (at * 37) % ID_ORDER_CAPACITY })).collect()
}

fn linear(ids: &[String], key: &str) -> Vec<usize> {
    ids.iter().enumerate().filter(|(_, id)| *id == key).map(|(at, _)| at).collect()
}

#[test]
fn filled_and_grown_orders_agree_with_a_linear_search_over_1024_ids() {
    let ids = ids();
    let id = |at: usize| ids[at].as_str();
    let mut filled = IdOrder::EMPTY;
    filled.fill(ids.len(), id);
    let mut grown = IdOrder::EMPTY;
    for (at, key) in ids.iter().enumerate() {
        match grown.search(key, id) {
            Ok(found) => {
                assert_eq!(Some(&found), linear(&ids[..at], key).first(), "a repeated id is reported");
                let position = grown.ids[..grown.len].partition_point(|&index| (id(usize::from(index)), usize::from(index)) < (key.as_str(), at));
                grown.insert(position, at);
            }
            Err(position) => {
                assert!(linear(&ids[..at], key).is_empty(), "a new id is not reported as present");
                grown.insert(position, at);
            }
        }
    }
    assert_eq!(filled, grown);
    for key in ids.iter().map(String::as_str).chain(["", "layer-", "zzz"]) {
        let expected = linear(&ids, key);
        assert_eq!(filled.matching(key, id).collect::<Vec<_>>(), expected, "{key}");
        assert_eq!(filled.search(key, id).ok(), expected.first().copied(), "{key}");
    }
}

#[test]
fn filtered_and_chunked_asset_ids_keep_the_original_ordinals() {
    #[derive(serde::Deserialize)]
    struct Case {
        chunks: Vec<String>,
        ordinal: Option<usize>,
    }

    #[derive(serde::Deserialize)]
    struct Fixture {
        ids: Vec<String>,
        eligible: Vec<u16>,
        cases: Vec<Case>,
    }

    let fixture: Fixture = serde_json::from_str(include_str!("../🔣️asset-order.json")).unwrap();
    let mut order = IdOrder::EMPTY;
    let id = |index: usize| fixture.ids[index].as_str();
    order.fill_indices(fixture.eligible.into_iter(), id);
    for case in fixture.cases {
        assert_eq!(order.search(&case.chunks.concat(), id).ok(), case.ordinal);
        assert_eq!(
            order.search_by(|index| id(index).bytes().cmp(case.chunks.iter().flat_map(|chunk| chunk.bytes()))).ok(),
            case.ordinal,
        );
    }
}
