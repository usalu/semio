extern crate self as semio_framework_pack_json;
extern crate self as semio_plugin;
use std::collections::BTreeMap;
pub type Object = BTreeMap<String, Value>;
#[derive(Clone, Debug, PartialEq)]
pub enum Value { Null, Object(Object), Array(Vec<Value>), String(String), Bool(bool), Number(f64) }
impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> { match self { Self::Object(object) => object.get(key), _ => None } }
    pub fn as_str(&self) -> Option<&str> { match self { Self::String(value) => Some(value), _ => None } }
    pub fn as_array(&self) -> Option<&Vec<Value>> { match self { Self::Array(value) => Some(value), _ => None } }
    pub fn as_f64(&self) -> Option<f64> { match self { Self::Number(value) => Some(*value), _ => None } }
}
impl From<&str> for Value { fn from(value: &str) -> Self { Self::String(value.into()) } }
impl From<String> for Value { fn from(value: String) -> Self { Self::String(value) } }
impl From<bool> for Value { fn from(value: bool) -> Self { Self::Bool(value) } }
impl From<f64> for Value { fn from(value: f64) -> Self { Self::Number(value) } }
#[derive(Clone, Copy)] pub enum Locale { En, De }
pub fn surface_name(locale: Locale, en: &'static str, de: &'static str) -> &'static str { match locale { Locale::En => en, Locale::De => de } }
pub fn flow_graph_node_target_id(id: &str) -> String { format!("flow-play-document.widget.{id}") }
pub const FLOW_INTERACTION_GRAPH: &str = "graph";
pub const FLOW_PREVIEW_NODE_GRANULARITY: &str = "node";
#[path = "../../../../../../../✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🌳️outline/🦀️.rs"]
mod outline;
fn main() {
    let names = (0..240).map(|i| (format!("node{i}"), format!("Node {i}"))).collect::<Vec<_>>();
    let layers = names.iter().map(|(id, _)| Value::Object([("pickId".into(), flow_graph_node_target_id(id).into())].into_iter().collect())).collect::<Vec<_>>();
    for (selected, page, expected) in [(vec![], None, 0), (vec!["node180".to_string()], None, 130), (vec![], Some(("", 50)), 50), (vec![], Some(("", 999)), 140), (vec!["node180".to_string()], Some(("other", 50)), 130)] {
        let value = outline::preview_outline(&layers, &names, &selected, page, Locale::En).unwrap();
        let targets = layers.iter().filter_map(|layer| layer.get("pickId").and_then(Value::as_str));
        assert_eq!(outline::preview_outline_targets(targets, &names, &selected, page, Locale::En), Some(value.clone()));
        assert_eq!(value.get("offset").and_then(Value::as_f64), Some(expected as f64));
        assert_eq!(value.get("rows").unwrap().as_array().unwrap().len(), 100);
        assert_eq!(value.get("page").unwrap().get("action").and_then(Value::as_str), Some("setPreviewOutlinePage"));
    }
    let alpha = flow_graph_node_target_id("node0");
    let beta = flow_graph_node_target_id("node1");
    let world = outline::preview_outline_targets([alpha.as_str(), alpha.as_str(), beta.as_str(), "unregistered"].into_iter(), &names, &[], None, Locale::De).unwrap();
    assert_eq!(world.get("rows").unwrap().as_array().unwrap().len(), 2);
}
