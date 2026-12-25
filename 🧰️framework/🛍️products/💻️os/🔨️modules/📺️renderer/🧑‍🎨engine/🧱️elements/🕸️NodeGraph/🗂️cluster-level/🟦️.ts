/** 🗂️ One level inside a cluster, built from the scene alone: the cluster's operators as nodes, its boundary channels as named input and output nodes, and the path back. The open path is view state of this surface; an edit made inside names that path and lands in the cluster body.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | NodeGraph}.
 */

import { widgetDisabled } from "../⌨️keymap/🟦️.ts";
import { type NodeGraphEdgeRecord, type NodeGraphNodeRecord, type NodeGraphOperatorRecord, type NodeGraphPortRecord, type NodeGraphScene } from "@semio-tech/framework";

type Json = Record<string, unknown>;
type Neuron = { readonly id: string; readonly kind: string; readonly params?: Json; readonly tree?: Tree | null };
type Wire = { readonly id: string; readonly from: string; readonly to: string; readonly fromPort: string; readonly toPort: string };
type Tree = { readonly neurons: readonly Neuron[]; readonly synapses: readonly Wire[] };
type Widget = Json & { readonly id: string; readonly kind: string };
type Position = { readonly x: number; readonly y: number };

export type ClusterCrumb = { readonly id: string; readonly name: string };
/** 🔢️ The instance shown of one level; `count` asks for that many instances from it on. */
export type ClusterPick = { readonly item: number; readonly round: number; readonly count?: number };
export type ClusterPage = { readonly item: number; readonly items: number; readonly round: number; readonly rounds: number; readonly more: boolean; readonly ready: number; readonly done: number; readonly total: number; readonly loading: boolean; readonly halted: boolean };
export type ClusterPortRow = { readonly id: string; readonly name: string; readonly list: boolean };
export type ClusterPorts = { readonly inputs: readonly ClusterPortRow[]; readonly outputs: readonly ClusterPortRow[] };
export type ClusterLevel = { readonly scene: NodeGraphScene; readonly crumbs: readonly ClusterCrumb[]; readonly page: ClusterPage | null; readonly ports: ClusterPorts };

const NODE_WIDTH = 160;
const NODE_HEADER = 40;
const PORT_ROW = 20;
const BOUNDARY_GAP = 220;

function parseObject(json: string | null | undefined): Json {
  try {
    const value = json ? (JSON.parse(json) as unknown) : null;
    return value && typeof value === "object" && !Array.isArray(value) ? (value as Json) : {};
  } catch {
    return {};
  }
}

const text = (value: unknown, fallback: string): string => (typeof value === "string" && value !== "" ? value : fallback);
const number = (value: unknown, fallback: number): number => (typeof value === "number" ? value : fallback);

/** 📍️ The places a cluster keeps for the cluster `id` inside it: its own entries are named `id/inner`. */
function nestedPlaces(layouts: Json, id: string): Json {
  return Object.fromEntries(Object.entries(layouts).filter(([key]) => key.startsWith(`${id}/`)).map(([key, value]) => [key.slice(id.length + 1), value]));
}

/** 🪜️ Separates the clusters a selected target sits in from each other and from its own id; the twin of the guest's `FLOW_LEVEL_SEPARATOR`. */
export const CLUSTER_LEVEL_SEPARATOR = "::";

/** ✅️ The part of a selection that sits at the level `path` leads to, without the level. */
export function levelSelection(selection: readonly string[] | undefined, path: readonly string[]): string[] {
  const prefix = path.map((id) => `${id}${CLUSTER_LEVEL_SEPARATOR}`).join("");
  return (selection ?? []).filter((id) => id.startsWith(prefix) && !id.slice(prefix.length).includes(CLUSTER_LEVEL_SEPARATOR)).map((id) => id.slice(prefix.length));
}

/** 🎯️ The view of a `size` surface that shows the nodes `ids`, centred; `null` when none of them is there. */
export function levelFocus(nodes: readonly NodeGraphNodeRecord[], ids: readonly string[], size: { readonly width: number; readonly height: number }, pad = 1.2): { readonly x: number; readonly y: number; readonly zoom: number } | null {
  const chosen = nodes.filter((node) => ids.includes(node.id));
  if (chosen.length === 0) return null;
  const left = Math.min(...chosen.map((node) => node.x - node.width / 2));
  const right = Math.max(...chosen.map((node) => node.x + node.width / 2));
  const top = Math.min(...chosen.map((node) => node.y - node.height / 2));
  const bottom = Math.max(...chosen.map((node) => node.y + node.height / 2));
  return { x: (left + right) / 2, y: (top + bottom) / 2, zoom: Math.min(size.width / (Math.max(right - left, 1) * pad), size.height / (Math.max(bottom - top, 1) * pad)) };
}

