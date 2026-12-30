/** 🧵️ Checks splice scheduling and complete inverse history against Graphlib's directed graph model. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join } from "node:path";
const require = createRequire(import.meta.url);
const { Graph, alg, json } = require("graphlib");
const editor = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const read = path => readFile(join(editor, path), "utf8");
const law = JSON.parse(await read("🧪️tests/🔬️unit/frame-thread-history.json"));
const original = new Graph({ directed: true });
for (const frame of law.frames) original.setNode(frame.id, frame.page);
for (const frame of law.frames) if (frame.next) original.setEdge(frame.id, frame.next);
const edges = graph => graph.edges().map(({ v, w }) => [v, w]).sort();
const clone = graph => json.read(json.write(graph));
function validate(graph) {
  assert.ok(alg.isAcyclic(graph));
  for (const id of graph.nodes()) {
    assert.ok(graph.inEdges(id).length <= 1, id);
    assert.ok(graph.outEdges(id).length <= 1, id);
  }
}
let rawRefusals = 0;
for (const row of law.cases) {
  const removed = new Set(row.selection.filter(id => original.hasNode(id) && !row.locked?.includes(id)));
  assert.deepEqual([...removed].sort(), row.removed, row.name);
  const old = clone(original);
  for (const id of removed) {
    if (old.inEdges(id).length) { rawRefusals++; break; }
    old.removeNode(id);
  }

  const graph = clone(original);
  const incoming = original.edges().filter(({ v, w }) => !removed.has(v) && removed.has(w));
  const reconnect = incoming.flatMap(({ v }) => {
    const reachable = alg.dijkstra(original, v);
    const target = Object.keys(reachable).filter(next => !removed.has(next) && next !== v && Number.isFinite(reachable[next].distance))
      .sort((a, b) => reachable[a].distance - reachable[b].distance)[0];
    return target ? [[v, target]] : [];
  });
  const sequence = alg.topsort(original).filter(id => removed.has(id));
  const inverse = [];
  for (const { v, w } of incoming) {
    graph.removeEdge(v, w);
    inverse.push(() => graph.setEdge(v, w));
    validate(graph);
  }
  for (const id of sequence) {
    assert.equal(graph.inEdges(id).length, 0, id);
    const location = graph.node(id);
    const successor = graph.successors(id)[0];
    graph.removeNode(id);
    inverse.push(() => {
      graph.setNode(id, location);
      if (successor) {
        assert.ok(graph.hasNode(successor), successor);
        graph.setEdge(id, successor);
      }
    });
    validate(graph);
  }
  for (const [source, target] of reconnect) {
    graph.setEdge(source, target);
    inverse.push(() => graph.removeEdge(source, target));
    validate(graph);
  }
  assert.deepEqual(edges(graph), row.edges, row.name);
  for (const undo of inverse.reverse()) { undo(); validate(graph); }
  assert.deepEqual(graph.nodes().sort(), original.nodes().sort(), row.name);
  assert.deepEqual(edges(graph), edges(original), row.name);
  for (const { v, w } of incoming) graph.removeEdge(v, w);
  for (const id of sequence) graph.removeNode(id);
  for (const [source, target] of reconnect) graph.setEdge(source, target);
  validate(graph);
  assert.deepEqual(edges(graph), row.edges, row.name);
}
assert.ok(rawRefusals > 0, "pre-fix selected-order deletions refuse linked targets");
const implementation = await read("🎮️commands/🗑️delete-selection/🦀️.rs");
const routes = await read("🧵️retained-command-factories/🦀️.rs");
const menu = await read("📋️ui-values-and-context-menus/🦀️.rs");
assert.ok(implementation.includes("splice_removed_threads(document, &removed)"), "real DeleteSelection still bypasses the splice");
assert.ok(routes.includes("delete_selection::apply_frame_ids(&doc, selected)"));
assert.ok(menu.includes('"deleteSelection"'));
const [inspector, patch, terminology] = await Promise.all([
  read("📌️panels/🔍️inspection/🦀️.rs"), read("🎮️commands/🩹️patch-frame/🦀️.rs"), read("🗣️terminology/🦀️.rs"),
]);
assert.ok(inspector.includes('frame_button(frame_id, page_id, "delete", labels.delete_frame)'));
assert.ok(patch.includes('"delete" => semio_s_artifact_layout_layout_editor_commands_2::delete_selection::apply_frame_ids'));
assert.ok(terminology.includes(`delete_frame: native_en "${law.inspector.en}", native_de "${law.inspector.de}"`));
console.log(`Graphlib verified ${law.cases.length} thread histories and reproduced ${rawRefusals} old deletion refusals`);
