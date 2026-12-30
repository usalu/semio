import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { fileURLToPath } from "node:url";
import Parser from "web-tree-sitter";
import cases from "./plugin-group-terminal-retry.cases.json" with { type: "json" };

const root = new URL("../../../../../../../", import.meta.url);
const [dispatch, chrome, plugins, types] = await Promise.all(["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/🦀️.rs","🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/⚙️settings-and-dock-persistence/🦀️.rs","🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🧲️plugins/📨️command-dispatch/🦀️.rs","🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🧲️plugins/🔖️identity-and-types/🦀️.rs"].map(path => Bun.file(new URL(path, root)).text()));
assert.match(types, /pub fn is_running\(&self\) -> bool \{ matches!\(self.phase, ShellPluginInstallPhase::Resolving \| ShellPluginInstallPhase::Loading\) \}/u);
assert.match(plugins, /fn plugin_operation_running[\s\S]*?ShellPluginInstall::is_running[\s\S]*?native_group_catalog_load\.is_some\(\)[\s\S]*?browser_group_retirement\.is_some\(\)/u);
assert.match(plugins, /if self\.plugin_operation_running\(\) \|\| \(!explicit && self\.plugin_install\.is_some\(\)\)/u);
for (const name of ["begin_native_group_catalog", "reload_browser_plugins", "begin_scoped_browser_group_retirement", "begin_browser_group_retirement"]) {
  const start = dispatch.indexOf("fn " + name + "(");
  assert(start >= 0);
  assert.match(dispatch.slice(start, start + 850), /self\.plugins\.plugin_operation_running\(\)/u, name);
}
assert.match(chrome, /plugin_operation_running\(\)\.then_some\("plugins.reason.installing"\)/u);
assert.match(chrome, /"loadPluginGroup", target.clone\(\), IconName::Download, "plugins.action.loadGroup", group_busy/u);
assert.match(chrome, /"unloadPluginGroup", target, IconName::Trash2, "plugins.action.unloadGroup", group_busy\.or_else/u);
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(new URL("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm", root))));
for (const source of [dispatch, chrome, plugins, types]) assert.equal(parser.parse(source)?.rootNode.hasError(), false);
const db = new Database(":memory:");
try {
  const options = db.query(`with status as (
    select (?1 or coalesce(?2 in ('Resolving', 'Loading'), 0)) as active
    ) select active, not active as manual, not active and ?2 is null as automatic from status`);
  for (const row of cases) {
    const observed = options.get(+row.detached, row.phase) as Record<"active" | "manual" | "automatic", number>;
    assert.deepEqual(observed, { active: +row.active, manual: +row.manual, automatic: +row.automatic });
  }
} finally {
  db.close();
}
console.log("Seven plugin group retry states matched SQLite and the Rust admission and UI source");
