/** ♿️ The hidden, screen-reader side of a node-graph canvas: every node with kind, value, state and connections, every wire, and the visible list of problems that leads to the failing node. It is derived from the scene alone, so it stays in step with what the canvas draws.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | NodeGraph}.
 */

import { SharedBorderRow } from "@semio-tech/ui-react";
import { resolveNodeGraphMarks } from "../🏷️marks/🟦️.ts";
import * as React from "../../⚛️react-port/🟦️.ts";
import { type AppCatalogueTranslation, type NodeGraphScene } from "@semio-tech/framework";
import { catalogueText } from "../🧩️extension-texts/🟦️.ts";
import { portHandleId, portLabel } from "../🧰️graph-core/🟦️.ts";
import { widgetDisabled } from "../⌨️keymap/🟦️.ts";

export type GraphNodeState = "ok" | "queued" | "computing" | "error" | "blocked" | "skipped" | "disabled";

export type GraphOutlinePort = { readonly name: string; readonly direction: "in" | "out"; readonly peers: readonly string[] };
/** 📊️ One computed output: the first values, how many items a list holds (`null` for one value) and the type with its unit. */
export type GraphOutlineResult = { readonly port: string; readonly shown: readonly string[]; readonly items: number | null; readonly type: string | null };
export type GraphOutlineNode = {
  readonly id: string;
  readonly name: string;
  readonly kind: string;
  readonly calls?: true;
  /** 📴️ Set for a node that can be turned off: whether it is. */
  readonly off?: boolean;
  readonly operator: string | null;
  readonly value: string | null;
  readonly results: readonly GraphOutlineResult[];
  readonly state: GraphNodeState;
  readonly message: string | null;
  readonly selected: boolean;
  readonly mark?: string;
  readonly ports: readonly GraphOutlinePort[];
};
export type GraphOutline = { readonly nodes: readonly GraphOutlineNode[]; readonly wires: readonly string[] };

type Widget = Record<string, unknown>;

function parseObject(json: string | null | undefined): Record<string, unknown> {
  try {
    const value = json ? (JSON.parse(json) as unknown) : null;
    return value && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : {};
  } catch {
    return {};
  }
}

function widgetValue(widget: Widget | undefined): string | null {
  if (!widget) return null;
  if (widget.kind === "inputSlider" && typeof widget.value === "number") return String(widget.value);
  const text = widget.kind === "inputNote" ? widget.text : widget.kind === "variable" ? widget.name : widget.kind === "inputImage" ? widget.src : null;
  return typeof text === "string" && text.length > 0 ? (text.length > 120 ? `${text.slice(0, 120)}…` : text) : null;
}

const SHOWN_ITEMS = 3;
const SHOWN_CHARS = 40;

function clipped(text: string): string {
  return text.length > SHOWN_CHARS ? `${text.slice(0, SHOWN_CHARS)}…` : text;
}

/** 🔤️ One value as its type and text: an atom, a `{ $schema, value, unit? }` dictionary, or else its type alone. */
function scalarValue(value: unknown): { readonly text: string | null; readonly type: string | null } {
  if (typeof value === "string" || typeof value === "number" || typeof value === "boolean") return { text: clipped(String(value)), type: null };
  if (!value || typeof value !== "object") return { text: null, type: null };
  const record = value as Record<string, unknown>;
  const inner = record.value;
  const text = typeof inner === "string" || typeof inner === "number" || typeof inner === "boolean" ? clipped(String(inner)) : null;
  const schema = typeof record.$schema === "string" ? record.$schema : null;
  return { text: text !== null && typeof record.unit === "string" ? `${text} ${record.unit}` : text, type: schema };
}

