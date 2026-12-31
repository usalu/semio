"""🪟 Verify native hosted form routing and scheduler dispatch against a neutral fixture."""
import json
import sqlite3
import subprocess
import sys
from pathlib import Path

ticket = Path(__file__).parent
stage = Path(sys.argv[1])
dispatch = (stage / "🔀️actions/🎬️shell-actions/🎯️dispatch-action/🪟️layouts/🦀️.rs").read_text()
session = (stage / "🚶️session/🪟️tree-windows/🦀️.rs").read_text()
cases = json.loads((ticket / "native-hosted-form-pages.json").read_text())


def method(text, name):
    """✂️ Copy a function body from the current production source."""
    start = text.index(name)
    start = text.rfind("\n", 0, start) + 1
    end = text.index("\n    }\n", start) + len("\n    }\n")
    return text[start:end]


form = method(dispatch, "fn framework_set_form_page").replace("pub(super) ", "", 1)
owner_helper = method(dispatch, "fn page_window_body") if "fn page_window_body" in dispatch else ""
resource = method(dispatch, "fn framework_set_window_resource_page").replace("pub(super) ", "", 1)
contract = Path(sys.argv[2]).read_text()
resource_contract = contract[contract.index("pub const WINDOW_RESOURCE_PAGE_BYTES"):contract.index("/// 📄️ Identifies")]

rust = r"""
use std::collections::{BTreeMap, BTreeSet};

mod semio_framework_value {
    pub enum DslValue { Text(String), Number(f64) }
    impl DslValue {
        pub fn as_str(&self) -> Option<&str> { if let Self::Text(value) = self { Some(value) } else { None } }
        pub fn as_f64(&self) -> Option<f64> { if let Self::Number(value) = self { Some(*value) } else { None } }
    }
}

mod semio_framework_job {
    pub fn default_now_us() -> Option<u64> { Some(12_000) }
}

mod semio_renderer_wgpu_ui_engine {
    pub mod retained_document_consumer {
        pub fn ui_document_window_accepts_resource_generation(_: &str, generation: u64) -> bool { generation == 17 }
    }
}

struct ActionDescriptor { args: Option<BTreeMap<String, semio_framework_value::DslValue>> }
struct Kind { body_key: String }
struct Session { plugin_id: String, instance_id: u32, app: App }
struct App { window_kinds: Vec<Kind>, panel_tabs: Vec<Tab> }
struct Tab { body_key: Option<String> }
fn flatten_panel_tab_leaves(tabs: &[Tab]) -> Vec<&Tab> { tabs.iter().collect() }
struct Entry { id: String, session: Session, primary: bool }
struct DocumentState { windows: Vec<Entry>, session: Option<Session>, spawned_session: Option<Session> }
struct PluginState { space_mode: bool }
struct PrimaryDock;
impl PrimaryDock {
    fn window_kind_id(&self, id: &str) -> Option<&str> {
        if id == "primary" || id == "collision" { Some("form") } else { None }
    }
}
#[derive(Default)]
struct TreeWindows { pages: BTreeMap<(String, String), u32>, resources: BTreeMap<(String, String, String), u32>, pending: BTreeSet<String> }
impl TreeWindows {
    fn set_form_page(&mut self, body: &str, window: &str, page: u32) {
        let key = (body.to_owned(), window.to_owned());
        if page == 0 { self.pages.remove(&key); } else { self.pages.insert(key, page); }
        self.pending.insert(body.to_owned());
    }
    fn set_window_resource_page(&mut self, body: &str, window: &str, key: &str, page: u32) {
        let address = (body.to_owned(), window.to_owned(), key.to_owned());
        if page == 0 { self.resources.remove(&address); } else { self.resources.insert(address, page); }
    }
    fn in_flight(&self) -> Vec<String> { Vec::new() }
    fn due(&mut self, _: u64) -> BTreeSet<String> { std::mem::take(&mut self.pending) }
    fn settled(&mut self, _: &str) {}
}
struct Dock { dock: PrimaryDock, tree_windows: TreeWindows }
impl Dock {
    fn document_body_key(&self, id: &str, docs: &DocumentState) -> Option<String> {
        docs.windows.iter().find(|row| row.id == id && row.primary).map(|row| row.session.app.window_kinds[0].body_key.clone())
    }
    fn mounted_window<'a>(&self, docs: &'a DocumentState, plugins: &PluginState, id: &str) -> Option<(&'a Session, &'a Kind)> {
        let mut rows = docs.windows.iter().filter(|row| row.id == id && (row.primary || plugins.space_mode));
        let next = rows.next()?;
        rows.next().is_none().then_some((&next.session, &next.session.app.window_kinds[0]))
    }
}
struct ActionsCtx<'a> { docs: &'a DocumentState, plugins: &'a PluginState, dock: &'a mut Dock }
enum UiDirtyScope {
    Partial { window_bodies: Vec<String>, panel_bodies: Vec<String>, utilities: bool, tools: bool, engagements: bool, measures: bool, labels: bool },
}
impl UiDirtyScope {
    fn asks_for_nothing(&self) -> bool { true }
}
struct SettlePump { rendering: Option<()> }
struct Settle { owed_refresh_scope: UiDirtyScope, settle_pump: SettlePump, bodies: Vec<String> }
impl Settle {
    fn owe_refresh(&mut self, scope: UiDirtyScope) { let UiDirtyScope::Partial { window_bodies, .. } = scope; self.bodies.extend(window_bodies); }
}
struct Chrome { error: Option<String> }
struct SessionCtx<'a> {
    docs: &'a DocumentState, plugins: &'a PluginState, dock: &'a mut Dock, settle: Settle, chrome: Chrome, panels: Vec<String>,
}
impl SessionCtx<'_> {
    fn republish_shell_panel_document(&mut self, body: &str) -> Result<(), String> { self.panels.push(body.to_owned()); Ok(()) }
"""
rust += method(session, "fn pump_tree_windows") + "}\n"
rust += "mod ui_contract { pub mod window_resource {\n" + resource_contract + "} }\n"
rust += "impl ActionsCtx<'_> {\n" + owner_helper + form + resource + "}\n"
rust += '''
fn declared(plugin: &str, instance: u32, bodies: &[&str]) -> Session {
    Session { plugin_id: plugin.into(), instance_id: instance, app: App {
        window_kinds: bodies.iter().map(|body| Kind { body_key: (*body).into() }).collect(), panel_tabs: vec![],
    } }
}
fn main() {
    let docs = DocumentState {
        session: Some(declared("docs", 3, &["properties"])),
        spawned_session: Some(declared("model", 3, &["properties", "parts"])),
        windows: vec![
'''
fmt = json.dumps
for row in cases["windows"]:
    rust += (
        f"Entry {{ id: {fmt(row['id'])}.into(), session: declared({fmt(row['plugin'])}, {row['instance']}, "
        f"&[{fmt(row['body'])}]), primary: {fmt(row['primary'])} }},\n"
    )
