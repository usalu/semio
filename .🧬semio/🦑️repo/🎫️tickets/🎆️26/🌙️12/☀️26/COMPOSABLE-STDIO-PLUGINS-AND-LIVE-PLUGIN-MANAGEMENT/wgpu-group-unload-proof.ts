import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { Graph, alg } from "graphlib";
import Parser from "web-tree-sitter";

const engine = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine");
const planner = resolve(engine, "🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle");
const staging = resolve(engine, "🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging");
const dispatcher = resolve(staging, "🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/🦀️.rs");
const marketplace = resolve(staging, "🚶️session/⚙️settings-and-dock-persistence/🦀️.rs");
const { planPluginGroupUnload } = await import(pathToFileURL(resolve(planner, "group-plan.ts")).href);
const cases = JSON.parse(await readFile(resolve(planner, "group-plan.cases.json"), "utf8"));

for (const row of cases.filter(row => !row.error || row.unloadAfterLoadRefused)) {
  const active = new Set(row.active);
  const selected = new Set(row.selected);
  const protectedIds = new Set(row.protected);
  const graph = new Graph();
  for (const id of row.active) graph.setNode(id);
  for (const entry of row.entries.filter(entry => active.has(entry.pluginId))) {
    for (const edge of entry.dependencies ?? []) {
      if (edge.activation !== "on-demand" && active.has(edge.pluginId)) graph.setEdge(entry.pluginId, edge.pluginId);
    }
  }
  const roots = row.active.filter(id => !selected.has(id) || protectedIds.has(id));
  const kept = new Set(alg.preorder(graph, roots));
  const blocked = row.active.filter(id => selected.has(id) && kept.has(id)).sort();
  const removable = row.active.filter(id => selected.has(id) && !kept.has(id)).sort();
  const retirementGraph = graph.filterNodes(id => removable.includes(id));
  const independentlyOrdered = alg.topsort(retirementGraph);
  assert.deepEqual(blocked, row.expected.blocked, row.name);
  assert.deepEqual(independentlyOrdered.sort(), [...row.expected.unload].sort(), row.name);
  for (const edge of retirementGraph.edges()) {
    assert(row.expected.unload.indexOf(edge.v) < row.expected.unload.indexOf(edge.w), row.name);
  }
  assert.deepEqual(planPluginGroupUnload(row.entries, row.selected, active, protectedIds), {
    unload: row.expected.unload,
    blocked: row.expected.blocked,
  }, row.name);
}

await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
const windowActions = resolve(staging, "🪝️window-actions/🖱️pointer-input/🦀️.rs");
const pluginState = resolve(staging, "🧲️plugins/🧬️component/🦀️.rs");
const renderer = resolve(engine, "🎯️targets/🧊️wgpu/🧊️renderer/🦀️.rs");
const browserBridge = resolve(engine, "🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧰️document-render-plugin-install-and-native-loading/🦀️.rs");
for (const path of [dispatcher, marketplace, windowActions, pluginState, renderer, browserBridge]) {
  const source = await readFile(path, "utf8");
  const parsed = parser.parse(source);
  assert(parsed && !parsed.rootNode.hasError(), path);
}
const actions = await readFile(dispatcher, "utf8");
const browserUnload = actions.indexOf("ids = self.plan_group_unload(&ids, &catalog)?;");
assert(browserUnload >= 0 && actions.indexOf("self.preflight_plugin_retirement(&ids)?;", browserUnload) > browserUnload);
const nativeUnload = actions.indexOf("let ids = if unloading {\n            self.plan_group_unload(&ids, &catalog)?");
assert(nativeUnload >= 0 && actions.indexOf("self.apply_native_plugin_selection(target, ids", nativeUnload) > nativeUnload);
const panel = await readFile(marketplace, "utf8");
assert(panel.includes("let unload = busy.or_else(|| (!resident)"));
assert(panel.includes("let can_unload = any_loaded || unsuppressed_tags.contains(&tag)"));
assert(panel.includes('"unloadPluginGroup", target, IconName::Trash2, "plugins.action.unloadGroup", (!can_unload)'));
console.log("PASS shared retirement cases with Graphlib and both WGPU Rust action and Marketplace seams");
const hostMailbox = await readFile(windowActions, "utf8");
assert(hostMailbox.includes("std::mem::take(&mut HOST_WINDOW_LIFECYCLE.borrow_mut().hub_plugin_scope_changed)"));
assert((await readFile(renderer, "utf8")).includes("#[wasm_bindgen(js_name = semioWgpuHostHubPluginScopeChanged)]"));
const invalidation = actions.slice(actions.indexOf("fn apply_browser_hub_scope_change"), actions.indexOf("fn refresh_browser_hub_plugins"));
assert(invalidation.includes("self.plugins.browser_hub_snapshot = None;"));
assert(invalidation.includes("self.plugins.browser_hub_refresh.take()"));
assert(invalidation.includes("is_some_and(|task| task.hub_scoped)"));
assert(invalidation.includes("self.plugins.browser_reload.take()"));
assert(!invalidation.includes("uninstall_plugin"));
const settlement = actions.slice(actions.indexOf("fn poll_browser_hub_plugins"), actions.indexOf("async fn reload_browser_plugins"));
assert(settlement.indexOf("self.apply_browser_hub_scope_change()") < settlement.indexOf("task.answer.take()"));
console.log("PASS Rust scope notification, scoped cancellation, and completion ordering seams");
const scopedBridge = await readFile(browserBridge, "utf8");
assert(scopedBridge.includes("snapshot.admission_id.len() != 32"));
assert(scopedBridge.includes('Reflect::get(&lease.object, &JsValue::from_str("admissionId"))'));
assert(actions.includes('args.get("hubAdmission")'));
console.log("PASS Rust bridge validates the scoped admission for Marketplace actions");
const reloaders = actions.match(/self\.plan_group_reload\(&ids, (?:graph|catalog)\)/g) ?? [];
assert.equal(reloaders.length, 2);
assert(actions.includes("semio_renderer_wgpu_shell_plugins::partition_plugin_reload"));
assert(panel.includes('"reloadPluginGroup", target.clone(), IconName::RotateCcw, "plugins.action.reloadGroup", busy'));
console.log("PASS both WGPU group reload entry points partition protected dependency closures");
