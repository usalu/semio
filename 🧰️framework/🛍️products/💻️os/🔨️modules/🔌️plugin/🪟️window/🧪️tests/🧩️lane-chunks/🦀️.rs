//! 🧩️ Lane chunk laws: the carrier cuts the shared payloads as the neutral cases say, and one edit at 2,000 nodes changes only the chunks it touched.

use super::{content_chunk_slices, content_chunks, TEXT_LEAF_BYTES};
use std::collections::BTreeSet;

fn laws() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("laws")
}

fn number(value: &serde_json::Value) -> usize {
    value.as_u64().expect("number") as usize
}

#[test]
fn content_chunks_cut_every_case_as_pinned() {
    for case in laws()["cases"].as_array().expect("cases") {
        let payload = case["payload"].as_str().expect("payload");
        let chunks = content_chunks(payload, number(&case["capacity"]));
        assert_eq!(chunks.iter().map(|(_, text)| *text).collect::<String>(), payload, "{}", case["name"]);
        assert_eq!(content_chunk_slices(payload, number(&case["capacity"])), chunks.iter().map(|(_, text)| *text).collect::<Vec<_>>(), "{}", case["name"]);
        assert_eq!(chunks.iter().map(|(key, _)| key.as_str()).collect::<Vec<_>>(), case["keys"].as_array().expect("keys").iter().filter_map(serde_json::Value::as_str).collect::<Vec<_>>(), "{}", case["name"]);
    }
}

#[test]
fn content_chunks_advance_across_scalars_wider_than_the_target() {
    for case in laws()["smallCapacities"].as_array().expect("small capacities") {
        let payload = case["payload"].as_str().expect("payload");
        let capacity = number(&case["capacity"]);
        let expected = case["parts"].as_array().expect("parts").iter().map(|part| part.as_str().expect("part")).collect::<Vec<_>>();
        assert_eq!(content_chunk_slices(payload, capacity), expected, "{}", case["name"]);
        assert_eq!(content_chunks(payload, capacity).iter().map(|(_, part)| *part).collect::<Vec<_>>(), expected, "{}", case["name"]);
    }
}

#[test]
fn one_edit_at_two_thousand_nodes_resends_only_its_chunks() {
    let laws = laws();
    assert_eq!(number(&laws["capacity"]), TEXT_LEAF_BYTES);
    let nodes = |changed: Option<usize>| {
        let rows: Vec<String> = (0..number(&laws["nodes"])).map(|at| format!(r#"{{"id":"n{at}","label":"Node {at}","value":{}}}"#, if changed == Some(at) { number(&laws["edit"]["value"]) } else { 0 })).collect();
        format!("[{}]", rows.join(","))
    };
    let (before, after) = (nodes(None), nodes(Some(number(&laws["edit"]["node"]))));
    let held: BTreeSet<String> = content_chunks(&before, TEXT_LEAF_BYTES).into_iter().map(|(key, _)| key).collect();
    let fresh: Vec<&str> = content_chunks(&after, TEXT_LEAF_BYTES).into_iter().filter(|(key, _)| !held.contains(key)).map(|(_, text)| text).collect();
    let expect = &laws["expect"]["nodes"];
    assert_eq!((before.len(), held.len()), (number(&expect["total"]), number(&expect["chunks"])));
    assert_eq!((fresh.len(), fresh.iter().map(|text| text.len()).sum::<usize>()), (number(&expect["resent"]["chunks"]), number(&expect["resent"]["bytes"])));
}
