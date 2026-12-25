/** 🧮️ A second interpreter of functions, loops and node errors, written only to check the Rust evaluators against the shared cases. */
import { expect, test } from "bun:test";
import fixture from "./🧫️fixtures/🔣️.json";

type Value = unknown;
type Dict = Record<string, Value>;
type Node = { id: string; kind: string; params: Dict; tree?: Tree };
type Tree = { nodes: Node[]; edges: string[][] };
type Walk = { outputs: Map<string, Dict>; inputs: Map<string, Dict>; parked: Set<string> };

class Refused extends Error {}

/** 💤️ The answers that are quiet because a node is disabled: passed on as they are, never caught and never an item failure. */
const quiet = new WeakSet<object>();

const isDict = (value: Value): value is Dict => typeof value === "object" && value !== null && !Array.isArray(value);
const scalar = (value: Value): Value => (isDict(value) ? value["value"] : value);
const failure = (output: Dict): string | undefined => {
  const size = Object.keys(output).length;
  return typeof output["error"] === "string" && (size === 1 || (size === 2 && "source" in output)) ? output["error"] : undefined;
};
const channel = (node: Node): string => (node.params["channel"] as string | undefined) ?? node.id;
const declaresList = (node: Node): boolean => String(node.params["operators"] ?? "").split(",").some((entry) => entry.trim() === "list");
const boundaries = (tree: Tree, kind: string): Node[] => tree.nodes.filter((node) => node.kind === kind);
const pick = (source: Dict, keys: string[]): Dict => Object.fromEntries(keys.filter((key) => key in source).map((key) => [key, source[key]]));

const operators: Record<string, (input: Dict) => Dict> = {
  "math.add": (input) => ({ sum: number(input, "a") + number(input, "b") }),
  "math.less": (input) => ({ less: number(input, "a") < number(input, "b") }),
  "ext.double": (input) => ({ sum: number(input, "a") * 2 }),
  "test.keys": (input) => ({ sum: Object.keys(input).length }),
  "test.fail": () => {
    throw new Error("invalid input: boom");
  },
  "test.try": (input) => ({ sum: isFailure(input["value"]) ? input["fallback"] : input["value"] }),
  "test.isError": (input) => ({ sum: isFailure(input["value"]) }),
  "test.message": (input) => ({ sum: isFailure(input["value"]) ? (input["value"] as Dict)["message"] : "" }),
};
const catching: Record<string, string> = { "test.try": "value", "test.isError": "value", "test.message": "value" };
const isFailure = (value: Value): boolean => isDict(value) && value["$schema"] === "error";
const caught = (from: string, source: Dict, message: string): Dict => {
  const origin = typeof source["source"] === "string" ? source["source"] : undefined;
  const prefix = `node \`${origin}\` failed: `;
  return { $schema: "error", message: origin !== undefined && message.startsWith(prefix) ? message.slice(prefix.length) : message, source: origin ?? from };
};
function number(input: Dict, key: string): number {
  const value = scalar(input[key]);
  if (typeof value !== "number") throw new Error(`missing input: ${key}`);
  return value;
}

/** ✂️ `message` with its middle left out once it outgrows its two kept ends of 240 bytes. */
function bounded(message: string): string {
  const bytes = new TextEncoder().encode(message);
  if (bytes.length <= 480) return message;
  const continues = (at: number) => (bytes[at]! & 0xc0) === 0x80;
  let head = 240;
  let tail = bytes.length - 240;
  while (continues(head)) head -= 1;
  while (continues(tail)) tail += 1;
  return `${new TextDecoder().decode(bytes.slice(0, head))} … ${new TextDecoder().decode(bytes.slice(tail))}`;
}

