//! 📨️ The reader path of editor, viewer and exports: page requests and their deadlines answered through
//! `flowEvalResolve`, with the dropped, doubled and late replies of the shared cases.

use super::*;
use semio_framework_value::DslValue;

const REPLIES: &str = include_str!("../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/📨️scene-pages/🧫️fixtures/📨️replies.json");

fn resolve(args: &DslValue) -> FlowEvalResolve {
    let mut args = args.clone();
    let payload = FlowEvalResolve::from_original_reply(&mut args, &mut None);
    assert!(payload.input_valid && is_scene_reply(&payload));
    payload
}

fn page_reply(invocation: &ExtensionInvocation, pages: &[String]) -> (usize, DslValue) {
    let request = semio_framework_pack_json::from_json_str::<DslValue>(&invocation.request_json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("page request");
    let from = request.get("from").and_then(DslValue::as_u64).expect("first byte") as usize;
    let index = (0..pages.len()).find(|index| pages[..*index].iter().map(String::len).sum::<usize>() == from).expect("page boundary");
    let number = |number: usize| semio_framework_value::ToValue::to_value(&(number as u64));
    let page = DslValue::object([
        ("handle".to_string(), request.get("drawScene").cloned().expect("drawing")),
        ("from".to_string(), number(from)),
        ("total".to_string(), number(pages.iter().map(String::len).sum())),
        ("omitted".to_string(), number(0)),
        ("page".to_string(), DslValue::String(pages[index].clone())),
    ]);
    let DslValue::Object(mut fields) = request else { panic!("page request object") };
    fields.push(("output".to_string(), page));
    (index, DslValue::Object(fields))
}

#[test]
fn every_reply_case_ends_without_a_drawing_left_reading() {
    let fixture: serde_json::Value = serde_json::from_str(REPLIES).expect("shared replies");
    let pages: Vec<String> = fixture["pages"].as_array().unwrap().iter().map(|page| page.as_str().unwrap().to_string()).collect();
    for (number, case) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let name = case["name"].as_str().unwrap();
        let handle = format!("{:064x}", 0xbeef_0000_u64 + number as u64);
        let mut eval = format!(r#"{{"node":{{"out":{{"$schema":"draw.drawing","handle":"{handle}"}}}}}}"#);
        let ask = |invocation: ExtensionInvocation| {
            let deadlines = scene_read_deadlines(std::slice::from_ref(&invocation));
            let [Effect::DispatchAction { action, args: Some(args), delay_ms, .. }] = deadlines.as_slice() else { panic!("one deadline per page request") };
            assert_eq!((action.as_str(), *delay_ms), ("flowEvalResolve", semio_os_flow::DRAWING_SCENE_PAGE_DEADLINE_MS));
            let (page, reply) = page_reply(&invocation, &pages);
            (page, reply, args.clone())
        };
        assert!(semio_os_flow::begin_drawing_scene_read(&handle));
        semio_os_flow::await_drawing_export(&handle, "svg");
        let mut requests = vec![ask(scene_read_invocation("window", "kind", &handle, 0))];
        let mut exports = 0;
        for step in case["steps"].as_array().unwrap() {
            let args = if let Some(index) = step["answer"].as_u64() {
                &requests[index as usize].1
            } else if let Some(index) = step["expire"].as_u64() {
                &requests[index as usize].2
            } else {
                eval = "{}".into();
                continue;
            };
            let turn = resolve_scene_read(&resolve(args), &eval);
            exports += turn.exports.len();
            requests.extend(turn.invocation.map(&ask));
        }
        assert_eq!(requests.iter().map(|request| request.0 as u64).collect::<Vec<_>>(), case["asked"].as_array().unwrap().iter().map(|page| page.as_u64().unwrap()).collect::<Vec<_>>(), "{name}");
        let read = semio_os_flow::drawing_scene_read(&handle);
        let state = read.as_ref().map_or("forgotten", |read| if read.complete() { "complete" } else if read.error.is_some() { "refused" } else { "reading" });
        assert_eq!(Some(state), case["state"].as_str(), "{name}");
        assert_eq!(exports as u64, case["exports"].as_u64().unwrap(), "{name}");
    }
}
