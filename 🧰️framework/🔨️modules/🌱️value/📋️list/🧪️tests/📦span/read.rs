//! 📖 A paid span borrows the occupied part of exactly one original page.
use super::*;

#[test]
fn original_byte_span_respects_leaf_boundaries_and_path_work() {
    let law: serde_json::Value = serde_json::from_str(include_str!("read.json")).unwrap();
    let mut list = PagedList::<u8, 64>::with_page_items(law["pageItems"].as_u64().unwrap() as usize);
    for value in law["values"].as_array().unwrap() {
        list.try_push(value.as_u64().unwrap() as u8).unwrap();
    }
    for case in law["cases"].as_array().unwrap() {
        let index = case["index"].as_u64().unwrap() as usize;
        let maximum = case["maximum"].as_u64().unwrap() as usize;
        let expected = case["expected"].as_array().unwrap().iter()
            .map(|value| value.as_u64().unwrap() as u8).collect::<Vec<_>>();
        let quote = list.byte_span_source_work_demand(index, maximum).unwrap();
        let turn = list.byte_span_source_step(index, maximum, quote);
        assert_eq!(turn.work, u128::from(quote));
        let span = turn.result.unwrap();
        assert_eq!(span.unwrap_or_default(), expected.as_slice());
        if let Some(span) = span {
            assert_eq!(span.as_ptr(), list.get(index).unwrap() as *const u8);
            let short = list.byte_span_source_step(index, maximum, quote - 1);
            assert!(short.result.unwrap().is_none());
            assert_eq!(short.work, 0);
        } else {
            assert_eq!(quote, 0);
        }
    }
    assert!(list.byte_span_source_work_demand(list.len() + 1, 1).is_err());
    let refused = list.byte_span_source_step(list.len() + 1, 1, u64::MAX);
    assert!(refused.result.is_err());
    assert_eq!(refused.work, 0);
}