function order(tree: Tree): Node[] {
  const byId = new Map(tree.nodes.map((node) => [node.id, node]));
  for (const [from, to] of tree.edges) for (const end of [from!, to!]) if (!byId.has(end)) throw new Refused(`wire connects unknown node \`${end}\``);
  const waiting = new Map(tree.nodes.map((node) => [node.id, tree.edges.filter((edge) => edge[1] === node.id).length]));
  const sorted: Node[] = [];
  let ready = tree.nodes.filter((node) => waiting.get(node.id) === 0).map((node) => node.id);
  while (ready.length > 0) {
    const next: string[] = [];
    for (const id of [...ready].sort()) {
      sorted.push(byId.get(id)!);
      for (const [from, to] of tree.edges) {
        if (from !== id) continue;
        waiting.set(to!, waiting.get(to!)! - 1);
        if (waiting.get(to!) === 0) next.push(to!);
      }
    }
    ready = next;
  }
  if (sorted.length !== tree.nodes.length) throw new Refused(`cycle among nodes ${tree.nodes.filter((node) => !sorted.includes(node)).map((node) => node.id).sort().join(", ")}`);
  return sorted;
}

class Interpreter {
  pending = new Set<string>();
  constructor(private root: Tree, private cache: Map<string, Dict>, private forbidden: boolean) {}

  walk(tree: Tree, body: Dict | undefined, depth: number): Walk {
    const walk: Walk = { outputs: new Map(), inputs: new Map(), parked: new Set() };
    for (const node of order(tree)) this.node(tree, node, walk, body, depth);
    return walk;
  }

  private node(tree: Tree, node: Node, walk: Walk, body: Dict | undefined, depth: number): void {
    const wires = tree.edges.filter((edge) => edge[1] === node.id);
    let input: Dict = {};
    let refused: Dict | undefined;
    if (node.params["$disabled"] === true) {
      const output = { error: `node \`${node.id}\` is disabled`, source: node.id };
      quiet.add(output);
      walk.inputs.set(node.id, {});
      return void walk.outputs.set(node.id, output);
    }
    for (const [from, , fromPort = "", toPort = ""] of wires) {
      if (walk.parked.has(from!)) return void walk.parked.add(node.id);
      const source = walk.outputs.get(from!)!;
      const message = failure(source);
      if (message !== undefined && !quiet.has(source) && catching[node.kind] === toPort) {
        input[toPort] = caught(from!, source, message);
        continue;
      }
      if (message !== undefined) refused = "source" in source ? source : { error: `node \`${from}\` failed: ${message}`, source: from };
      else if (fromPort !== "" && fromPort !== "out" && !(fromPort in source)) refused = { error: `node \`${from}\` has no channel \`${fromPort}\``, source: from };
      if (refused) break;
      const keys = Object.keys(source);
      const value = fromPort === "" || Array.isArray(source) ? source : fromPort in source ? source[fromPort] : keys.length === 1 ? source[keys[0]!] : source;
      if (toPort !== "") input[toPort] = value;
      else if (isDict(value)) input = { ...input, ...value };
    }
    walk.inputs.set(node.id, refused ? {} : input);
    const done = (output: Dict): void => void walk.outputs.set(node.id, output);
    if (body && node.kind === "input") {
      const name = channel(node);
      if (!(name in body)) return done({ error: `missing input \`${name}\`` });
      const value = body[name];
      return done(isDict(value) ? value : Array.isArray(value) ? (value as unknown as Dict) : { value });
    }
    if (refused) return done(refused);
    const wired = new Set(wires.map((edge) => edge[3]));
    const literal = Object.fromEntries(Object.entries(node.params).filter(([key]) => !wired.has(key) && (key === "$schema" || !key.startsWith("$"))));
    if (node.kind === "input" || node.kind === "output") return done({ ...input, ...literal });
    if (node.tree || node.kind === "call") return this.invoke(node, input, literal, walk, depth);
    const merged = { ...input, ...literal };
    const key = `${node.kind} ${JSON.stringify(Object.entries(merged).sort())}`;
    let output = this.cache.get(key);
    if (!output) {
      if (node.kind === "ext.double") {
        this.pending.add(key);
        return void walk.parked.add(node.id);
      }
      if (node.kind === "test.fail" && this.forbidden) throw new Error("a body that must not run was evaluated");
      try {
        output = operators[node.kind]!(merged);
      } catch (error) {
        output = { error: (error as Error).message };
      }
    }
    done(output);
  }

