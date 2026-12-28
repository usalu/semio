use super::*;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}

fn revision(value: &serde_json::Value) -> [u8; 32] {
    [value.as_str().unwrap().as_bytes()[1]; 32]
}

fn request_of(value: &serde_json::Value) -> PreviewRequest {
    let text = |field: &str| value[field].as_str().unwrap().to_owned();
    PreviewRequest { operation: text("operation"), join: text("join"), distance: value["distance"].as_f64().unwrap(), ids: value["ids"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect() }
}

fn rings_of(value: &serde_json::Value) -> Vec<Vec<[f64; 2]>> {
    value.as_array().unwrap().iter().map(|ring| ring.as_array().unwrap().iter().map(|point| [point[0].as_f64().unwrap(), point[1].as_f64().unwrap()]).collect()).collect()
}

#[test]
fn preview_lifecycle_follows_the_shared_steps() {
    let fixture = fixture();
    let mut tickets = BTreeMap::new();
    for (index, step) in fixture["steps"].as_array().unwrap().iter().enumerate() {
        let instance = step["instance"].as_u64().unwrap() as u32;
        match step["do"].as_str().unwrap() {
            "begin" => { tickets.insert(step["as"].as_str().unwrap().to_owned(), begin(instance, revision(&step["revision"]), request_of(&step["request"]))); }
            "finish" => assert_eq!(finish(instance, tickets[step["ticket"].as_str().unwrap()], &rings_of(&step["rings"])), step["expect"].as_bool().unwrap(), "{index}"),
            "outlines" => {
                let selection = step["selection"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect::<Vec<_>>();
                assert_eq!(outlines(instance, revision(&step["revision"]), &selection).len() as u64, step["expect"].as_u64().unwrap(), "{index}");
            }
            "request" => assert_eq!(request(instance, revision(&step["revision"])), (!step["expect"].is_null()).then(|| request_of(&step["expect"])), "{index}"),
            "cancel" => assert_eq!(cancel(instance), step["expect"].as_bool().unwrap(), "{index}"),
            other => panic!("unknown step {other}"),
        }
    }
}

#[test]
fn oversized_previews_keep_every_nth_point() {
    let case = &fixture()["decimation"];
    let ring = serde_json::Value::Array(vec![case["ring"].clone()]);
    let segments = outline_segments(&rings_of(&ring), case["limit"].as_u64().unwrap() as usize);
    let points = segments[0].iter().filter_map(|segment| match segment { PathSegment::Move { to } | PathSegment::Line { to } => Some(*to), _ => None }).collect::<Vec<_>>();
    assert_eq!(points, rings_of(&serde_json::Value::Array(vec![case["points"].clone()]))[0]);
}

#[test]
fn point_budget_spans_all_rings() {
    let case = &fixture()["budget"];
    let segments = outline_segments(&rings_of(&case["rings"]), case["limit"].as_u64().unwrap() as usize);
    let points = segments.iter().map(|ring| ring.iter().filter_map(|segment| match segment { PathSegment::Move { to } | PathSegment::Line { to } => Some(*to), _ => None }).collect::<Vec<_>>()).collect::<Vec<_>>();
    assert_eq!(points, rings_of(&case["points"]));
}