/** 📊️ A value an evaluation produced on `port`; a list is counted and only its first items are named. */
export function outlineResult(port: string, value: unknown): GraphOutlineResult {
  const record = value && typeof value === "object" ? (value as Record<string, unknown>) : null;
  if (record?.$schema !== "list") {
    const { text, type } = scalarValue(value);
    return { port, shown: text === null ? [] : [text], items: null, type };
  }
  const keys = Object.keys(record).filter((key) => /^\d+$/.test(key)).sort((left, right) => Number(left) - Number(right));
  const items = keys.slice(0, SHOWN_ITEMS).map((key) => scalarValue(record[key]));
  return { port, shown: items.flatMap((item) => (item.text === null ? [] : [item.text])), items: keys.length, type: items[0]?.type ?? null };
}

export type GraphOutlineTexts = { readonly translations: ReadonlyMap<string, AppCatalogueTranslation>; readonly language: string };

function appended(lists: Map<string, string[]>, key: string, entry: string): void {
  const list = lists.get(key);
  if (list) list.push(entry);
  else lists.set(key, [entry]);
}

/** 🌳️ The outline of one scene. A node's kind is its document widget's, its value the input a person set, its state the evaluation's. */
export function graphOutline(scene: NodeGraphScene, texts?: GraphOutlineTexts): GraphOutline {
  const snapshot = parseObject(scene.hostSnapshotJson);
  const widgets = new Map((Array.isArray(snapshot.widgets) ? (snapshot.widgets as Widget[]) : []).map((widget) => [String(widget.id), widget]));
  const evaluated = parseObject(scene.evalJson);
  const rows = (evaluated.version !== undefined && "channels" in evaluated ? (evaluated.channels ?? {}) : evaluated) as Record<string, { out?: Record<string, unknown> } | undefined>;
  const marks = resolveNodeGraphMarks(scene.marks);
  const marked = (target: string, name: string): string => (marks.get(target)?.label ? `${name} (${marks.get(target)!.label})` : name);
  const halted = (parseObject(scene.capabilitiesJson).evaluation as { halted?: unknown } | undefined)?.halted === true;
  const statuses = parseObject(scene.statusJson) as Record<string, { status?: string; message?: string; ports?: readonly string[] }>;
  const records = scene.nodes ?? [];
  const edges = scene.edges ?? [];
  const names = new Map(records.map((node) => [node.id, node.label || node.id]));
  const translation = (nodeId: string): AppCatalogueTranslation | undefined => {
    const operator = widgets.get(nodeId)?.neuronKind;
    return typeof operator === "string" ? texts?.translations.get(operator) : undefined;
  };
  const portName = (nodeId: string, port: NodeGraphScene["nodes"][number]["inputs"][number]): string => {
    const channel = translation(nodeId)?.channels?.[portHandleId(port)];
    return channel && texts ? catalogueText(channel, texts.language) : portLabel(port);
  };
  const portNames = new Map(records.flatMap((node) => [...node.inputs, ...node.outputs].map((port) => [`${node.id}@${portHandleId(port)}`, portName(node.id, port)] as const)));
  const outputNames = new Map(records.flatMap((node) => node.outputs.map((port) => [`${node.id}@${portHandleId(port)}`, portName(node.id, port)] as const)));
  const end = (nodeId: string, portId: string): string => [names.get(nodeId) ?? nodeId, portNames.get(`${nodeId}@${portId}`) ?? portId].filter(Boolean).join(" · ");
  const selected = new Set(scene.selection ?? []);
  const sources = new Map<string, string[]>();
  const targets = new Map<string, string[]>();
  const wires = edges.map((edge) => {
    const source = end(edge.sourceNodeId, edge.sourcePortId);
    const target = end(edge.targetNodeId, edge.targetPortId);
    appended(sources, `${edge.targetNodeId}@${edge.targetPortId}`, source);
    appended(targets, `${edge.sourceNodeId}@${edge.sourcePortId}`, target);
    return marked(edge.id, `${source} → ${target}`);
  });
  const nodes = records.map((node): GraphOutlineNode => {
    const widget = widgets.get(node.id);
    const status = statuses[node.id];
    const reported: GraphNodeState = status?.status === "queued" || status?.status === "computing" || status?.status === "error" || status?.status === "blocked" || status?.status === "disabled" ? status.status : "ok";
    const off = widgetDisabled(widget);
    const state: GraphNodeState = off ? "disabled" : halted && (reported === "queued" || reported === "computing") ? "skipped" : reported;
    const outputs = state === "ok" ? Object.entries(rows[node.id]?.out ?? {}) : [];
    return {
      id: node.id,
      name: names.get(node.id)!,
      kind: typeof widget?.kind === "string" ? widget.kind : "node",
      ...((widget as { readonly neuronKind?: unknown } | undefined)?.neuronKind === "call" ? { calls: true as const } : {}),
      ...(off === null ? {} : { off }),
      operator: translation(node.id)?.name && texts ? catalogueText(translation(node.id)!.name!, texts.language) : null,
      value: widgetValue(widget),
      results: outputs.map(([key, value]) => outlineResult(outputNames.get(`${node.id}@${key}`) ?? key, value)),
      state,
      message: state === "error" ? (status?.message ?? null) : state === "blocked" ? (status?.ports ?? []).join(", ") : null,
      selected: selected.has(node.id),
      ...(marks.get(node.id)?.label ? { mark: marks.get(node.id)!.label } : {}),
      ports: [
        ...node.inputs.map((port): GraphOutlinePort => ({ name: marked(`${node.id}@${portHandleId(port)}`, portName(node.id, port)), direction: "in", peers: sources.get(`${node.id}@${portHandleId(port)}`) ?? [] })),
        ...node.outputs.map((port): GraphOutlinePort => ({ name: marked(`${node.id}@${portHandleId(port)}`, portName(node.id, port)), direction: "out", peers: targets.get(`${node.id}@${portHandleId(port)}`) ?? [] }))
      ]
    };
  });
  return { nodes, wires };
}