rust += """] };
let plugins = PluginState { space_mode: true };
let mut dock = Dock { dock: PrimaryDock, tree_windows: TreeWindows::default() };
let mut actions = ActionsCtx { docs: &docs, plugins: &plugins, dock: &mut dock };
"""
with sqlite3.connect(":memory:") as db:
    db.execute("create table mounts(id, plugin, instance, body)")
    db.executemany("insert into mounts values(:id,:plugin,:instance,:body)", cases["windows"])
    db.execute("create table pages(id primary key, body, page)")
    for row in cases["calls"]:
        owners = db.execute("select plugin, instance, body from mounts where id = :window", row).fetchall()
        allowed = len(owners) == 1 and owners[0][:2] == (row["plugin"], row["instance"])
        assert allowed is row["accepted"]
        if allowed and row["page"]:
            db.execute("replace into pages values(?,?,?)", (row["window"], owners[0][2], row["page"]))
        elif allowed:
            db.execute("delete from pages where id = :window", row)
        expected = ", ".join(f"({fmt(body)}, {fmt(id)}, {page})" for body,id,page in db.execute("select body,id,page from pages order by body,id"))
        args = f'ActionDescriptor {{ args: Some(BTreeMap::from([("windowId".into(), semio_framework_value::DslValue::Text({fmt(row["window"])}.into())), ("page".into(), semio_framework_value::DslValue::Number({row["page"]}.0))])) }}'
        owner_arg = f", Some(&({fmt(row['plugin'])}.into(), {row['instance']}))" if "owner: Option<" in form.splitlines()[0] else ""
        rust += f'assert_eq!(actions.framework_set_form_page(&{args}{owner_arg}).is_ok(), {fmt(allowed)}, "window {{}}", {fmt(row["window"])});\n'
        rust += f'assert_eq!(actions.dock.tree_windows.pages.iter().map(|((b,w),p)| (b.as_str(),w.as_str(),*p)).collect::<Vec<_>>().as_slice(), &[{expected}]);\n'
    db.execute("create table resources(id primary key, body, page)")
    for row in cases["resources"]:
        owners = db.execute("select plugin, instance, body from mounts where id = :window", row).fetchall()
        allowed = (len(owners) == 1 and owners[0][:2] == (row["plugin"], row["instance"])
                   and row["resourceWindow"] == row["window"] and row["generation"] == 17 and row["page"] <= 1)
        assert allowed is row["accepted"]
        if allowed and row["page"]:
            db.execute("replace into resources values(?,?,?)", (row["window"], owners[0][2], row["page"]))
        elif allowed:
            db.execute("delete from resources where id = :window", row)
        expected = ", ".join(f"({fmt(body)}, {fmt(id)}, {page})" for body,id,page in db.execute("select body,id,page from resources order by body,id"))
        rust += f"""let key = ui_contract::window_resource::WindowResource::new({fmt(row["resourceWindow"])}, "mesh", "test fixture").unwrap().request_key();
        let action = ActionDescriptor {{ args: Some(BTreeMap::from([
            ("windowId".into(), semio_framework_value::DslValue::Text({fmt(row["window"])}.into())),
            ("windowGeneration".into(), semio_framework_value::DslValue::Text({fmt(str(row["generation"]))}.into())),
            ("ownerKey".into(), semio_framework_value::DslValue::Text("mesh".into())),
            ("resourceKey".into(), semio_framework_value::DslValue::Text(key)),
            ("page".into(), semio_framework_value::DslValue::Number({row["page"]}.0)),
        ])) }};
        assert_eq!(actions.framework_set_window_resource_page(&action, Some(&({fmt(row["plugin"])}.into(), {row["instance"]}))).is_ok(), {fmt(allowed)});
        assert_eq!(actions.dock.tree_windows.resources.iter().map(|((b,w,_),p)| (b.as_str(),w.as_str(),*p)).collect::<Vec<_>>().as_slice(), &[{expected}]);
        """
    for row in cases["refresh"]:
        expected = db.execute("select count(*) from mounts where body = :body", row).fetchone()[0] > 0
        assert expected is row["window"]