/** 🔢️ The values of the last evaluation inside the cluster at `path`: the rows of the published instance under their inner ids, and which instance that is. */
function levelRows(scene: NodeGraphScene, path: readonly string[]): { readonly rows: Json; readonly page: ClusterPage | null } {
  const parsed = parseObject(scene.evalJson);
  const channels = (parsed.version !== undefined && "channels" in parsed ? (parsed.channels ?? {}) : parsed) as Json;
  const prefix = `${path.join("/")}/`;
  const found = Object.entries(channels).flatMap(([key, row]) => (key.startsWith(prefix) && !key.slice(prefix.length).includes("/") ? [[key.slice(prefix.length), row] as const] : []));
  return { rows: Object.fromEntries(found.filter(([id]) => id !== "@")), page: (found.find(([id]) => id === "@")?.[1] as ClusterPage | undefined) ?? null };
}

/** 📚️ The instances a page request has published so far at the level `path` leads to, by item or round number, each with its rows under the inner ids. */
export function levelInstances(scene: NodeGraphScene, path: readonly string[]): { readonly index: number; readonly rows: Json }[] {
  const parsed = parseObject(scene.evalJson);
  const channels = (parsed.version !== undefined && "channels" in parsed ? (parsed.channels ?? {}) : parsed) as Json;
  const prefix = `${path.join("/")}/#`;
  const instances = new Map<number, Json>();
  for (const [key, row] of Object.entries(channels)) {
    const [index, id, ...deeper] = key.startsWith(prefix) ? key.slice(prefix.length).split("/") : [];
    if (id !== undefined && deeper.length === 0) instances.set(Number(index), { ...instances.get(Number(index)), [id]: row });
  }
  return [...instances].sort(([left], [right]) => left - right).map(([index, rows]) => ({ index, rows }));
}

/** 🔌️ The inputs or outputs of a cluster body in the order it shows them; twin of the guest's `cluster_ports`. */
export function boundaryPorts(tree: Tree, kind: "input" | "output"): ClusterPortRow[] {
  return tree.neurons
    .filter((neuron) => neuron.kind === kind)
    .map((neuron, at) => {
      const params = neuron.params ?? {};
      const id = text(params.channel, neuron.id);
      return { node: neuron.id, order: number(params.order, at), row: { id, name: text(params.label, id), list: text(params.operators, "").split(",").some((entry) => entry.trim() === "list") } };
    })
    .sort((left, right) => left.order - right.order || (left.node < right.node ? -1 : left.node > right.node ? 1 : 0))
    .map((entry) => entry.row);
}

/** ☎️ One function of the document: a cluster at any depth, the path that opens it and the contract its callers take. */
export type DocumentFunction = { readonly id: string; readonly name: string; readonly path: readonly string[]; readonly inputs: readonly ClusterPortRow[]; readonly outputs: readonly ClusterPortRow[] };

/** 🗃️ Every function of the document, outer before inner; twin of the guest's `document_functions`. */
export function documentFunctions(hostSnapshotJson: string | undefined): DocumentFunction[] {
  const widgets = parseObject(hostSnapshotJson).widgets;
  const found: DocumentFunction[] = [];
  const visit = (id: string, name: string, tree: Tree | null | undefined, path: readonly string[]) => {
    if (!tree) return;
    const own = [...path, id];
    found.push({ id, name: text(name, id), path: own, inputs: boundaryPorts(tree, "input"), outputs: boundaryPorts(tree, "output") });
    for (const neuron of tree.neurons) visit(neuron.id, text(neuron.params?.name, neuron.id), neuron.tree, own);
  };
  for (const widget of (Array.isArray(widgets) ? widgets : []) as Widget[]) if (widget.kind === "cluster") visit(widget.id, String(widget.name ?? ""), widget.tree as Tree | undefined, []);
  return found;
}

/** 📞️ The id of the function a `call` widget names; `null` for every other widget. */
export function calledFunction(widget: Json | undefined): string | null {
  return widget?.kind === "neuron" && widget.neuronKind === "call" ? text((widget.params as Json | undefined)?.function, "") : null;
}

