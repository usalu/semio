import assert from "node:assert/strict";
import { Graph, alg } from "graphlib";
import { satisfies } from "semver";
import Parser from "web-tree-sitter";

type Manifest = { id: string; version: string; dependencies: { pluginId: string; version: string }[] };
type Fixture = { name: string; selected: string[]; resident: Manifest[]; staged: Manifest[]; blocked: string[]; commit: string[]; retained: string[] };
const root = new URL("../../../../../../../", import.meta.url);
const paths = [
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧰️document-render-plugin-install-and-native-loading/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🧲️plugins/🧬️component/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🧲️plugins/📨️command-dispatch/🦀️.rs",
];
const cases: Fixture[] = await Bun.file(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/plugin-group-partial.cases.json", root)).json();
for (const fixture of cases) {
  const rows = new Map([...fixture.resident, ...fixture.staged].map(manifest => [manifest.id, manifest]));
  const staged = new Set(fixture.staged.map(manifest => manifest.id));
  const blocked = new Set(fixture.blocked);
  const requirements = new Graph();
  const publication = new Graph();
  for (const id of rows.keys()) { requirements.setNode(id); publication.setNode(id); }
  for (const manifest of rows.values()) {
    for (const dependency of manifest.dependencies) {
      requirements.setEdge(manifest.id, dependency.pluginId);
      publication.setEdge(dependency.pluginId, manifest.id);
      const target = rows.get(dependency.pluginId);
      if (!target || !satisfies(target.version, dependency.version)) blocked.add(manifest.id);
    }
  }
  for (const cycle of alg.findCycles(requirements)) for (const id of cycle) blocked.add(id);
  const retained = new Set<string>();
  const admitted = new Set<string>();
  for (const id of fixture.selected) {
    if (!staged.has(id)) { retained.add(id); continue; }
    const closure = alg.preorder(requirements, id);
    if (closure.some(member => blocked.has(member))) retained.add(id);
    else for (const member of closure) if (staged.has(member)) admitted.add(member);
  }
  assert.deepEqual(alg.topsort(publication.filterNodes(id => admitted.has(id))), fixture.commit, fixture.name);
  assert.deepEqual([...retained].sort(), fixture.retained, fixture.name);
}

await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(new URL("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm", root).pathname));
const sources = await Promise.all(paths.map(path => Bun.file(new URL(path, root)).text()));
for (const [index, source] of sources.entries()) assert.equal(parser.parse(source)?.rootNode.hasError(), false, paths[index]);
const [shell, bridge, , task, projection] = sources;
function inOrder(source: string, ...fragments: string[]) {
  let end = 0;
  for (const fragment of fragments) {
    const start = source.indexOf(fragment, end);
    assert(start >= 0, fragment);
    end = start + fragment.length;
  }
}
inOrder(shell, "plan_browser_group_publication(&selected", "granting_order.as_ref()", "preflight_plugin_retirement(&ids", "affected_residents_match(&residents", "prepared.grant(&grant_order)", "plan_browser_group_store_projection(&store_entries", "prepared.commit(&ids)", "apply_browser_group_store_projection(projection");
const singleReplacement = shell.slice(shell.indexOf("let closure = validate_browser_reload_closure(&selected"));
inOrder(singleReplacement, "let manifests: Vec<_> = planned.values().map", "resolve_load_order(&manifests)", "prepared.commit(&ids)");
const residentPins: { name: string; resident: string; candidate: string; pin: string; publish: boolean }[] =
  await Bun.file(new URL("wgpu-browser-single-pin.cases.json", import.meta.url)).json();
for (const row of residentPins) {
  assert(satisfies(row.resident, row.pin), row.name);
  assert.equal(satisfies(row.candidate, row.pin), row.publish, row.name);
}
assert(bridge.includes("semioWgpuPrepareScopedPluginGroup") && bridge.includes("semioWgpuPreparePluginGroup"));
assert(bridge.includes("grant.call1(&self.object, &ordered)"));
assert(task.includes("granting_order: Option<Vec<String>>"));
assert(projection.includes("fn plan_browser_group_store_projection"));
inOrder(shell, "let store_group_snapshot = if group", "let store_group_snapshot = task.store_group_snapshot.clone()", "let observe_store_group", "parse_browser_store_groups(store_roster.as_deref()", "accept_browser_store_groups(snapshot.clone())", "self.browser_group_members(&operation, None)", "captured != &snapshot", "snapshot.matches_store_group_candidate(entry)", "entry.manifest.tags.contains(&operation)");
inOrder(shell, "prepared.is_scoped() || prepared.contains_store(&ids) || observe_store_group", "read_js_extension_store_groups()", "Some(projection)", "prepared.commit(&ids)");
inOrder(projection, "pub fn accept_browser_store_groups", "sync_browser_extension_authority", "self.browser_store_groups");
assert(shell.includes("partition_plugin_reload(&resident_chosen"));
assert(shell.includes("!extension.enabled && staged.contains"));
console.log(`${cases.length} portable partial group cases passed against Graphlib and semver. Parsed ${paths.length} Rust sources and checked publication ordering.`);
