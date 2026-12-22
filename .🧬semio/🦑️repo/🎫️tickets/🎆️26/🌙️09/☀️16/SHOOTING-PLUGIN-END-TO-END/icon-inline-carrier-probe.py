from pathlib import Path
import json

ticket = Path(__file__).parent
root = next(parent for parent in ticket.parents if (parent / "Cargo.toml").exists())
reconcile = next(root.glob("*framework/*modules/*ui/*retained/*tree/*reconcile/*record-routing-and-actions/🦀️.rs"))
fixture = next(root.glob("*framework/*modules/*ui/*scene/*tests/*fixtures/*icon-render-lanes/🔣️.json"))
contract = json.loads(fixture.read_text())
output = ticket / "🗑️generated" / "icon-inline-carrier"
output.mkdir(parents=True, exist_ok=True)
source = reconcile.read_text()
start = source.index("fn lane_payload(")
end = source.index("/// 🪪️ Addresses one mounted component", start)
functions = source[start:end]
head = r'''type UiNodeId = usize;
const UI_DOCUMENT_NODES: usize = 128;
struct UiNodeRecord { key: String, children: Vec<UiNodeId>, component: ui_contract::Component }
struct UiDocumentTree { nodes: Vec<UiNodeRecord> }
impl UiDocumentTree { fn record(&self, id: UiNodeId) -> Option<&UiNodeRecord> { self.nodes.get(id) } }
mod ui_contract {
    pub struct Text(pub String);
    impl Text { pub fn packed_payload(&self) -> String { self.0.clone() } }
    pub enum Component { Text(Text), Container }
    pub mod window_resource {
        pub struct WindowResourcePage;
        impl WindowResourcePage { pub fn parse(_: &str) -> Option<Self> { None } }
    }
}
mod ui_scene {
    pub struct SceneLaneRef { pub lane: String, pub bytes: u32 }
    pub trait SceneDoc {
        fn overlay_lane(_: &str) -> bool { false }
        fn merge_carrier(&mut self, _: &str, _: &str) -> bool { false }
        fn merge_lane(&mut self, key: &str, payload: String) -> bool;
    }
}
'''
test = r'''
struct Icon { request: String }
impl ui_scene::SceneDoc for Icon {
    fn merge_lane(&mut self, key: &str, payload: String) -> bool {
        if key != "framework.scene.icon-render.request" { return false; }
        self.request = payload; true
    }
}
#[test]
fn inline_carrier_reassembles_and_rejects_truncation() {
    let request = format!("{{\"assetUrl\":\"data:model/gltf-binary;base64,{}\",\"format\":\"svg\"}}", "QUJD".repeat(REPEAT));
    assert!(request.len() > 128 * 1024);
    let mut nodes = vec![UiNodeRecord { key: "surface".into(), children: vec![1], component: ui_contract::Component::Container }, UiNodeRecord { key: "framework.scene.icon-render.request".into(), children: Vec::new(), component: ui_contract::Component::Container }];
    for (index, chunk) in request.as_bytes().chunks(16_797).enumerate() {
        nodes[1].children.push(index + 2);
        nodes.push(UiNodeRecord { key: format!("c{index}"), children: Vec::new(), component: ui_contract::Component::Text(ui_contract::Text(std::str::from_utf8(chunk).unwrap().to_owned())) });
    }
    assert!(nodes.len() <= UI_DOCUMENT_NODES);
    let mut doc = UiDocumentTree { nodes };
    let refs = [ui_scene::SceneLaneRef { lane: "request".into(), bytes: request.len() as u32 }];
    let mut icon = Icon { request: String::new() };
    merge_scene_lanes(&doc, &doc.nodes[0], &mut icon, &refs, |key| (key == "framework.scene.icon-render.request").then_some("request"));
    assert_eq!(icon.request, request);
    doc.nodes[1].children.pop();
    icon.request.clear();
    merge_scene_lanes(&doc, &doc.nodes[0], &mut icon, &refs, |key| (key == "framework.scene.icon-render.request").then_some("request"));
    assert!(icon.request.is_empty());
}
'''.replace("REPEAT", str(contract["repeat"]))
(output / "probe.rs").write_text(head + "\nmod production { use super::*;\n" + functions + "\n}\nuse production::merge_scene_lanes;\n" + test)
print(output.relative_to(root))
