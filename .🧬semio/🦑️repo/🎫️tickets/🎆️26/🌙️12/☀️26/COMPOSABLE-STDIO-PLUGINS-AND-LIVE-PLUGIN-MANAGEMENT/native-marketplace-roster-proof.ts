import { Database } from "bun:sqlite";
import assert from "node:assert/strict";
const [fixture, statePath, settingsPath, dispatchPath, tickPath, directoryPath, workspacePath] = process.argv.slice(2);
const db = new Database(":memory:");
const acceptance = db.query("SELECT coalesce(?1 = ?2 AND ?3 = ?4 AND NOT ?5 AND NOT ?6, 0) accepted");
for (const row of await Bun.file(fixture!).json()) {
  const oracle = acceptance.get(row.requestSpace, row.currentSpace, row.requestOwner, row.currentOwner, +row.cancelled, +Boolean(row.scopeChanged)) as { accepted: number };
  assert.equal(Boolean(oracle.accepted), row.accepted, row.name);
}
db.close();
const state = await Bun.file(statePath!).text();
const settings = await Bun.file(settingsPath!).text();
const dispatch = await Bun.file(dispatchPath!).text();
const tick = await Bun.file(tickPath!).text();
assert.match(state, /open_space_id\.as_deref\(\) == Some\(self\.space_id\.as_str\(\)\)[\s\S]*?Arc::ptr_eq\(current, &self\.client\)/u);
assert.match(state, /fn poll_native_hub_plugin_roster[\s\S]*?cancel\.is_cancelled_now\(\)[\s\S]*?state\.scope\.current\(self\)/u);
assert.match(state, /\.space_native_plugin_roster\(&context, &space_id\)\.await/u);
assert.match(settings, /self\.directory\.can_discover_native_hub_plugins\(\)[\s\S]*?"refreshHubPlugins"[\s\S]*?native_hub_plugin_roster\(\)/u);
assert.match(dispatch, /"refreshHubPlugins" => return self\.refresh_native_hub_plugins\(\)/u);
assert.match(tick, /pub async fn poll_native_plugin_reload[\s\S]*?directory\.poll_native_hub_plugin_roster\(\)/u);
const directory = await Bun.file(directoryPath!).text();
const workspace = await Bun.file(workspacePath!).text();
assert.match(directory, /fn set_hub_workspace_open_space[\s\S]*?native_hub_plugin_marketplace = Default::default\(\)[\s\S]*?hub_workspace.open_space_id = space_id/u);
assert(!workspace.includes("hub_workspace.open_space_id ="), "workspace changes must invalidate old tenure even before the next frame");
console.log("Native Marketplace roster authority agrees with SQLite and the Settings-to-Directory path is wired");
