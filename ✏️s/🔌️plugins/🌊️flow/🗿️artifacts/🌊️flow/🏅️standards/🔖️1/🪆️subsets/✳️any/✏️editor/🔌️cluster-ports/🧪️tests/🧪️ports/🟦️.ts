import { createHash } from "node:crypto";
import { expect, test } from "bun:test";
import corpus from "../🧫️fixtures/🧫️ports/🔣️.json";

type Params = Record<string, any>;
type Wire = [string, string, string, string];
type Cluster = { params: Params; nodes: Record<string, { kind: string; params: Params }>; wires: Wire[]; outer: { in: string[]; out: string[] } };
type Change = { field: string; value?: string; seed?: string };

const RESERVED = ["item", "index", "state", "keep", "again"];
const replicaId = (seed: string, stem: string) => `${stem}_${createHash("sha256").update(`${seed}\0${stem}`).digest("hex").slice(0, 10)}`;
const freeId = (id: string, taken: (id: string) => boolean) => {
  if (!taken(id)) return id;
  let serial = 2;
  while (taken(`${id}_${serial}`)) serial += 1;
  return `${id}_${serial}`;
};

const ports = (cluster: Cluster, side: "input" | "output") =>
  Object.entries(cluster.nodes)
    .filter(([, node]) => node.kind === side)
    .map(([node, { params }], at) => ({ node, id: String(params.channel ?? node), name: String(params.label ?? params.channel ?? node), list: String(params.operators ?? "").split(",").includes("list"), order: Number(params.order ?? at) }))
    .sort((left, right) => left.order - right.order || (left.node < right.node ? -1 : 1));

const addNode = (cluster: Cluster, id: string, kind: string, params: Params) => {
  const free = freeId(id, (candidate) => candidate in cluster.nodes);
  cluster.nodes[free] = { kind, params };
  return free;
};
const addPort = (cluster: Cluster, side: "input" | "output", channel: string, name: string) => {
  const order = Math.max(0, ...ports(cluster, side).map((port) => port.order + 1));
  return addNode(cluster, `${side === "input" ? "__in_" : "__out_"}${channel}`, side, { channel, operators: "dictionary", order, ...(name === channel ? {} : { label: name }) });
};
const ensure = (cluster: Cluster, side: "input" | "output", channel: string) => {
  const known = ports(cluster, side).find((port) => port.id === channel);
  return known ? { node: known.node, added: false } : { node: addPort(cluster, side, channel, channel), added: true };
};
const connect = (cluster: Cluster, from: string, fromPort: string, to: string) => {
  cluster.wires = [...cluster.wires.filter((wire) => wire[2] !== to || wire[3] !== ""), [from, fromPort, to, ""]];
};
const wired = (cluster: Cluster, node: string) => cluster.wires.some((wire) => wire[2] === node);
const constant = (cluster: Cluster, to: string, id: string, value: boolean) => connect(cluster, addNode(cluster, id, "logic.not", { boolean: !value }), "booleanOut", to);

function setMode(cluster: Cluster, mode: string) {
  cluster.params.mode = mode;
  const added: string[] = [];
  const input = (channel: string) => {
    const port = ensure(cluster, "input", channel);
    if (port.added) added.push(channel);
    return port.node;
  };
  const passState = () => {
    const state = input("state");
    const result = ensure(cluster, "output", "state").node;
    if (!wired(cluster, result)) connect(cluster, state, "", result);
  };
  if (mode === "filter") {
    input("item");
    input("index");
    const keep = ensure(cluster, "output", "keep").node;
    if (!wired(cluster, keep)) constant(cluster, keep, "__keep_all", true);
  }
  if (mode === "fold") {
    passState();
    input("item");
    input("index");
  }
  if (mode === "repeat") {
    const inputs = ports(cluster, "input");
    if (!ports(cluster, "output").some((output) => output.id !== "again" && inputs.some((port) => port.id === output.id))) passState();
    const again = ensure(cluster, "output", "again").node;
    if (!wired(cluster, again)) constant(cluster, again, "__again_never", false);
  }
  if (mode === "each") {
    if (!ports(cluster, "input").length) input("item");
    if (!ports(cluster, "output").length) connect(cluster, ports(cluster, "input")[0]!.node, "", addPort(cluster, "output", "result", "result"));
  }
  const start = (key: string, value: unknown) => {
    if (!(key in cluster.params) && !cluster.outer.in.includes(key)) cluster.params[key] = value;
  };
  if (mode === "filter" || mode === "fold") start("items", { $schema: "list" });
  if (mode === "fold") start("state", 0);
  else added.filter((channel) => mode !== "filter" || (channel !== "item" && channel !== "index")).forEach((channel) => start(channel, 0));
}

