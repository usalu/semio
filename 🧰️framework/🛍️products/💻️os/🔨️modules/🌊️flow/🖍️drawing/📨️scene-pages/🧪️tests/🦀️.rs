//! 🧪️ Pages of the owner's store reassemble into the owner's scene in the reader's cache, which outlives the handle.

use super::*;
use crate::*;

fn read_all(handle: &str) -> usize {
    assert!(begin_drawing_scene_read(handle));
    let (mut from, mut pages) = (0, 0);
    loop {
        let page = drawing_scene_page(handle, from).expect("owned drawing");
        assert!(page.page.len() <= DRAWING_SCENE_PAGE_BYTES);
        pages += 1;
        match accept_drawing_scene_page(&page) {
            Some(next) => from = next,
            None => return pages,
        }
    }
}

#[test]
fn a_scene_crosses_in_pages_and_stays_after_the_owner_drops_it() {
    let points: Vec<[f64; 2]> = (0..4000).map(|index| [f64::from(index), f64::from(index % 7)]).collect();
    let handle = with_drawing_kernel(|store| store.polygon(&points).map_err(|error| neural_engine::EvalError::InvalidInput(error.to_string()))).expect("polygon").0;
    let owner: serde_json::Value = serde_json::from_str(&render_scene_json(&handle)).expect("owner scene");
    assert!(read_all(&handle) > 1, "the fixture spans several pages");
    dispose_drawing(&handle);
    let reader: serde_json::Value = serde_json::from_str(&drawing_scene_json(&handle).expect("complete read")).expect("reader scene");
    assert_eq!(reader["nodes"], owner["nodes"]);
    assert!(!begin_drawing_scene_read(&handle), "an unchanged drawing is never asked for again");
}

fn page_value(handle: &str, pages: &[String], index: usize) -> semio_framework_value::DslValue {
    use semio_framework_value::DslValue;
    let number = |number: usize| semio_framework_value::ToValue::to_value(&(number as u64));
    DslValue::object([
        ("handle".to_string(), DslValue::String(handle.into())),
        ("from".to_string(), number(pages[..index].iter().map(String::len).sum())),
        ("total".to_string(), number(pages.iter().map(String::len).sum())),
        ("omitted".to_string(), number(0)),
        ("page".to_string(), DslValue::String(pages[index].clone())),
    ])
}

/// The flow play app's path: the drawing is named by the answer's own `output`.
#[test]
fn dropped_doubled_and_late_replies_never_leave_a_drawing_reading() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📨️replies.json")).expect("shared replies");
    assert_eq!(fixture["retries"].as_u64(), Some(u64::from(DRAWING_SCENE_PAGE_RETRIES)));
    assert_eq!(fixture["deadlineMs"].as_u64(), Some(DRAWING_SCENE_PAGE_DEADLINE_MS));
    let pages: Vec<String> = fixture["pages"].as_array().unwrap().iter().map(|page| page.as_str().unwrap().to_string()).collect();
    for (number, case) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let name = case["name"].as_str().unwrap();
        let handle = format!("{:064x}", 0xfeed_0000_u64 + number as u64);
        let mut eval = format!(r#"{{"node":{{"out":{{"$schema":"draw.drawing","handle":"{handle}"}}}}}}"#);
        let page_of = |from: usize| (0..pages.len()).find(|index| pages[..*index].iter().map(String::len).sum::<usize>() == from).expect("page boundary");
        let ask = |from: usize| {
            let overdue = drawing_scene_deadline(&drawing_scene_request_json("window", "kind", &handle, from)).expect("deadline");
            (page_of(from), overdue.get("output").cloned().expect("overdue request"))
        };
        assert!(begin_drawing_scene_read(&handle));
        await_drawing_export(&handle, "svg");
        let mut requests = vec![ask(0)];
        let mut exports = 0;
        for step in case["steps"].as_array().unwrap() {
            let output = if let Some(index) = step["answer"].as_u64() {
                Some(page_value(&handle, &pages, requests[index as usize].0))
            } else if let Some(index) = step["expire"].as_u64() {
                Some(requests[index as usize].1.clone())
            } else {
                eval = "{}".into();
                None
            };
            if let Some(output) = output {
                assert_eq!(drawing_scene_answer_of(&output).as_deref(), Some(handle.as_str()), "{name}");
                if let Some((_, from)) = answer_drawing_scene_read(&handle, &output, None, &eval) {
                    requests.push(ask(from));
                }
                exports += take_drawing_exports(&handle, &eval).len();
            }
        }
        assert_eq!(requests.iter().map(|request| request.0 as u64).collect::<Vec<_>>(), case["asked"].as_array().unwrap().iter().map(|page| page.as_u64().unwrap()).collect::<Vec<_>>(), "{name}");
        let state = match drawing_scene_read(&handle) {
            None => "forgotten",
            Some(read) if read.complete() => "complete",
            Some(read) => {
                assert_eq!(read.error.as_deref(), Some(DRAWING_SCENE_NO_ANSWER), "{name}");
                "refused"
            }
        };
        assert_eq!(Some(state), case["state"].as_str(), "{name}");
        assert_eq!(exports as u64, case["exports"].as_u64().unwrap(), "{name}");
    }
}

#[test]
fn a_page_that_continues_nothing_is_dropped_and_an_unknown_handle_is_refused() {
    let handle = "0".repeat(64);
    assert!(drawing_scene_page(&handle, 0).is_err());
    let stale = DrawingScenePage { handle: "1".repeat(64), from: 7, total: 20, omitted: 0, page: "x".into() };
    assert_eq!(accept_drawing_scene_page(&stale), None);
    assert!(drawing_scene_read(&stale.handle).is_some_and(|read| read.text.is_empty()));
    refuse_drawing_scene(&handle, "gone");
    assert!(drawing_scene_read(&handle).is_some_and(|read| read.settled() && !read.complete()));
}
