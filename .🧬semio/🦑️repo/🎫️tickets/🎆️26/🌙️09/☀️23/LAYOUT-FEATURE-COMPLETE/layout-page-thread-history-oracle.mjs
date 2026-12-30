/** 🧵️ Checks legal page-removal ordering and surviving text chains with directed graph operations. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join } from "node:path";
const require = createRequire(import.meta.url);
const { Graph, alg, json } = require("graphlib");
const editor = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const read = path => readFile(join(editor, path), "utf8");
const [law, patch, splice, arrange, inspector, test] = await Promise.all([
  read("🧪️tests/🔬️unit/page-thread-history.json").then(JSON.parse),
  read("🎮️commands/🧵️patch-page/🦀️.rs"),
  read("🎮️commands/🗑️delete-selection/🦀️.rs"),
  read("🎮️commands/🗃️arrange-page/🦀️.rs"),
  read("📌️panels/🔍️inspection/🦀️.rs"),
  read("🧪️tests/🔬️unit/🧺️arrangements.rs"),
]);

const original = new Graph({ directed: true });
for (const frame of law.frames) original.setNode(frame.id, frame.page);
for (const frame of law.frames) if (frame.next) original.setEdge(frame.id, frame.next);
const deleted = new Set(law.frames.filter(frame => frame.page === law.deletedPage).map(frame => frame.id));
const incoming = law.frames.filter(frame => !deleted.has(frame.id) && deleted.has(frame.next));
const validate = graph => {
  assert.ok(alg.isAcyclic(graph));
  for (const id of graph.nodes()) {
    assert.ok(graph.inEdges(id).length <= 1, id);
    assert.ok(graph.outEdges(id).length <= 1, id);
  }
};
const observed = graph => law.expected.map(({ id }) => ({ id, next: graph.successors(id)[0] ?? null }));
const reconnect = incoming.flatMap(({ id }) => {
  const reachable = alg.dijkstra(original, id);
  const target = Object.keys(reachable).filter(next => !deleted.has(next) && next !== id && Number.isFinite(reachable[next].distance))
    .sort((a, b) => reachable[a].distance - reachable[b].distance)[0];
  return target ? [[id, target]] : [];
});

const graph = json.read(json.write(original));
for (const { id, next } of incoming) graph.removeEdge(id, next);
validate(graph);
const incorrectOrder = json.read(json.write(graph));
for (const [source, target] of reconnect) incorrectOrder.setEdge(source, target);
assert.throws(() => validate(incorrectOrder), "Reconnect before delete has two predecessors");

const removedEdges = graph.edges().filter(({ v, w }) => deleted.has(v) || deleted.has(w));
for (const id of deleted) graph.removeNode(id);
validate(graph);
assert.notDeepEqual(observed(graph), law.expected, "the old cut-only graph loses the surviving continuation");
for (const [source, target] of reconnect) graph.setEdge(source, target);
validate(graph);
assert.deepEqual(observed(graph), law.expected);
const after = observed(graph);

for (const [source, target] of reconnect) graph.removeEdge(source, target);
for (const id of deleted) graph.setNode(id, original.node(id));
for (const { v, w } of removedEdges) graph.setEdge(v, w);
validate(graph);
for (const { id, next } of incoming) graph.setEdge(id, next);
validate(graph);
assert.deepEqual(graph.nodes().sort(), original.nodes().sort());
const edges = graph => graph.edges().map(({ v, w }) => v + "→" + w).sort();
assert.deepEqual(edges(graph), edges(original), "Undo restores all cross-page edges");
for (const { id, next } of incoming) graph.removeEdge(id, next);
for (const id of deleted) graph.removeNode(id);
for (const [source, target] of reconnect) graph.setEdge(source, target);
validate(graph);
assert.deepEqual(observed(graph), after, "Redo preserves the same surviving graph");

assert.ok(patch.indexOf("splice_removed_threads(document, &removed)") < patch.indexOf("disconnect.push(LayoutMutation::DeletePage"));
assert.ok(splice.includes("disconnect.push(update(None))"));
assert.ok(patch.indexOf("disconnect.push(LayoutMutation::DeletePage") < patch.indexOf("disconnect.extend(reconnect)"));
assert.ok(splice.includes("reconnect.push(update(Some(successor.to_owned())))"));
assert.ok(patch.includes("Emit::mutations(delete_page_mutations(doc.snapshot, page))"));
assert.ok(arrange.includes("crate::patch_page::delete_page_mutations(document, page)"));
assert.ok(inspector.includes('page_button(&page.id, "delete", labels.delete_page)'));
assert.ok(test.includes('host(&mut app, "", "redo", None).await;'));
console.log("Graphlib confirmed legal disconnect/delete/reconnect, exact Undo/Redo, and the cut-only regression");