function apply(base: Cluster, { field, value = "", seed = "" }: Change): Cluster {
  const cluster = structuredClone(base);
  if (field === "mode") {
    setMode(cluster, value);
    return cluster;
  }
  const [, change, side, ...rest] = field.split(":") as [string, string, "input" | "output", ...string[]];
  const known = ports(cluster, side);
  const port = known.find((entry) => entry.id === rest.join(":"))!;
  if (change === "add") {
    let name = value.trim();
    for (let serial = 1; !name; serial += 1) if (!known.some((entry) => entry.name === `${side}${serial}` || entry.id === `${side}${serial}`)) name = `${side}${serial}`;
    if (known.some((entry) => entry.name === name)) return cluster;
    const free = (id: string) => known.every((entry) => entry.id !== id);
    const paired = ports(cluster, side === "input" ? "output" : "input").find((entry) => entry.name === name && free(entry.id))?.id;
    const channel = RESERVED.includes(name) && free(name) ? name : (paired ?? replicaId(seed, "port"));
    const node = addPort(cluster, side, channel, name);
    const inputs = ports(base, "input");
    const source = inputs.find((entry) => entry.id === channel) ?? inputs[0];
    if (side === "output" && source) connect(cluster, source.node, "", node);
  }
  if (change === "rename") {
    const params = cluster.nodes[port.node]!.params;
    if (value === port.id) delete params.label;
    else params.label = value;
  }
  if (change === "type") cluster.nodes[port.node]!.params.operators = value === "list" ? "dictionary,list" : "dictionary";
  if (change === "move") {
    const order = known.filter((entry) => entry.id !== port.id);
    order.splice(Math.min(Number(value), order.length), 0, port);
    order.forEach((entry, position) => (cluster.nodes[entry.node]!.params.order = position));
  }
  if (change === "remove") {
    delete cluster.nodes[port.node];
    cluster.wires = cluster.wires.filter((wire) => wire[0] !== port.node && wire[2] !== port.node);
    const end = side === "input" ? "in" : "out";
    cluster.outer[end] = cluster.outer[end].filter((channel) => channel !== port.id);
    if (side === "input") delete cluster.params[port.id];
  }
  return cluster;
}

/** 🤝️ Two replicas edit the same base: whatever each changed is replayed on it, the later one winning where both changed one thing. */
function merge(base: Cluster, edits: readonly Cluster[]): Cluster {
  const result = structuredClone(base);
  for (const edit of edits) {
    for (const id of Object.keys(base.nodes)) if (!(id in edit.nodes)) delete result.nodes[id];
    for (const [id, node] of Object.entries(edit.nodes)) if (JSON.stringify(base.nodes[id]) !== JSON.stringify(node)) result.nodes[id] = structuredClone(node);
    for (const wire of edit.wires) {
      if (base.wires.some((held) => JSON.stringify(held) === JSON.stringify(wire))) continue;
      result.wires = [...result.wires.filter((held) => held[2] !== wire[2] || held[3] !== wire[3]), wire];
    }
    for (const [key, value] of Object.entries(edit.params)) if (JSON.stringify(base.params[key]) !== JSON.stringify(value)) result.params[key] = value;
    for (const end of ["in", "out"] as const) result.outer[end] = result.outer[end].filter((channel) => !base.outer[end].includes(channel) || edit.outer[end].includes(channel));
  }
  result.wires = result.wires.filter((wire) => wire[0] in result.nodes && wire[2] in result.nodes);
  return result;
}

const seen = (cluster: Cluster) => ({
  inputs: ports(cluster, "input").map((port) => [port.id, port.name, port.list]),
  outputs: ports(cluster, "output").map((port) => [port.id, port.name, port.list]),
  wires: cluster.wires.map(([from, fromPort, to, toPort]) => `${from}.${fromPort}>${to}.${toPort}`).sort(),
  outer: cluster.outer,
  params: cluster.params,
});

for (const entry of corpus.cases) {
  test(entry.name, () => {
    const base = corpus.clusters[entry.cluster as keyof typeof corpus.clusters] as unknown as Cluster;
    const edits = (entry.replicas as Change[][]).map((changes) => changes.reduce(apply, base));
    expect(seen(edits.length === 1 ? edits[0]! : merge(base, edits))).toEqual(entry.expect as never);
  });
}