  private find(name: string, tree: Tree = this.root): Tree | undefined {
    for (const node of tree.nodes) if (node.tree && node.id === name) return node.tree;
    for (const node of tree.nodes) {
      const found = node.tree && this.find(name, node.tree);
      if (found) return found;
    }
    return undefined;
  }

  private invoke(node: Node, wired: Dict, literal: Dict, walk: Walk, depth: number): void {
    const done = (output: Dict): void => void walk.outputs.set(node.id, output);
    const fail = (error: string): void => done({ error: bounded(error) });
    const name = String(node.params["function"] ?? "");
    const tree = node.tree ?? this.find(name);
    const mode = String(node.params["mode"] ?? "once");
    const ports = tree ? boundaries(tree, "input").map(channel) : [];
    const accepted = (key: string): boolean =>
      key === "when" || key === "otherwise" || (mode === "filter" ? key === "items" || (key !== "item" && key !== "index" && ports.includes(key)) : mode === "fold" ? key === "items" || key === "state" || (key !== "item" && key !== "index" && ports.includes(key)) : ports.includes(key));
    const input = { ...wired, ...Object.fromEntries(Object.entries(literal).filter(([key]) => tree && accepted(key))) };
    if (!tree) return fail(`unknown function \`${name}\``);
    if (!["once", "each", "filter", "fold", "repeat"].includes(mode)) return fail(`unknown mode \`${mode}\``);
    if (node.tree && Object.keys(input).length === 0 && ports.length > 0) return done({});
    if (depth >= 256) return fail("recursion is deeper than 256");
    const maximum = node.params["maximum"] ?? 1000;
    if (mode === "repeat" && !(Number.isInteger(maximum) && (maximum as number) >= 1 && (maximum as number) <= 1_000_000)) return fail("`maximum` expects a whole number from 1 to 1000000");
    const results = boundaries(tree, "output").map(channel);
    const named = mode === "filter" ? ["kept", "rejected"] : mode === "fold" ? ["state", "history"] : results.filter((result) => mode !== "repeat" || result !== "again");
    if ("when" in input) {
      const when = scalar(input["when"]);
      if (typeof when !== "boolean") return fail("`when` expects a boolean");
      if (!when) return done("otherwise" in input ? Object.fromEntries(named.map((result) => [result, input["otherwise"]])) : {});
    }

    type Answer = { values: Dict } | { failed: Dict; message: string } | "parked";
    const run = (body: Dict): Answer => {
      const child = this.walk(tree, body, depth + 1);
      if (child.parked.size > 0) return "parked";
      const values: Dict = {};
      for (const boundary of boundaries(tree, "output")) {
        const output = child.outputs.get(boundary.id)!;
        const message = failure(output);
        if (message !== undefined) return { failed: output, message };
        const entries = Object.values(child.inputs.get(boundary.id)!);
        if (entries.length === 0) return { failed: { error: `missing output \`${channel(boundary)}\`` }, message: `missing output \`${channel(boundary)}\`` };
        values[channel(boundary)] = entries.length === 1 ? entries[0] : child.inputs.get(boundary.id);
      }
      return { values };
    };
    const park = (): void => void walk.parked.add(node.id);

    if (mode === "once") {
      const answer = run(pick(input, ports));
      if (answer === "parked") return park();
      return done("values" in answer ? answer.values : answer.failed);
    }
    if (mode === "each") {
      let runs = 0;
      let parked = false;
      const map = (current: Dict, level: number, place: string): Dict | string => {
        const mapped = boundaries(tree, "input").filter((port) => !declaresList(port) && Array.isArray(current[channel(port)])).map(channel);
        const lengths = mapped.map((port) => (current[port] as Value[]).length);
        const rows = mapped.length === 0 ? 1 : lengths.includes(0) ? 0 : Math.max(...lengths);
        if (runs + rows > 65536) return "a node maps at most 65536 items";
        const columns: Record<string, Value[]> = Object.fromEntries(results.map((result) => [result, []]));
        for (let row = 0; row < rows; row++) {
          const body = pick(current, ports);
          for (const port of mapped) {
            const list = current[port] as Value[];
            body[port] = list[Math.min(row, list.length - 1)];
          }
          const nested = boundaries(tree, "input").some((port) => !declaresList(port) && Array.isArray(body[channel(port)]));
          const inner = `${place}item ${row}: `;
          if (nested) {
            if (level >= 8) return `${inner}lists are mapped at most 8 levels deep`;
            const answer = map(body, level + 1, inner);
            if (typeof answer === "string" || quiet.has(answer)) return answer;
            for (const result of results) columns[result]![row] = answer[result];
            continue;
          }
          runs += 1;
          const answer = run(body);
          if (answer === "parked") parked = true;
          else if ("failed" in answer) return quiet.has(answer.failed) ? answer.failed : `${inner}${answer.message}`;
          else for (const result of results) columns[result]![row] = answer.values[result];
        }
        return columns;
      };
      const answer = map(input, 1, "");
      if (typeof answer === "string") return fail(answer);
      return parked ? park() : done(answer);
    }
    if (mode === "repeat") {
      let state = pick(input, ports);
      for (let round = 1; ; round++) {
        const answer = run(state);
        if (answer === "parked") return park();
        if ("failed" in answer) return fail(`round ${round}: ${answer.message}`);
        const { again, ...values } = answer.values;
        const counted = !results.includes("again");
        const asked = counted ? round < (maximum as number) : scalar(again);
        if (typeof asked !== "boolean") return fail(`round ${round}: \`again\` expects a boolean`);
        if (!asked) return done(values);
        if (round === maximum) return fail(`repeat did not finish within ${maximum} rounds`);
        state = { ...state, ...pick(values, ports) };
      }
    }
    if (mode === "fold" && !("state" in input)) return fail("missing input `state`");
    if (!("items" in input)) return fail("missing input `items`");
    const items = input["items"];
    if (!Array.isArray(items)) return fail("`items` expects a list");
    const constant = pick(input, ports.filter((port) => port !== "item" && port !== "index" && port !== "items" && !(mode === "fold" && port === "state")));
    const kept: Value[] = [];
    const rejected: Value[] = [];
    const history: Value[] = [];
    let state = input["state"];
    let parked = false;
    for (const [index, item] of items.entries()) {
      const answer = run({ ...constant, ...(mode === "fold" ? { state } : {}), item, index: { value: index } });
      if (answer === "parked") {
        if (mode === "fold") return park();
        parked = true;
        continue;
      }
      if ("failed" in answer) return fail(`item ${index}: ${answer.message}`);
      if (mode === "fold") {
        if (!("state" in answer.values)) return fail(`item ${index}: missing output \`state\``);
        state = answer.values["state"];
        history.push(state);
        continue;
      }
      const keep = scalar(answer.values["keep"]);
      if (typeof keep !== "boolean") return fail(`item ${index}: \`keep\` expects a boolean`);
      (keep ? kept : rejected).push(item);
    }
    if (parked) return park();
    return done(mode === "filter" ? { kept, rejected } : { state, history });
  }
}

type Case = Tree & { id: string; expect: Record<string, Dict>; refused?: string; waves?: number[]; forbidFail?: boolean };

for (const row of fixture.cases as unknown as Case[]) {
  test(`functions agree with the reference interpreter: ${row.id}`, () => {
    const cache = new Map<string, Dict>();
    const pass = (): [Interpreter, Walk] => {
      const interpreter = new Interpreter(row, cache, row.forbidFail === true);
      return [interpreter, interpreter.walk(row, undefined, 0)];
    };
    if (row.refused !== undefined) return void expect(pass).toThrow(row.refused);
    const waves: number[] = [];
    let [interpreter, walk] = pass();
    while (interpreter.pending.size > 0) {
      waves.push(interpreter.pending.size);
      for (const key of interpreter.pending) cache.set(key, operators["ext.double"]!(Object.fromEntries(JSON.parse(key.slice(key.indexOf(" ") + 1)))));
      [interpreter, walk] = pass();
    }
    if (row.waves !== undefined) expect([...waves, 0]).toEqual(row.waves);
    for (const [id, output] of Object.entries(row.expect)) expect(walk.outputs.get(id)).toEqual(output);
  });
}
