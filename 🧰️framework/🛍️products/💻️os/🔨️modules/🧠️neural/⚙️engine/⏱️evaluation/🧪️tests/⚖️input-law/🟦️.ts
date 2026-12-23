/** ⚖️ A second reading of the node input law, written from its rules and checked against the shared cases with Graphlib ordering and Ajv list checks. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Graph, alg } from "graphlib";
import fixture from "./🧫️fixtures/🔣️.json";

type Dict = Record<string, unknown>;
type Channel = { name: string; default?: unknown; cardinality?: string };
type Operator = { id: string; behaviour: string; inputs: Channel[]; variadic?: { slot: string }; schemas?: string[] };
type Node = { id: string; kind: string; params: Dict; tree?: Tree };
type Tree = { nodes: Node[]; edges: string[][] };
type Result = { inputs: Dict; outputs: Dict };

const operators = new Map((fixture.operators as Operator[]).map((operator) => [operator.id, operator]));
const ajv = new Ajv({ allowUnionTypes: true });
const isDict = (value: unknown): value is Dict => typeof value === "object" && value !== null && !Array.isArray(value);
const schemaOf = (value: unknown): string => (Array.isArray(value) ? "list" : isDict(value) && typeof value["$schema"] === "string" ? value["$schema"] : "");
const failureOf = (output: Dict): string | undefined => (typeof output["error"] === "string" && Object.keys(output).every((key) => key === "error" || key === "source") ? output["error"] : undefined);
const literals = (node: Node, wired: Set<string>): Dict => Object.fromEntries(Object.entries(node.params).filter(([key]) => !wired.has(key) && (key === "$schema" || !key.startsWith("$"))));

function listRefusal(channel: Channel, value: unknown): string | undefined {
  const cardinality = channel.cardinality ?? "!";
  if (value === undefined || cardinality === "!" || cardinality === "?") return undefined;
  if (!Array.isArray(value)) return `cardinality violation: channel ${channel.name} expects a list dictionary`;
  const bounds = cardinality === "*" ? {} : cardinality === "+" ? { minItems: 1 } : { minItems: Number(cardinality), maxItems: Number(cardinality) };
  if (!ajv.validate({ type: "array", ...bounds }, value)) return `cardinality violation: channel ${channel.name} cardinality ${cardinality} rejects count ${value.length}`;
  const bare = value.findIndex((item) => !ajv.validate({ type: ["object", "array"] }, item));
  if (bare >= 0) return `heterogeneous list: list item ${bare} is not a dictionary`;
  const other = value.find((item) => schemaOf(item) !== schemaOf(value[0]));
  return other === undefined ? undefined : `heterogeneous list: list mixes schema ${schemaOf(value[0])} and ${schemaOf(other)}`;
}

function assemble(node: Node, wires: string[][], produced: Map<string, Result>): { input: Dict; refused?: Dict } {
  const operator = node.tree ? undefined : operators.get(node.kind);
  const input: Dict = {};
  const slot: Dict = {};
  for (const [from, , fromPort, toPort] of wires) {
    const source = produced.get(from!)!.outputs;
    const message = failureOf(source);
    if (message !== undefined) return { input: {}, refused: "source" in source ? source : { error: `node \`${from}\` failed: ${message}`, source: from } };
    if (fromPort !== "" && fromPort !== "out" && !(fromPort! in source)) return { input: {}, refused: { error: `node \`${from}\` has no channel \`${fromPort}\``, source: from } };
    const value = fromPort === "" ? source : fromPort! in source ? source[fromPort!] : Object.keys(source).length === 1 && !("$schema" in source) ? Object.values(source)[0] : source;
    if (operator?.variadic) slot[toPort || "0"] = value;
    else if (toPort !== "") input[toPort!] = value;
    else if (isDict(value)) Object.assign(input, value);
  }
  if (operator?.variadic && Object.keys(slot).length > 0) input[operator.variadic.slot] = slot;
  for (const channel of operator?.inputs ?? []) if (!(channel.name in input) && channel.default !== undefined) input[channel.name] = channel.default;
  if (operator && !operator.variadic) {
    for (const channel of operator.inputs) {
      const refusal = listRefusal(channel, input[channel.name]);
      if (refusal) return { input: {}, refused: { error: refusal } };
    }
  }
  return { input };
}

function walk(tree: Tree, body?: Dict): Map<string, Result> {
  const graph = new Graph({ directed: true });
  for (const node of tree.nodes) graph.setNode(node.id);
  for (const [from, to] of tree.edges) graph.setEdge(from!, to!);
  const byId = new Map(tree.nodes.map((node) => [node.id, node]));
  const produced = new Map<string, Result>();
  for (const id of alg.topsort(graph)) {
    const node = byId.get(id)!;
    const wires = tree.edges.filter((edge) => edge[1] === id);
    const { input, refused } = assemble(node, wires, produced);
    const literal = literals(node, new Set(wires.map((edge) => edge[3]!).filter((port) => port !== "")));
    produced.set(id, { inputs: input, outputs: refused ?? answer(node, input, literal, body) });
  }
  return produced;
}

function answer(node: Node, input: Dict, literal: Dict, body?: Dict): Dict {
  if (body && node.kind === "input") {
    const value = body[(node.params["channel"] as string | undefined) ?? node.id];
    return isDict(value) ? value : { value };
  }
  const merged = { ...input, ...literal };
  if (node.kind === "input" || node.kind === "output") return merged;
  if (node.tree) {
    const inner = walk(node.tree, merged);
    return Object.fromEntries(node.tree.nodes.filter((boundary) => boundary.kind === "output").map((boundary) => {
      const received = inner.get(boundary.id)!.inputs;
      const values = Object.values(received);
      return [boundary.params["channel"] as string, values.length === 1 ? values[0] : received];
    }));
  }
  const operator = operators.get(node.kind);
  if (!operator) return { error: `unknown kind: ${node.kind}` };
  const signature = operator.inputs.map((channel) => schemaOf(merged[channel.name]));
  if (operator.schemas && !operator.schemas.every((schema, index) => signature[index] === schema)) return { error: `invalid input: no implementation for ${node.kind}(${signature.join(", ")})` };
  return operator.behaviour === "fail" ? { error: "invalid input: boom" } : { seen: merged };
}

for (const row of fixture.cases) {
  test(row.id, () => {
    const produced = walk({ nodes: row.nodes as Node[], edges: row.edges });
    for (const [id, expected] of Object.entries(row.expect)) expect(produced.get(id)).toEqual(expected as Result);
  });
}
