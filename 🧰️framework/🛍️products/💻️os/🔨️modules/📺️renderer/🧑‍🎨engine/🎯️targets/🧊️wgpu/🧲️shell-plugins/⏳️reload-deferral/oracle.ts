import { Graph, alg } from "graphlib";

const rows = (await Bun.file(new URL("./cases.txt", import.meta.url)).text()).trimEnd().split("\n");
const list = (s: string) => s ? s.split(",").sort() : [];
for (const row of rows) {
  const [name, selectedText, edges, blockedText, safeText, deferredText] = row.split("|");
  const selected = list(selectedText), blocked = list(blockedText), graph = new Graph();
  for (const id of [...selected, ...blocked]) graph.setNode(id);
  for (const edge of edges ? edges.split(";") : []) {
    const [owner, dependency] = edge.split(">");
    graph.setEdge(owner, dependency);
    if (selected.includes(owner) && selected.includes(dependency)) graph.setEdge(dependency, owner);
  }
  const reachable = new Set(blocked.length ? alg.preorder(graph, blocked) : []);
  const actual = [selected.filter(id => !reachable.has(id)), selected.filter(id => reachable.has(id))];
  const expected = [list(safeText), list(deferredText)];
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(name + ": " + JSON.stringify(actual));
}
console.log(rows.length + " graphlib fixture cases passed");
