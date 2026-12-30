from pathlib import Path
import json
import shutil
import subprocess
import tempfile

ticket = Path(__file__).parent
fixture = json.loads((ticket / "native-find-focus.json").read_text())
engine = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧩️retained-ui-engine/♿️accessibility-dispatch-and-focus/🦀️.rs").read_text()
start = engine.index("pub fn retained_focus_yields_tool_find")
body = engine[start:engine.index("/// 🖼️ The window-local rect", start)]
harness = r"""
use std::cell::RefCell;
pub type NodeId = usize;
mod ui_contract { pub enum Component { TableRow(()), Other } }
struct Record { component: ui_contract::Component }
struct Tree { node: Node, row: Record }
impl Tree {
    fn node(&self, id: NodeId) -> Option<&Node> { (id == 0).then_some(&self.node) }
    fn document(&self) -> Option<&Self> { Some(self) }
    fn document_id(&self, id: NodeId) -> Option<NodeId> { Some(id) }
    fn record(&self, id: NodeId) -> Option<&Record> { (id == 1).then_some(&self.row) }
}
struct Engine(Option<Tree>);
impl Engine { fn tree(&self, _: &str) -> Option<&Tree> { self.0.as_ref() } }
thread_local! { static UI_ENGINE: RefCell<Engine> = const { RefCell::new(Engine(None)) }; }
struct Input { input_kind: String }
enum UiNode { Input(Input), NumberStepper(()), Select(()), IconSelect(()), Other }
struct Edit { composition: Option<String>, text: String }
struct State { edit: Option<Edit>, submitted_edit: bool }
struct Node { spec: (UiNode,), state: State, parent: Option<NodeId> }
mod semio_ui_wgpu_events {
    pub fn editable_value(_: &super::UiNode) -> Option<String> { Some("published".into()) }
}
fn check(name: &str, kind: &str, cell: bool, query: bool, dirty: bool, composing: bool, submitted_edit: bool, expected: bool) {
    UI_ENGINE.with(|engine| {
        let kind_node = match kind {
            "text" => UiNode::Input(Input { input_kind: "text".into() }),
            "number" => UiNode::NumberStepper(()),
            "select" => UiNode::Select(()),
            _ => UiNode::Other,
        };
        let row = Record { component: if cell { ui_contract::Component::TableRow(()) } else { ui_contract::Component::Other } };
        let edit = Edit { composition: composing.then(|| "draft".into()), text: (if dirty { "edited" } else { "published" }).into() };
        let node = Node { spec: (kind_node,), state: State { edit: Some(edit), submitted_edit }, parent: Some(1) };
        *engine.borrow_mut() = Engine((kind != "missing").then_some(Tree { node, row }));
    });
    assert_eq!(retained_focus_yields_tool_find("fixture", 0, query), expected, "{name}");
}
"""
rust = shutil.which("rustc") or Path.home() / ".cargo/bin/rustc"
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    folder = Path(scratch)
    file = folder / "focus.rs"
    binary = folder / "focus"
    checks = "\n".join(f"check({', '.join(json.dumps(value) for value in line)});" for line in fixture)
    file.write_text(harness + body + "\nfn main() {\n" + checks + "\n}")
    subprocess.run([rust, "--edition=2024", "-A", "dead_code", "-o", binary, file], check=True)
    subprocess.run([binary], check=True)
print(f"{len(fixture)} native retained Find policy cases passed")
