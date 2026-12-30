//! 🧪️ The pages carry every byte in order, respect the queue's bound and return what was not handed over.

use super::*;
use super::harness::{STOCK, TURN};
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, OriginalTurnPrimary};

#[test]
fn a_text_becomes_exactly_its_pages_or_names_why_not() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("cases");
    for case in cases.as_array().expect("cases") {
        let (id, number) = (&case["id"], |key: &str| case[key].as_u64().map(|value| value as usize));
        let text: Vec<u8> = (0..number("size").expect("size")).map(|index| (index % 251) as u8).collect();
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(16757), Generation(1), STOCK, || Some(1), u64::MAX, 1 << 25);
        let mut pages = DownloadPages::new("text.txt", "text/plain");
        let mut queue = None;
        assert!(caller.turn(STOCK, |cx| ArtifactOutputChunks::original_birth_admit(number("maximum").expect("maximum"), &mut queue, cx)).expect("queue"));
        assert!(!caller.turn(semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: 0, ..TURN }, |cx| pages.receive(&mut queue, cx)).expect("unfunded queue"));
        assert!(queue.is_some(), "{id}");
        assert!(caller.turn(TURN, |cx| pages.receive(&mut queue, cx)).expect("received queue"));
        let mut result = None;
        for turn in 0..1000 {
            if number("stopAfterTurns") == Some(turn) { result = Some("stopped".to_owned()); break; }
            let step = caller.turn(TURN, |cx| Ok(if pages.is_sealed() { pages.publish(cx) } else { pages.write_text(&text, cx).map(|()| None) })).expect("funded turn");
            match step {
                Ok(None) => {}
                Ok(Some(download)) => {
                    assert_eq!((download.filename.as_str(), download.mime_type.as_str()), ("text.txt", "text/plain"));
                    let mut written = Vec::new();
                    while let Some(page) = download.chunks.take_chunk().expect("page") { written.push(page); }
                    assert_eq!(Some(written.len()), number("pages"), "{id}");
                    assert!(written.concat() == text, "{id}");
                    result = Some("download".to_owned());
                }
                Err(failure) => {
                    let OriginalTurnPrimary::Fault(fault) = failure.primary else { panic!("{id}: a refusal carries a code") };
                    result = Some(fault.code.0.clone());
                }
            }
            if result.is_some() { break; }
        }
        assert_eq!(result.as_deref(), Some(case["result"].as_str().unwrap_or("download")), "{id}");
        assert_eq!(pages.is_complete(), case["pages"].is_u64(), "{id}");
        for _ in 0..1000 {
            if pages.terminal_is_empty() { break; }
            caller.retirement_turn(STOCK, |cx| pages.close_step(cx).map(|_| ())).expect("funded close");
        }
        assert!(pages.terminal_is_empty(), "{id}");
        drop(pages);
        caller.retire(STOCK);
    }
}
