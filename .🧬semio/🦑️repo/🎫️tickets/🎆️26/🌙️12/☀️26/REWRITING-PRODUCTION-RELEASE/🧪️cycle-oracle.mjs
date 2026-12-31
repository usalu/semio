import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import graphlib from "graphlib";
import { XMLParser } from "fast-xml-parser";

const xml = readFileSync(process.argv[2], "utf8");
const { graph: fixture } = new XMLParser({ ignoreAttributes: false, attributeNamePrefix: "@" }).parse(xml).graphml;
assert.equal(fixture["@edgedefault"], "directed");
const graph = new graphlib.Graph({ directed: true });
for (const node of fixture.node) {
  const id = node["@id"];
  assert.deepEqual(node.port.map(port => port["@name"]).sort(), ["in", "out"]);
  graph.setNode(id);
}
for (const edge of fixture.edge) {
  assert.equal(edge["@sourceport"], "out");
  assert.equal(edge["@targetport"], "in");
  graph.setEdge(edge["@source"], edge["@target"]);
}
assert.equal(graphlib.alg.isAcyclic(graph), true);
graph.setEdge("c", "a");
assert.equal(graphlib.alg.isAcyclic(graph), false);
assert.deepEqual(graphlib.alg.findCycles(graph).map(cycle => cycle.sort()), [["a", "b", "c"]]);
const endpoints = graph.edges().map(({ v, w }) => [v, "out", w, "in"].join("/")).sort();
assert.deepEqual(endpoints, ["a/out/b/in", "b/out/c/in", "c/out/a/in"]);
console.log(JSON.stringify({ endpoints, cycle: ["a", "b", "c"] }));
