const fs = require("node:fs");
const vm = require("node:vm");
const assert = require("node:assert/strict");
const graphlib = require("graphlib");

const path = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console";
const fixture = JSON.parse(fs.readFileSync(path + "/dag-cases.json", "utf8"));
const source = fs.readFileSync(path + "/dag.js", "utf8");
const packages = [
  ...fixture.nodes,
  {id: "app-leaf", dependencies: ["app", "core"]},
  ...Array.from({length: 500}, (_, i) => ({id: "isolate" + i, dependencies: []})),
];
const graph = new graphlib.Graph();
for (const n of packages) graph.setNode(n.id);
for (const n of packages) for (const dep of n.dependencies) graph.setEdge(dep, n.id);
const components = graphlib.alg.tarjan(graph);
const componentById = Object.fromEntries(components.flatMap(component => {
  const representative = component.slice().sort()[0];
  return component.map(id => [id, representative]);
}));
const expected = new Set(graph.edges()
  .map(({v, w}) => [componentById[v], componentById[w]])
  .filter(([a, b]) => a !== b)
  .map(([a, b]) => a + "~" + b));
const model = {
  dag: packages.map(n => ({
    ...n,
    component: componentById[n.id],
    critical: n.id === "app" ? fixture.expected.critical : [],
  })),
  projects: [],
  builds: {health: [], runs: []},
};
const dg = {root: "app", selected: "y", query: "", worker: "", status: "", duration: ""};
const context = {cbData: model, dagModel: null, dg, list: value => value, cbWorkers: () => []};
vm.runInNewContext(source.slice(source.indexOf("function dagIndex()"), source.indexOf("function dagLayout()")), context);
context.dagIndex();
let layout = context.dagFullLayout();
assert.equal(layout.nodes.length, components.length);
assert.deepEqual(new Set(layout.links.map(({a, b}) => a.id + "~" + b.id)), expected);
assert.equal(layout.nodes.find(n => n.id === "x").n.id, "y");
assert(layout.links.every(({a, b}) => a.x < b.x && a.rank < b.rank));
assert.equal(layout.links.filter(link => link.critical).length, 2);
assert.equal(new Set(layout.nodes.map(n => n.x + "~" + n.y)).size, components.length);
const isolates = layout.nodes.filter(n => n.n.id.startsWith("isolate"));
const connected = layout.nodes.filter(n => !n.n.id.startsWith("isolate"));
assert(Math.min(...isolates.map(n => n.x)) > Math.max(...connected.map(n => n.x)) + 196);
assert(layout.width / layout.height >= 1.2 && layout.width / layout.height <= 1.8);
dg.query = "missing-package";
layout = context.dagFullLayout();
assert.equal(layout.nodes.length, 0);
assert.equal(layout.links.length, 0);
assert.equal(layout.width, 0);
assert.equal(layout.height, 0);
console.log("Full DAG verified against Graphlib for", packages.length, "packages");