rust += """let mut session = SessionCtx { docs: &docs, plugins: &plugins, dock: &mut dock, settle: Settle {
    owed_refresh_scope: UiDirtyScope::Partial { window_bodies: vec![], panel_bodies: vec![], utilities: false, tools: false, engagements: false, measures: false, labels: false },
    settle_pump: SettlePump { rendering: None }, bodies: vec![],
}, chrome: Chrome { error: None }, panels: vec![] };
"""
for row in cases["refresh"]:
    rust += f'session.dock.tree_windows.pending.insert({fmt(row["body"])}.into());\n'
rust += "session.pump_tree_windows();\n"
for slot, expected in (("session.settle.bodies", [r["body"] for r in cases["refresh"] if r["window"]]), ("session.panels", [r["body"] for r in cases["refresh"] if not r["window"]])):
    rust += f"assert_eq!({slot}, {fmt(sorted(expected))});\n"
out = ticket / "🗑️generated"
out.mkdir(exist_ok=True)
source = out / "native-hosted-form-pages.rs"
program = out / "native-hosted-form-pages"
source.write_text(rust + "}\n")
subprocess.run(["rustc", "--edition=2024", "-Adead_code", "-o", str(program), str(source)], check=True)
subprocess.run([str(program)], check=True)
print(f"Rust matched SQLite for {len(cases['calls'])} form commands, {len(cases['resources'])} resource commands and {len(cases['refresh'])} refresh targets")
