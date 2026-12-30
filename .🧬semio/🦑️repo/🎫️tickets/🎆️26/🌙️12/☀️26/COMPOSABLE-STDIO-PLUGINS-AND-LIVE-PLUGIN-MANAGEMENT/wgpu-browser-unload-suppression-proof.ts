import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";
import { fileURLToPath } from "node:url";

const root = new URL("../../../../../../../", import.meta.url);
const engine = new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/", root);
const cases = await Bun.file(new URL("🎯️targets/🧊️wgpu/🎞️frame-worker/plugin-group-unload.cases.json", engine)).json();
const db = new Database(":memory:");
try {
  const graph = db.query(`WITH RECURSIVE selected(id) AS (SELECT value FROM json_each(?1)),
    residents AS (SELECT value ->> 0 AS id, value -> 1 AS dependencies FROM json_each(?3)),
    catalog AS (SELECT value ->> 0 AS id, value -> 1 AS dependencies FROM json_each(?4)),
    effective AS (SELECT * FROM residents UNION ALL SELECT * FROM catalog WHERE id NOT IN (SELECT id FROM residents)),
    edges(owner, dependency) AS (SELECT effective.id, edge.value FROM effective, json_each(effective.dependencies) edge),
    held(id) AS (SELECT id FROM residents WHERE id NOT IN selected UNION SELECT value FROM json_each(?2)
      UNION SELECT dependency FROM held JOIN edges ON edges.owner = held.id)
    SELECT selected.id, held.id IS NOT NULL AS retained FROM selected LEFT JOIN held USING(id) ORDER BY selected.id`);
  for (const row of cases) {
    const selection = graph.all(...[row.selected, row.protected, row.residents, row.catalog].map(value => JSON.stringify(value))) as { id: string; retained: number }[];
    assert.deepEqual(selection.filter(entry => !entry.retained).map(entry => entry.id), row.retire, row.name);
    assert.deepEqual(selection.filter(entry => entry.retained).map(entry => entry.id), row.retain, row.name);
  }
} finally { db.close(); }

const shell = await Bun.file(new URL("🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/🦀️.rs", engine)).text();
const bridge = await Bun.file(new URL("🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧰️document-render-plugin-install-and-native-loading/🦀️.rs", engine)).text();
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(new URL("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm", root))));
for (const source of [shell, bridge]) assert.equal(parser.parse(source)?.rootNode.hasError(), false);
const method = shell.slice(shell.indexOf("pub(super) async fn framework_plugin_group"));
const retirement = method.slice(0, method.indexOf("let mut changed = false"));
assert(retirement.includes("if ordered.is_empty() && absent.is_empty()"), "an absent-only selection must reach the Worker");
assert(retirement.includes("retire_js_plugin_group(&ordered, None, &absent, None)"));
assert(retirement.includes("project_browser_group_retirement(retired, ordered.len(), failure)"));
assert(shell.includes("retired.iter().take(resident)"), "only resident withdrawals reach document projection");
assert(bridge.includes("let mut requested = ids.iter().chain(absent)"));
assert(bridge.includes("retired.iter().any(|id| !requested.any(|candidate| candidate == id))"));
assert(bridge.includes("retired.len() != ids.len() + absent.len() && failure.is_none()"));
const worker = await Bun.file(new URL("🎯️targets/🧊️wgpu/🎞️frame-worker/🟦️.ts", engine)).text();
assert(worker.includes("planScopedRetirementSelection(selected, retained, [...graph], [...current.keys()].filter(id => !selected.includes(id)))"));
assert(worker.includes("requiredDependencies(owner.manifest).map(edge => edge.pluginId)"));
assert(shell.includes("catalog.iter().chain(residents)"), "resident protection must follow dormant source edges");
const native = shell.slice(shell.indexOf("/// 🧩️ Applies one lifecycle operation to the native catalogue"));
assert(native.includes("self.begin_native_group_catalog(tag.to_string(), unloading, reloading, catalog, None)"), "native unload must capture the Store and catalogue");
assert(native.includes("native_selected_group_members(tag, &entries, self.plugins.plugins.iter().map(native_group_tags).collect(), unloading)"));
assert(native.includes("if unloading { Vec::new() } else"), "dormant native IDs are not resolved as mounted programs");
assert(native.includes("unloading && (store.is_some()"), "dormant-only suppression takes the Store publication guard");
assert(native.includes("task.unloading.then(|| task.ids.clone())"), "validated dormant IDs reach suppression publication");
console.log(`${cases.length} portable unload selections passed against SQLite and the Rust publication source`);
