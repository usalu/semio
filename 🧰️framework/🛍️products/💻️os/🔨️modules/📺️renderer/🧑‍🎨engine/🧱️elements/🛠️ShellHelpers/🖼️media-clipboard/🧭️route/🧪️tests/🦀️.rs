//! 🧪️ The shared media route against the fixture its TypeScript twin reads.
use super::*;
use serde_json::Value;

fn rows() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("route fixture")
}

fn list(value: &Value) -> &[Value] {
    value.as_array().expect("fixture list")
}

fn ports(rows: &Value) -> Vec<MediaPort> {
    list(&rows["ports"]).iter().map(|port| MediaPort {
        action: port["action"].as_str().unwrap().to_owned(),
        mime_types: list(&port["mimeTypes"]).iter().map(|mime| mime.as_str().unwrap().to_owned()).collect(),
        maximum_bytes: port["maximumBytes"].as_u64().unwrap(),
        maximum_count: port["maximumCount"].as_u64().map(|count| count as u32),
    }).collect()
}

fn bytes(hex: &str) -> Vec<u8> {
    (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap()).collect()
}

fn point(value: &Value) -> [f32; 2] {
    [value[0].as_f64().unwrap() as f32, value[1].as_f64().unwrap() as f32]
}

#[test]
fn every_file_of_the_shared_cases_takes_its_route() {
    let rows = rows();
    for row in list(&rows["files"]) {
        let route = route_media_file(&ports(&rows), row["declaredType"].as_str().unwrap(), row["size"].as_u64().unwrap(), &bytes(row["headHex"].as_str().unwrap()));
        let expected = &row["expected"];
        let mime_type = expected["mimeType"].as_str().unwrap().to_owned();
        let port = expected["port"].as_u64().map(|port| port as usize);
        let wanted = match expected["kind"].as_str().unwrap() {
            "import" => MediaFileRoute::Import { mime_type, port: port.unwrap() },
            "too-large" => MediaFileRoute::TooLarge { mime_type, port: port.unwrap() },
            _ => MediaFileRoute::Unrouted { mime_type },
        };
        assert_eq!(route, wanted, "{}", row["name"]);
    }
}

#[test]
fn several_files_are_sorted_by_the_action_that_takes_them() {
    let rows = rows();
    let ports = ports(&rows);
    for row in list(&rows["drops"]) {
        let routes: Vec<MediaFileRoute> = list(&row["files"]).iter().map(|file| route_media_file(&ports, "", file[2].as_u64().unwrap(), &bytes(file[1].as_str().unwrap()))).collect();
        let (groups, refused, unrouted) = group_media_routes(&ports, &routes);
        let indexes = |value: &Value| list(value).iter().map(|at| at.as_u64().unwrap() as usize).collect::<Vec<_>>();
        let wanted: Vec<MediaGroup> = list(&row["groups"]).iter().map(|group| MediaGroup { port: group["port"].as_u64().unwrap() as usize, files: indexes(&group["files"]) }).collect();
        assert_eq!((groups, refused, unrouted), (wanted, indexes(&row["refused"]), indexes(&row["unrouted"])), "{}", row["name"]);
    }
}

#[test]
fn the_paste_lane_and_point_follow_the_shared_cases() {
    let rows = rows();
    let lane = rows["retainedLane"].as_str();
    for row in list(&rows["paste"]) {
        let ports = if row["ports"].as_bool().unwrap() { ports(&rows) } else { Vec::new() };
        assert_eq!(media_paste_takes_text(&ports, lane.filter(|_| row["retained"].as_bool().unwrap()), row["text"].as_str(), row["files"].as_u64().unwrap() as usize, row["retained"].as_bool().unwrap()), row["takesText"].as_bool().unwrap(), "{}", row["name"]);
    }
    let view = std::array::from_fn(|at| rows["view"][at].as_f64().unwrap() as f32);
    for row in list(&rows["points"]) {
        let pointer = (!row["pointer"].is_null()).then(|| point(&row["pointer"]));
        assert_eq!(paste_client_point(pointer, view), point(&row["expected"]), "{}", row["name"]);
    }
}
