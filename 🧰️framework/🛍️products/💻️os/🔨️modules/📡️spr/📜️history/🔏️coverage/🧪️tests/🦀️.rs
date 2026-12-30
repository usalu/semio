//! 🧪️ Persisted identity facts used to design archive coverage evidence.
use super::*;

#[semio_framework_async_macros::async_test]
async fn encoded_history_preserves_identity_payload_and_scope() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let mut log = HistoryLog { doc_id: "d".into(), schema: "raster".into(), ..Default::default() };
    log.edits.push(HistoryEdit {
        id: "edit".into(), actor: None, started_at: "0".into(), finished_at: None, verb: None, line: None,
        ops: std::iter::once(OpPayload { text: None, binary: Some(vec![4]) }).collect(), inverse: Default::default(),
        meta: Some(std::iter::once(HistoryOpMeta { op_id: Some("a".into()), ..Default::default() }).collect()), lane: None,
    });
    log.transitions.push(HistoryTransitionRecord { id: "t1".into(), actor: "actor".into(), hlt: (1, 2, 3), dependencies: Vec::new(), observed: None, payload: semio_framework_value::paged::PagedBytes::<{isize::MAX as usize}>::try_from_slice(&[1, 2]).unwrap() });
    let bytes = encode_history(&log, &EncodeOptions::default()).await.unwrap();
    let read = decode_history(&bytes, &DecodeOptions { verification: VerificationLevel::Full, ..Default::default() }).await.unwrap();
    assert_eq!(read.doc_id, "d");
    assert_eq!(read.schema, "raster");
    let edit = read.edits.iter().next().unwrap();
    assert_eq!(edit.meta.as_ref().unwrap().iter().next().unwrap().op_id.as_deref(), Some("a"));
    assert_eq!(edit.ops.iter().next().unwrap().binary.as_deref(), Some(&[4][..]));
    assert_eq!(read.transitions, log.transitions);
    for case in corpus["cases"].as_array().unwrap() {
        let expected = case["expected"].as_str().unwrap();
        let scope = case["document"] == read.doc_id && case["schema"] == read.schema;
        let kind = case["kind"].as_str().unwrap();
        let payload = case["payload"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as u8).collect::<Vec<_>>();
        let outcome = if !scope { "refused" } else if kind == "operation" { "unsupported" } else if read.transitions.iter().any(|t| t.id == case["id"].as_str().unwrap() && t.payload.to_vec_owner() == payload) { "match" } else { "absent" };
        assert_eq!(outcome, expected, "{}", case["name"]);
    }
}