/** 🧩️ The widget one inner operator shows as; twin of the host's `neuron_to_exploded_widget`. */
function innerWidget(neuron: Neuron, layouts: Json): Widget {
  const params = neuron.params ?? {};
  const id = neuron.id;
  if (neuron.kind === "input" || neuron.kind === "output") return { kind: "variable", id, name: text(params.label, text(params.channel, id)), schema: text(params.operators, "dictionary") };
  if (neuron.kind === "cluster") return { kind: "cluster", id, name: text(params.name, id), tree: neuron.tree ?? { neurons: [], synapses: [] }, flow: { camera: { x: 0, y: 0, zoom: 1 }, nodes: nestedPlaces(layouts, id), previews: [] }, params: {} };
  if (neuron.kind === "primitive.number" && typeof params.label === "string") return { kind: "inputSlider", id, label: params.label, value: number(params.value, 3), min: number(params.min, 0), max: number(params.max, 10), step: number(params.step, 0.1) };
  if (neuron.kind === "primitive.text") return { kind: "inputNote", id, text: text(params.value, "") };
  if (neuron.kind === "primitive.image") return { kind: "inputImage", id, src: text(params.dataUrl, "") };
  if (neuron.kind === "primitive.variable") return { kind: "variable", id, name: text(params.name, "value"), schema: text(params.schema, "dictionary") };
  return { kind: "neuron", id, neuronKind: neuron.kind, params, inputPorts: [], outputPorts: [], preview: true };
}

function ports(widget: Widget, wires: readonly Wire[], operators: ReadonlyMap<string, NodeGraphOperatorRecord>, called: DocumentFunction | undefined, end?: Neuron): { readonly inputs: NodeGraphPortRecord[]; readonly outputs: NodeGraphPortRecord[] } {
  const operator = widget.kind === "neuron" ? operators.get(String(widget.neuronKind)) : undefined;
  const inner = widget.kind === "cluster" ? (widget.tree as Tree) : undefined;
  const declaring = (rows: readonly ClusterPortRow[]) => rows.map((port) => ({ name: port.id, label: port.name, valueTypes: port.list ? ["list"] : undefined }));
  const boundary = end && (end.kind === "input" || end.kind === "output") ? boundaryPorts({ neurons: [end], synapses: [] }, end.kind) : undefined;
  const own = (kind: "input" | "output") => (called ? declaring(kind === "input" ? called.inputs : called.outputs) : inner ? declaring(boundaryPorts(inner, kind)) : boundary && end!.kind !== kind ? declaring(boundary) : undefined);
  const side = (declared: readonly { readonly name: string; readonly label?: string; readonly valueTypes?: readonly string[] }[] | undefined, wired: readonly string[]): NodeGraphPortRecord[] => {
    const known = (declared ?? []).map((channel): NodeGraphPortRecord => ({ id: channel.name, label: channel.label ?? channel.name, ...(channel.valueTypes?.[0] ? { valueType: channel.valueTypes[0] } : {}) }));
    return [...known, ...[...new Set(wired)].filter((id) => !known.some((port) => port.id === id)).map((id) => ({ id, label: id }))];
  };
  return {
    inputs: side(operator?.inputs ?? own("input"), wires.filter((wire) => wire.to === widget.id).map((wire) => wire.toPort)),
    outputs: side(operator?.outputs ?? own("output"), wires.filter((wire) => wire.from === widget.id).map((wire) => wire.fromPort)),
  };
}

/** 📐️ Every inner node where the cluster stored it; boundary nodes without a place go left of the inputs and right of the outputs. */
function placements(tree: Tree, stored: Json): ReadonlyMap<string, Position> {
  const known = new Map<string, Position>();
  for (const neuron of tree.neurons) {
    const layout = (stored[neuron.id] as { readonly layout?: Position } | undefined)?.layout;
    if (layout) known.set(neuron.id, { x: layout.x, y: layout.y });
  }
  const xs = [...known.values()].map((place) => place.x);
  const ys = [...known.values()].map((place) => place.y);
  const left = xs.length ? Math.min(...xs) : 0;
  const right = xs.length ? Math.max(...xs) : 0;
  const top = ys.length ? Math.min(...ys) : 0;
  const rows = { input: 0, output: 0, other: 0 };
  return new Map(
    tree.neurons.map((neuron) => {
      const place = known.get(neuron.id);
      if (place) return [neuron.id, place] as const;
      const side = neuron.kind === "input" ? "input" : neuron.kind === "output" ? "output" : "other";
      const row = rows[side]++;
      const x = side === "input" ? left - BOUNDARY_GAP : side === "output" ? right + BOUNDARY_GAP : left;
      return [neuron.id, { x, y: top + row * (NODE_HEADER + 2 * PORT_ROW) }] as const;
    }),
  );
}

