import { expect, test } from "bun:test";
import { applyPatch } from "fast-json-patch";
import { Graph } from "graphlib";
import corpus from "../🧫️fixtures/🧫️graph-authoring/🔣️.json";

const graph = () => {
  const built = new Graph({ directed: true, multigraph: true });
  for (const node of corpus.content.nodes) built.setNode(node.id);
  for (const edge of corpus.content.edges) built.setEdge(edge.from.node, edge.to.node, edge.id, edge.id);
  return built;
};
const induced = (select: readonly string[]) => {
  const built = graph().filterNodes((id) => select.includes(id));
  const order = (ids: readonly string[], wanted: readonly string[]) => ids.filter((id) => wanted.includes(id));
  return {
    nodes: order(corpus.content.nodes.map((node) => node.id), built.nodes()),
    edges: order(corpus.content.edges.map((edge) => edge.id), built.edges().map((edge) => edge.name!)),
  };
};

test("a copy is the induced subgraph of the selection", () => {
  for (const { id, select, nodes, edges } of corpus.copy) expect(induced(select), id).toEqual({ nodes, edges });
});

test("a paste keeps the shape of its copy under new ids", () => {
  const taken = new Set(corpus.content.nodes.map((node) => node.id));
  for (const { id, select, nodes, edges } of corpus.paste) {
    const copied = induced(select), renamed = new Map(copied.nodes.map((node, index) => [node, nodes[index]!.id]));
    expect(nodes.every((node) => !taken.has(node.id)), id).toBe(true);
    expect(edges.map((edge) => [edge.from, edge.to]), id).toEqual(copied.edges.map((wire) => corpus.content.edges.find((edge) => edge.id === wire)!).map((edge) => [[renamed.get(edge.from.node), edge.from.port], [renamed.get(edge.to.node), edge.to.port]]));
    const offsets = copied.nodes.map((node, index) => {
      const source = corpus.content.nodes.find((known) => known.id === node)!.position;
      return [nodes[index]!.x - source.x, nodes[index]!.y - source.y];
    });
    expect(new Set(offsets.map(String)).size, id).toBe(1);
  }
});

test("an edited operator value is one patch of the node's parameter dictionary", () => {
  for (const { id, node, key, value, params } of corpus.values.filter((row) => row.params)) {
    const held = JSON.parse(corpus.content.nodes.find((known) => known.id === node)!.params.find((param) => param.key === "params")!.value) as Record<string, unknown>;
    const patch = value === null ? { op: "remove" as const, path: `/${key}` } : { op: "add" as const, path: `/${key}`, value };
    expect(applyPatch(held, [patch], true, false).newDocument, id).toEqual(params as Record<string, unknown>);
  }
});

test("a moved wire end leaves one wire in its new target port", () => {
  for (const { id, edge, to, edges } of corpus.reconnect) {
    if (!edges) continue;
    const wires = corpus.content.edges.filter((wire) => wire.id === edge || wire.to.node !== to[0] || wire.to.port !== to[1]).map((wire) => wire.id);
    expect(wires, id).toEqual(edges);
  }
});
