//! 🔬 Runs native catalogue and exact project projection over the shared neutral graph.

use projection::{project, Query, QueryError};
use semio_framework_schema_validator::JsonValue;
use serde_json::{json, Value};

#[path = __CATALOGUE__]
mod catalogue;
#[path = __PROJECTION__]
mod projection;

fn main() {
    let fixture: Value = serde_json::from_str(include_str!(__FIXTURE__)).unwrap();
    let graph = fixture["graph"].to_string();
    let name = fixture["project"].as_str().unwrap();
    let fragment = "a".repeat(64);
    let owners: serde_json::Map<String, Value> = fixture["graph"]["projects"].as_object().unwrap().iter().map(|(name, project)| {
        let targets: Vec<_> = project["targets"].as_object().unwrap().keys().collect();
        (name.clone(), json!({"kind":"project","targets":targets,"fragment":fragment,"root":project["root"]}))
    }).collect();
    let raw = json!({"owners":owners,"catalogueUnavailable":[]}).to_string();
    use semio_framework_schema_validator::{parse_bounded_buffer, JsonBufferBounds};
    let manifest = parse_bounded_buffer(&raw, JsonBufferBounds::for_bytes(raw.len()), &|| false).unwrap();
    let names = |subject| catalogue::project(&manifest, subject, None, &|| false).unwrap()["names"].clone();
    let frame = |fragment: &str| format!("{}\n", json!({"kind":"member","name":name,"fragment":fragment,
        "project":fixture["graph"]["projects"][name]}));
    let render = |fragment: &str, stop: &dyn Fn()->bool| {
        projection::assembly::project_frame::render(frame(fragment).as_bytes(), &manifest, name, 64*1024, stop)
    };
    let record: Value = serde_json::from_str(&render(&fragment, &|| false).expect("complete project frame")).unwrap();
    let wrong_fragment = render(&"b".repeat(64), &|| false)==Err(2);
    let cancelled = catalogue::project(&manifest, "targets", None, &|| true)==Err(130);
    let withheld = fixture["withheld"].as_str().unwrap();
    let unknown = fixture["unknown"].as_str().unwrap();
    let withdrawn = matches!(project(&graph, Query::Project(withheld)).unwrap().result, Err(QueryError::Unavailable(owner)) if owner==withheld);
    let unknown = matches!(project(&graph, Query::Project(unknown)).unwrap().result, Err(QueryError::UnknownProject(owner)) if owner==unknown);
    println!("{}", json!({"projects":names("projects"),"targets":names("targets"),"project":record,
        "withdrawn":withdrawn,"unknown":unknown,"wrongFragment":wrong_fragment,"cancelled":cancelled}));
}
