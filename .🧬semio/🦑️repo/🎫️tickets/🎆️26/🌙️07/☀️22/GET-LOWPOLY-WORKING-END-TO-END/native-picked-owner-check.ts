/** 🪪️ Checks the WGPU recipient when two documents use the same controller. */
import assert from "node:assert/strict";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { Database } from "bun:sqlite";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging";
const fixtures = [
  { origin: 41, foreground: 42, background: 41, inSpace: true, expected: 41 },
  { origin: 41, foreground: 42, background: 41, inSpace: false, expected: null },
  { origin: 41, foreground: 42, background: null, inSpace: true, expected: null },
  { origin: 41, foreground: 41, background: 42, inSpace: true, expected: 41 },
];
const router = await Bun.file(join(root, "📄️docs/🧩️session-and-topology/🦀️.rs")).text();
const dispatch = await Bun.file(join(root, "🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs")).text();
const pump = await Bun.file(join(root, "🖐️pointer/🎨️theme-file-import-and-accessibility/🦀️.rs")).text();
const cancel = await Bun.file(join(root, "🚶️session/🎨️theme-file-import-and-accessibility/🦀️.rs")).text();
const route = router.match(/    pub fn action_session_for_owner\([^]*?\n    \}/u)?.[0];
assert(route);
const custodyGate = dispatch.split("\n").find(line => line.includes("action_owner.is_some() && self.docs.action_session_for_owner"));
assert(custodyGate);
assert.match(pump, /dispatch_action_for_owner\(chunk, Some\(owner\)\)/u);
assert.match(cancel, /deferred_actions\.push_owned\(abort, transfer\.owner\)/u);

const db = new Database(":memory:");
db.exec("CREATE TABLE documents (id INTEGER PRIMARY KEY, area TEXT NOT NULL)");
const select = db.query<{ id: number }, [number, boolean]>("SELECT id FROM documents WHERE id = ? AND (area = 'foreground' OR ?)");
const cases = fixtures.map(({ origin, foreground, background, inSpace, expected }) => {
  db.exec("DELETE FROM documents");
  db.run("INSERT INTO documents VALUES (?, 'foreground')", [foreground]);
  if (background !== null) db.run("INSERT INTO documents VALUES (?, 'background')", [background]);
  assert.equal(select.get(origin, inSpace)?.id ?? null, expected);
  return `(${origin}, ${foreground}, ${background === null ? "None" : `Some(${background})`}, ${inSpace}, ${expected === null ? "None" : `Some(${expected})`})`;
});
db.close();

const source = `
pub struct DocumentState { session: Option<ActiveSession>, spawned_session: Option<ActiveSession> }
pub struct PluginState { space_mode: bool }
pub struct ActiveSession { plugin_id: String, instance_id: u32, app: App }
struct App { controller_id: String }
pub struct ActionDescriptor { controller_id: String }
impl DocumentState {
    fn action_session(&self, action: &ActionDescriptor, _plugins: &PluginState) -> Option<&ActiveSession> {
        self.session.as_ref().filter(|session| session.app.controller_id == action.controller_id)
    }
${route}
}
struct Dispatcher { docs: DocumentState, plugins: PluginState }
impl Dispatcher {
    fn gate(&self, action: ActionDescriptor, action_owner: Option<(String, u32)>) -> Result<(), String> {
        let owned_action = &action;
        let owner_identity = action_owner.as_ref().map(|(plugin, instance)| (plugin.as_str(), *instance));
${custodyGate}
        Ok(())
    }
}
#[test]
fn picked_callbacks_use_the_exact_live_document() {
    fn live(instance_id: u32) -> ActiveSession { ActiveSession { plugin_id: "lowpoly".into(), instance_id, app: App { controller_id: "lowpoly".into() } } }
    fn action() -> ActionDescriptor { ActionDescriptor { controller_id: "lowpoly".into() } }
    for (origin, foreground, background, in_space, expected) in [${cases.join(", ")}] {
        let dispatcher = Dispatcher { docs: DocumentState { session: Some(live(foreground)), spawned_session: background.map(live) }, plugins: PluginState { space_mode: in_space } };
        let routed = dispatcher.docs.action_session_for_owner(&action(), &dispatcher.plugins, Some(("lowpoly", origin)));
        assert_eq!(routed.map(|session| session.instance_id), expected);
        assert_eq!(dispatcher.gate(action(), Some(("lowpoly".into(), origin))).is_ok(), expected.is_some());
        assert_eq!(dispatcher.docs.action_session_for_owner(&action(), &dispatcher.plugins, None).map(|session| session.instance_id), Some(foreground));
    }
}
`;
const work = join(import.meta.dir, "🗑️generated", "native-picked-owner");
mkdirSync(work, {recursive: true});
const file = join(work, "router.rs");
const binary = join(work, process.platform === "win32" ? "router.exe" : "router");
await Bun.write(file, source);
const rust = Bun.spawnSync(["repo","tools","exec","--light","rustup","--","run","stable","rustc","--edition=2021","--test",file,"-o",binary], {stdout: "inherit", stderr: "inherit"});
assert.equal(rust.exitCode, 0);
assert.equal(Bun.spawnSync([binary], {stdout: "inherit", stderr: "inherit"}).exitCode, 0);