/** 🚪️ The scene of the level at `path` below the document's own graph; `null` when the path names no cluster (any more). */
export function clusterLevel(scene: NodeGraphScene, path: readonly string[], operators: readonly NodeGraphOperatorRecord[]): ClusterLevel | null {
  const root = parseObject(scene.hostSnapshotJson);
  let widgets = (Array.isArray(root.widgets) ? root.widgets : []) as Widget[];
  let cluster: Widget | undefined;
  const crumbs: ClusterCrumb[] = [];
  for (const id of path) {
    cluster = widgets.find((widget) => widget.id === id && widget.kind === "cluster");
    if (!cluster) return null;
    crumbs.push({ id, name: text(cluster.name, id) });
    widgets = ((cluster.tree as Tree | undefined)?.neurons ?? []).map((neuron) => innerWidget(neuron, ((cluster!.flow as Json | undefined)?.nodes ?? {}) as Json));
  }
  if (!cluster) return null;
  const tree = (cluster.tree as Tree | undefined) ?? { neurons: [], synapses: [] };
  const places = placements(tree, ((cluster.flow as Json | undefined)?.nodes ?? {}) as Json);
  const channel = (id: string, port: string): string => {
    const neuron = tree.neurons.find((entry) => entry.id === id);
    return neuron && (neuron.kind === "input" || neuron.kind === "output") ? text(neuron.params?.channel, id) : port;
  };
  const wires = tree.synapses.map((wire): Wire => ({ id: wire.id, from: wire.from, to: wire.to, fromPort: channel(wire.from, wire.fromPort), toPort: channel(wire.to, wire.toPort) }));
  const declared = new Map([...(scene.operators ?? []), ...operators].map((operator) => [operator.id, operator]));
  const functions = documentFunctions(scene.hostSnapshotJson);
  const nodes = widgets.map((widget): NodeGraphNodeRecord => {
    const called = functions.find((entry) => entry.id === calledFunction(widget));
    const sides = ports(widget, wires, declared, called, tree.neurons.find((neuron) => neuron.id === widget.id));
    const operator = widget.kind === "neuron" ? declared.get(String(widget.neuronKind)) : undefined;
    const label = called?.name ?? operator?.name ?? text(widget.name, text(widget.label, widget.id));
    return { id: widget.id, label, ...places.get(widget.id)!, width: NODE_WIDTH, height: NODE_HEADER + PORT_ROW * Math.max(1, sides.inputs.length, sides.outputs.length), ...sides };
  });
  const edges = wires.map((wire): NodeGraphEdgeRecord => ({ id: wire.id, sourceNodeId: wire.from, sourcePortId: wire.fromPort, targetNodeId: wire.to, targetPortId: wire.toPort }));
  const hostSnapshot = { ...root, camera: { x: 0, y: 0, zoom: 1 }, widgets, synapses: wires, layout: Object.fromEntries(places) };
  const { rows, page } = levelRows(scene, path);
  const off = new Set(widgets.flatMap((widget) => (widgetDisabled(widget) ? [String((widget as Json).id)] : [])));
  const inactive = Object.entries(rows).flatMap(([id, row]) => ((row as Json).disabled === true && !off.has(id) ? [id] : []));
  const marks = [...off, ...inactive].map((target) => ({ target, tone: "muted" as const }));
  const faults = [
    ...Object.entries(rows).flatMap(([id, row]) => (typeof (row as Json).error === "string" ? [[id, { status: "error", message: (row as Json).error }]] : [])),
    ...[...off, ...inactive].map((id) => [id, { status: "disabled" }]),
  ];
  const values = { ...(Object.keys(rows).length ? { evalJson: JSON.stringify(rows) } : {}), ...(faults.length ? { statusJson: JSON.stringify(Object.fromEntries(faults)) } : {}) };
  const capabilities = parseObject(scene.capabilitiesJson);
  const provisional = Object.entries(rows).flatMap(([id, row]) => ((row as Json).provisional === true ? [id] : []));
  const marked = { capabilitiesJson: JSON.stringify({ ...capabilities, evaluation: { ...(capabilities.evaluation as Json | undefined), provisional } }) };
  const { interactionDomain: domain, evalJson: _eval, statusJson: _status, computingJson: _computing, previewOffJson, marks: _marks, ...rest } = scene;
  const hidden = JSON.parse(previewOffJson || "[]") as readonly string[];
  const level = path.map((id) => `${id}${CLUSTER_LEVEL_SEPARATOR}`).join("");
  const interaction = domain ? { interactionDomain: { ...domain, nodeTargetPrefix: `${domain.nodeTargetPrefix}${level}`, edgeTargetPrefix: `${domain.edgeTargetPrefix}${level}`, handleTargetPrefix: `${domain.handleTargetPrefix}${level}` } } : {};
  return { crumbs, page, ports: { inputs: boundaryPorts(tree, "input"), outputs: boundaryPorts(tree, "output") }, scene: { ...rest, ...marked, ...interaction, ...values, marks, selection: levelSelection(scene.selection, path), previewOffJson: JSON.stringify(levelSelection(hidden, path)), nodes, edges, hostSnapshotJson: JSON.stringify(hostSnapshot), viewport: { x: 0, y: 0, zoom: 1 } } };
}