export type GraphOutlineLabels = {
  readonly nodes: string;
  readonly wires: string;
  readonly problems: string;
  readonly input: string;
  readonly output: string;
  readonly open: string;
  readonly value: string;
  readonly result: string;
  readonly items: string;
  readonly more: string;
  readonly previous: string;
  readonly next: string;
  readonly of: string;
  readonly all: string;
  readonly kinds: Readonly<Record<string, string>>;
  readonly states: Readonly<Record<GraphNodeState, string>>;
};

/** ✍️ The editing actions the outline offers beside each node; `onEdit` carries `nodeGraphEdit` rows. */
export type GraphOutlineActions = {
  readonly labels: { readonly duplicate: string; readonly group: string; readonly ungroup: string; readonly rename: string; readonly openCluster: string; readonly openDefinition: string; readonly disable: string; readonly enable: string };
  readonly editable: boolean;
  readonly onOpen: (nodeId: string) => void;
  readonly onRename: (nodeId: string) => void;
  readonly onEdit: (operations: readonly Record<string, unknown>[]) => void;
};

function nodeButtons(node: GraphOutlineNode, actions: GraphOutlineActions): readonly { readonly label: string; readonly run: () => void }[] {
  const cluster = node.kind === "cluster";
  const { labels, editable, onOpen, onRename, onEdit } = actions;
  return [
    ...(cluster ? [{ label: labels.openCluster, run: () => onOpen(node.id) }] : []),
    ...(node.calls ? [{ label: labels.openDefinition, run: () => onOpen(node.id) }] : []),
    ...(editable && node.off !== undefined ? [{ label: node.off ? labels.enable : labels.disable, run: () => onEdit([{ operation: "setNodeParam", nodeId: node.id, key: "disabled", value: String(!node.off) }]) }] : []),
    ...(editable ? [{ label: labels.duplicate, run: () => onEdit([{ operation: "duplicate", nodeIds: [node.id] }]) }] : []),
    ...(editable && cluster ? [{ label: labels.rename, run: () => onRename(node.id) }, { label: labels.ungroup, run: () => onEdit([{ operation: "dissolveCluster", nodeId: node.id }]) }] : [])
  ];
}

