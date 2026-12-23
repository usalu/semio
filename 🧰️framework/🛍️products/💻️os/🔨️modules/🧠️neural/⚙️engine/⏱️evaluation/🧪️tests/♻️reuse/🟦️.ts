/** ♻️ A second reading of the reuse rule, ordered with Graphlib, that counts the dispatches of the shared cases and checks them against cold runs. */
import { expect, test } from "bun:test";
import { Graph, alg } from "graphlib";
import fixture from "./🧫️fixtures/🔣️.json";

type Dict = Record<string, unknown>;
type Node = { id: string; kind: string; params: Dict; tree?: Tree };
type Tree = { nodes: Node[]; edges: string[][] };
type Result = { inputs: Dict; outputs: Dict };
type Run = Partial<Tree> & { evaluated: number; dirty?: string[]; changed?: number };
type Previous = { tree: Tree; produced: Map<string, Result> };
type Counter = { evaluated: number };

const behaviour = new Map(fixture.operators.map((operator) => [operator.id, operator.behaviour]));
const isDict = (value: unknown): value is Dict => typeof value === "object" && value !== null && !Array.isArray(value);
const failed = (output: Dict): boolean => "error" in output && Object.keys(output).every((key) => key === "error" || key === "source");

function walk(tree: Tree, counter: Counter, body?: Dict, previous?: Previous, dirty: string[] = []): Map<string, Result> {
  const graph = new Graph({ directed: true });
  for (const node of tree.nodes) graph.setNode(node.id);
  for (const [from, to] of tree.edges) graph.setEdge(from!, to!);
  const byId = new Map(tree.nodes.map((node) => [node.id, node]));
  const produced = new Map<string, Result>();
  for (const id of alg.topsort(graph)) {
    const node = byId.get(id)!;
    const input: Dict = {};
    let refused: Dict | undefined;
    const wires = tree.edges.filter((edge) => edge[1] === id);
    for (const [from, , fromPort, toPort] of wires) {
      const source = produced.get(from!)!.outputs;
      if (failed(source)) refused ??= { error: `node \`${from}\` failed: ${source["error"]}`, source: from };
      else input[toPort!] = fromPort! in source ? source[fromPort!] : Object.values(source)[0];
    }
    const wired = new Set(wires.map((edge) => edge[3]));
    const assembled = refused ? {} : { ...input, ...Object.fromEntries(Object.entries(node.params).filter(([key]) => !wired.has(key))) };
    produced.set(id, { inputs: assembled, outputs: refused ?? share(node, assembled, previous, dirty) ?? answer(node, assembled, counter, body) });
  }
  return produced;
}

function share(node: Node, input: Dict, previous: Previous | undefined, dirty: string[]): Dict | undefined {
  if (!previous || dirty.includes(node.id) || node.kind === "input" || node.kind === "output") return undefined;
  const former = previous.tree.nodes.find((candidate) => candidate.id === node.id);
  const last = previous.produced.get(node.id);
  if (!former || !last || former.kind !== node.kind || failed(last.outputs)) return undefined;
  return Bun.deepEquals(last.inputs, input, true) && Bun.deepEquals(former.tree, node.tree, true) ? last.outputs : undefined;
}

function answer(node: Node, input: Dict, counter: Counter, body?: Dict): Dict {
  if (body && node.kind === "input") {
    const value = body[node.params["channel"] as string];
    return isDict(value) ? value : { value };
  }
  if (node.kind === "input" || node.kind === "output") return input;
  if (node.tree) {
    const inner = walk(node.tree, counter, input);
    return Object.fromEntries(node.tree.nodes.filter((boundary) => boundary.kind === "output").map((boundary) => {
      const received = inner.get(boundary.id)!.inputs;
      const values = Object.entries(received).filter(([key]) => key !== "channel");
      return [boundary.params["channel"] as string, values.length === 1 ? values[0]![1] : received];
    }));
  }
  counter.evaluated += 1;
  const operator = behaviour.get(node.kind);
  return operator === "fail" ? { error: "invalid input: boom" } : { seen: operator === "constant" ? {} : input };
}

function source(count: number | undefined, run: Run): Tree {
  if (count === undefined) return { nodes: run.nodes!, edges: run.edges! };
  return { nodes: Array.from({ length: count }, (_, index) => ({ id: `n${index}`, kind: "test.echo", params: { v: index + (run.changed === index ? count : 0) } })), edges: [] };
}

for (const row of fixture.cases as { id: string; independent?: number; runs: Run[] }[]) {
  test(row.id, () => {
    let previous: Previous | undefined;
    for (const run of row.runs) {
      const tree = source(row.independent, run);
      const counter = { evaluated: 0 };
      const produced = walk(tree, counter, undefined, previous, run.dirty);
      expect(counter.evaluated).toBe(run.evaluated);
      expect(produced).toEqual(walk(tree, { evaluated: 0 }));
      previous = { tree, produced };
    }
  });
}
