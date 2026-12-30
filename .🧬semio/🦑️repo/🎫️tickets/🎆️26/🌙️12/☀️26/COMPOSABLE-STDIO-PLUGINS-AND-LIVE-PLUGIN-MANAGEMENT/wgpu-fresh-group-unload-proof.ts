import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";
import { fileURLToPath } from "node:url";
import cases from "./wgpu-fresh-group-unload.cases.json";

const root = new URL("../../../../../../../", import.meta.url);
const shell = new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/", root);
const paths = ["🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/🦀️.rs", "🧲️plugins/🧬️component/🦀️.rs", "🖐️pointer/🎬️shell-actions/🦀️.rs", "🐙️state/🧩️session-and-topology/🦀️.rs", "🧲️plugins/📨️command-dispatch/🦀️.rs"];
const sources = await Promise.all(paths.map(path => Bun.file(new URL(path, shell)).text()));
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(new URL("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm", root))));
for (const [i, source] of sources.entries()) assert.equal(parser.parse(source)?.rootNode.hasError(), false, paths[i]);

const db = new Database(":memory:");
try {
  const query = db.query(`WITH policy AS (SELECT NOT ?3 AND (?1 OR ?2) AS observe)
    SELECT observe, CASE WHEN NOT observe THEN ?5 WHEN ?4 = 'valid' THEN ?6 ELSE '[]' END AS selected FROM policy`);
  for (const row of cases) {
    const result = query.get(Number(row.configured), Number(row.observed), Number(row.scoped), row.status, JSON.stringify(row.old), JSON.stringify(row.fresh)) as {observe: number; selected: string};
    assert.equal(Boolean(result.observe), row.read, row.name);
    assert.deepEqual(JSON.parse(result.selected), row.selected, row.name);
  }
} finally { db.close(); }
function ordered(source: string, ...fragments: string[]) {
  let end = 0;
  for (const part of fragments) {
    const index = source.indexOf(part, end);
    assert(index >= 0, part);
    end = index + part.length;
  }
}
const [action, state, pump, initial, cancellation] = sources;
ordered(action, 'action.action == "unloadPluginGroup" && issued.is_none()', "browser_extension_store_configured()", "begin_browser_group_retirement(tag)", "apply_browser_plugin_group(tag");
ordered(action, "fn begin_browser_group_retirement", "preempt_browser_store_refresh()", "ShellDetached::spawn_waking", "requested.cancelled()", "read_js_extension_store_groups()", "parse_browser_store_groups", "ShellPluginInstallPhase::Resolving");
ordered(action, "fn poll_browser_group_retirement", "answer.take()", "operation_id() == task.operation_id", "task.cancel.is_cancelled_now()", "accept_browser_store_groups(groups)?", 'apply_browser_plugin_group(&task.tag, "unloadPluginGroup", None)');
ordered(action, "fn apply_browser_plugin_group", "browser_group_members(tag", "retire_js_plugin_group(&ordered");
assert(state.includes("impl Drop for BrowserGroupRetirement"));
assert(pump.includes("poll_browser_group_retirement().await"));
assert(initial.includes("browser_group_retirement: None"));
assert(cancellation.includes("else if self.browser_group_retirement.is_none()"));
console.log(`${cases.length} verified Store unload selections, checked against SQLite and the detached Rust source flow`);