/** 🗣️ One output in words, such as `sum 5 (number)` or `values 12 items: 1, 2, 3, … (number)`. */
export function resultText(result: GraphOutlineResult, labels: Pick<GraphOutlineLabels, "items">): string {
  const counted = result.items === null ? null : `${result.items} ${labels.items}`;
  const shown = result.shown.length ? `${result.shown.join(", ")}${result.items !== null && result.items > result.shown.length ? ", …" : ""}` : null;
  return [result.port, [counted, shown].filter(Boolean).join(": "), result.type ? `(${result.type})` : null].filter(Boolean).join(" ");
}

const ANNOUNCED_NODES = 3;
const ANNOUNCE_AFTER_MS = 800;

function settledText(node: GraphOutlineNode, labels: GraphOutlineLabels): string {
  return [node.name, node.state === "ok" ? node.results.map((result) => resultText(result, labels)).join(", ") : labels.states[node.state], node.message].filter(Boolean).join(", ");
}

/** 📣️ What to say once an evaluation settled: the nodes whose result or state differs from what was last said, at most three by name. */
export function outlineAnnouncement(said: ReadonlyMap<string, string>, outline: GraphOutline, labels: GraphOutlineLabels): string {
  const changed = outline.nodes.map((node) => [node.id, settledText(node, labels), node.name] as const).filter(([id, text, name]) => text !== name && said.get(id) !== text);
  const named = changed.slice(0, ANNOUNCED_NODES).map(([, text]) => text);
  return [...named, ...(changed.length > ANNOUNCED_NODES ? [`${changed.length - ANNOUNCED_NODES} ${labels.more}`] : [])].join("; ");
}

/** 📣️ Says settled changes politely and in one batch; while nodes are computing or waiting it stays silent. */
function useOutlineAnnouncement(outline: GraphOutline, labels: GraphOutlineLabels): string {
  const [announcement, setAnnouncement] = React.useState("");
  const said = React.useRef<ReadonlyMap<string, string> | null>(null);
  const latest = React.useRef(labels);
  latest.current = labels;
  React.useEffect(() => {
    if (outline.nodes.some((node) => node.state === "computing" || node.state === "queued")) return;
    const timer = setTimeout(() => {
      if (said.current) setAnnouncement(outlineAnnouncement(said.current, outline, latest.current));
      said.current = new Map(outline.nodes.map((node) => [node.id, settledText(node, latest.current)]));
    }, ANNOUNCE_AFTER_MS);
    return () => clearTimeout(timer);
  }, [outline]);
  return announcement;
}

/** 📃️ How many entries of one list, ports of one node and peers of one port are in the document at once. */
export const OUTLINE_PAGE = 50;
export const OUTLINE_PORTS = 20;
export const OUTLINE_PEERS = 8;

type OutlinePaging = { readonly first: number; readonly total: number; readonly show: (first: number) => void };

/** 📃️ The page of a long list on screen. It turns to the entry at `anchor` whenever that entry changes. */
function useOutlinePage(total: number, anchor: number): OutlinePaging {
  const [state, setState] = React.useState({ first: 0, anchor: -1 });
  const turned = anchor !== state.anchor;
  const first = Math.min(turned && anchor >= 0 ? anchor - (anchor % OUTLINE_PAGE) : state.first, Math.max(0, total - 1 - ((total - 1) % OUTLINE_PAGE)));
  if (turned) setState({ first, anchor });
  return { first, total, show: (next) => setState({ first: next, anchor }) };
}

