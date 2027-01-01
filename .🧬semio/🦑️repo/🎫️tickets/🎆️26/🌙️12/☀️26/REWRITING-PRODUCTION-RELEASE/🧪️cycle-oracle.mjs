import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import graphlib from "graphlib";
import { XMLParser } from "fast-xml-parser";

const xml = readFileSync(process.argv[2], "utf8");
const { graph: fixture, key: keys } = new XMLParser({ ignoreAttributes: false, attributeNamePrefix: "@" }).parse(xml).graphml;
const edgeLabelKey = keys.find(key => key["@for"] === "edge" && key["@attr.name"] === "label")?.["@id"];
assert.ok(edgeLabelKey);
const label = edge => [edge.data].flat().find(value => value["@key"] === edgeLabelKey)?.["#text"];
const importedCycle = process.argv[3] === "imported";
assert.deepEqual(fixture.edge.map(label), importedCycle ? ["Feed line", undefined, undefined] : ["Feed line", undefined]);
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
  graph.setEdge(edge["@source"], edge["@target"], { id: edge["@id"], label: label(edge) });
}
assert.equal(graphlib.alg.isAcyclic(graph), !importedCycle);
if (!importedCycle) graph.setEdge("c", "a", { id: "ca" });
assert.equal(graphlib.alg.isAcyclic(graph), false);
assert.deepEqual(graphlib.alg.findCycles(graph).map(cycle => cycle.sort()), [["a", "b", "c"]]);
const endpoints = graph.edges().map(({ v, w }) => [v, "out", w, "in"].join("/")).sort();
assert.deepEqual(endpoints, ["a/out/b/in", "b/out/c/in", "c/out/a/in"]);
graph.removeEdge("c", "a");
assert.ok(graphlib.alg.isAcyclic(graph));
assert.deepEqual(graph.edges().map(({ v, w }) => graph.edge(v, w).id).sort(), ["ab", "bc"]);
assert.equal(graph.edge("a", "b").label, "Feed line");
console.log(JSON.stringify({ endpoints, cycle: ["a", "b", "c"], survivingEdges: graph.edges().map(({ v, w }) => graph.edge(v, w).id), authoredLabel: graph.edge("a", "b").label }));