function OutlinePager({ paging, labels }: { readonly paging: OutlinePaging; readonly labels: Pick<GraphOutlineLabels, "previous" | "next" | "of"> }) {
  const { first, total, show } = paging;
  if (total <= OUTLINE_PAGE) return null;
  const earlier = first > 0;
  const later = first + OUTLINE_PAGE < total;
  return (
    <SharedBorderRow framed={false} wrap data-graph-outline-pager="">
      <button type="button" data-shared-border-cell="" className="min-h-11 min-w-11 flex-auto px-2" aria-disabled={!earlier} onClick={() => earlier && show(first - OUTLINE_PAGE)}>
        {labels.previous}
      </button>
      <span data-shared-border-cell="" className="flex flex-auto items-center justify-center px-2">{`${first + 1}–${Math.min(total, first + OUTLINE_PAGE)} ${labels.of} ${total}`}</span>
      <button type="button" data-shared-border-cell="" className="min-h-11 min-w-11 flex-auto px-2" aria-disabled={!later} onClick={() => later && show(first + OUTLINE_PAGE)}>
        {labels.next}
      </button>
    </SharedBorderRow>
  );
}

type OutlineNodeRowProps = {
  readonly node: GraphOutlineNode;
  readonly position: number;
  readonly size: number;
  readonly all: boolean;
  readonly labels: GraphOutlineLabels;
  readonly actions?: GraphOutlineActions;
  readonly owner: { readonly current: { readonly actions?: GraphOutlineActions; readonly onFocusNode: (nodeId: string) => void } };
  readonly onExpand: (nodeId: string | null) => void;
};

/** 🪞️ Whether two rows read the same; the callbacks are looked up when used, so their identity does not count. */
function sameOutlineRow(a: OutlineNodeRowProps, b: OutlineNodeRowProps): boolean {
  return a.position === b.position && a.size === b.size && a.all === b.all && a.actions?.editable === b.actions?.editable && Boolean(a.actions) === Boolean(b.actions) && (a.labels === b.labels || JSON.stringify(a.labels) === JSON.stringify(b.labels)) && JSON.stringify([a.node, a.actions?.labels]) === JSON.stringify([b.node, b.actions?.labels]);
}

/** 🧾️ One node of the outline; it renders again only when what it shows changed. */
const OutlineNodeRow = React.memo(function OutlineNodeRow(props: OutlineNodeRowProps) {
  const { node, position, size, all, labels, actions, onExpand } = props;
  const ports = all ? node.ports : node.ports.slice(0, OUTLINE_PORTS);
  const clipped = node.ports.length > OUTLINE_PORTS || node.ports.some((port) => port.peers.length > OUTLINE_PEERS);
  return (
    <li data-graph-outline-node={node.id} aria-posinset={position} aria-setsize={size}>
      <button type="button" aria-pressed={node.selected} onClick={() => props.owner.current.onFocusNode(node.id)}>
        {[node.name, (node.operator && !node.name.startsWith(node.operator) ? node.operator : null) ?? labels.kinds[node.kind] ?? labels.kinds.node, node.value === null ? null : `${labels.value} ${node.value}`, ...node.results.map((result) => `${labels.result} ${resultText(result, labels)}`), labels.states[node.state], node.message, node.mark].filter(Boolean).join(", ")}
      </button>
      {actions
        ? nodeButtons(node, actions).map((button, at) => (
            <button key={button.label} type="button" onClick={() => nodeButtons(node, props.owner.current.actions!)[at]?.run()}>
              {`${button.label}: ${node.name}`}
            </button>
          ))
        : null}
      {clipped ? (
        <button type="button" aria-expanded={all} onClick={() => onExpand(all ? null : node.id)}>
          {`${labels.all}: ${node.name}`}
        </button>
      ) : null}
      <ul>
        {ports.map((port) => {
          const peers = all || port.peers.length <= OUTLINE_PEERS ? port.peers.join(", ") : `${port.peers.slice(0, OUTLINE_PEERS).join(", ")}, ${port.peers.length - OUTLINE_PEERS} ${labels.more}`;
          return <li key={`${port.direction}:${port.name}`}>{`${[port.direction === "in" ? labels.input : labels.output, port.name].filter(Boolean).join(" ")}: ${peers || labels.open}`}</li>;
        })}
        {ports.length < node.ports.length ? <li>{`${node.ports.length - ports.length} ${labels.more}`}</li> : null}
      </ul>
    </li>
  );
}, sameOutlineRow);

export const GraphAccessibleOutline = React.memo(function GraphAccessibleOutline({ scene, texts, labels, actions, onFocusNode }: { readonly scene: NodeGraphScene; readonly texts?: GraphOutlineTexts; readonly labels: GraphOutlineLabels; readonly actions?: GraphOutlineActions; readonly onFocusNode: (nodeId: string) => void }) {
  const owner = React.useRef({ actions, onFocusNode });
  React.useLayoutEffect(() => { owner.current = { actions, onFocusNode }; }, [actions, onFocusNode]);
  const outline = React.useMemo(() => graphOutline(scene, texts), [scene, texts]);
  const problems = React.useMemo(() => outline.nodes.filter((node) => node.state === "error"), [outline]);
  const places = React.useMemo(() => new Map(outline.nodes.map((node, index) => [node.id, index])), [outline]);
  const nodePage = useOutlinePage(outline.nodes.length, places.get(scene.selection?.[0] ?? "") ?? -1);
  const wirePage = useOutlinePage(outline.wires.length, -1);
  const problemPage = useOutlinePage(problems.length, -1);
  const [expanded, setExpanded] = React.useState<string | null>(null);
  const announcement = useOutlineAnnouncement(outline, labels);
  return (
    <>
      <div className="sr-only focus-within:not-sr-only focus-within:absolute focus-within:inset-0 focus-within:z-45 focus-within:overflow-auto focus-within:bg-background focus-within:text-foreground" data-graph-outline="">
        {actions?.editable && (scene.selection?.length ?? 0) > 1 ? (
          <button type="button" onClick={() => actions.onEdit([{ operation: "makeCluster", nodeIds: scene.selection, name: "" }])}>
            {actions.labels.group}
          </button>
        ) : null}
        <OutlinePager paging={nodePage} labels={labels} />
        <ul aria-label={labels.nodes}>
          {outline.nodes.slice(nodePage.first, nodePage.first + OUTLINE_PAGE).map((node, index) => (
            <OutlineNodeRow key={node.id} node={node} position={nodePage.first + index + 1} size={outline.nodes.length} all={expanded === node.id} labels={labels} actions={actions} owner={owner} onExpand={setExpanded} />
          ))}
        </ul>
        <OutlinePager paging={wirePage} labels={labels} />
        <ul aria-label={labels.wires}>
          {outline.wires.slice(wirePage.first, wirePage.first + OUTLINE_PAGE).map((wire, index) => (
            <li key={wire} aria-posinset={wirePage.first + index + 1} aria-setsize={outline.wires.length}>
              {wire}
            </li>
          ))}
        </ul>
      </div>
      <div className="sr-only" role="status" aria-live="polite" data-graph-announcement="">
        {announcement}
      </div>
      {problems.length > 0 ? (
        <SharedBorderRow orientation="vertical" data-graph-problems="" style={{ position: "absolute" }} className="bottom-0 left-0 z-45 max-h-[34%] w-[18rem] max-w-full bg-background text-xs text-foreground">
          <div className="min-h-0 overflow-auto overscroll-contain" onWheel={(event) => event.stopPropagation()}>
            <ul aria-label={labels.problems}>
              {problems.slice(problemPage.first, problemPage.first + OUTLINE_PAGE).map((node, index) => (
                <li key={node.id} aria-posinset={problemPage.first + index + 1} aria-setsize={problems.length}>
                  <button type="button" data-shared-border-cell="" className="block min-h-11 w-full px-2 py-1 text-start [overflow-wrap:anywhere] text-destructive hover:bg-active-base" onClick={() => onFocusNode(node.id)}>
                    {node.name}: {node.message ?? labels.states.error}
                  </button>
                </li>
              ))}
            </ul>
            <OutlinePager paging={problemPage} labels={labels} />
          </div>
        </SharedBorderRow>
      ) : null}
    </>
  );
});
