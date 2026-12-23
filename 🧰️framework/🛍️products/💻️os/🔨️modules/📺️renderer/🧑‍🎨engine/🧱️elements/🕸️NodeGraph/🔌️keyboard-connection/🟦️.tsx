/** 🔌️ Keyboard-accessible wiring of a Flow graph: choose an output, choose among the inputs that can take it, confirm; every wire can be removed again. */
import * as React from "../../⚛️react-port/🟦️.ts";
import type { AppCatalogueConversion, NodeGraphScene } from "@semio-tech/framework";
import { portHandleId, portValueTypes, portValueTypesConnectable } from "../🧰️graph-core/🟦️.ts";

type Labels = { readonly open: string; readonly sourceNode: string; readonly sourcePort: string; readonly targetNode: string; readonly targetPort: string; readonly choose: string; readonly connect: string; readonly cancel: string; readonly input: string; readonly output: string; readonly connections: string; readonly disconnect: string; readonly connected: string; readonly disconnected: string; readonly cancelled: string };
type Nodes = NonNullable<NodeGraphScene["nodes"]>;
type Edges = NonNullable<NodeGraphScene["edges"]>;
type Port = Nodes[number]["inputs"][number];
type Wire = Pick<Edges[number], "sourceNodeId" | "sourcePortId" | "targetNodeId" | "targetPortId">;
type Props = { readonly nodes: Nodes; readonly edges: Edges; readonly conversions?: readonly AppCatalogueConversion[]; readonly labels: Labels; readonly dispatch: (args: { operations: readonly Record<string, string>[] }) => void };

/** 🫙️ The option value of a port whose handle id is empty (Preview, Export, Action inputs); no handle id holds an `@`. */
const UNNAMED_PORT = "@";
const portOption = (port: Port): string => portHandleId(port) || UNNAMED_PORT;
const sameWire = (left: Wire, right: Wire): boolean => left.sourceNodeId === right.sourceNodeId && left.sourcePortId === right.sourcePortId && left.targetNodeId === right.targetNodeId && left.targetPortId === right.targetPortId;

/** 🎯️ The inputs an output can be wired to: type-compatible, not already fed by it, and on no node that would close a cycle. */
export function connectionTargets(nodes: Nodes, edges: Edges, sourceNodeId: string, sourcePortId: string | null, conversions: readonly AppCatalogueConversion[] = []): Nodes {
  const source = nodes.find(node => node.id === sourceNodeId);
  const output = sourcePortId === null ? undefined : source?.outputs.find(port => portHandleId(port) === sourcePortId);
  const upstream = new Set(source ? [source.id] : []);
  for (const id of upstream) for (const edge of edges) if (edge.targetNodeId === id) upstream.add(edge.sourceNodeId);
  return nodes.flatMap(node => {
    if (upstream.has(node.id)) return [];
    const inputs = node.inputs.filter(input => !output || (portValueTypesConnectable(portValueTypes(output), portValueTypes(input), conversions)
      && !edges.some(edge => sameWire(edge, { sourceNodeId, sourcePortId: portHandleId(output), targetNodeId: node.id, targetPortId: portHandleId(input) }))));
    return inputs.length ? [{ ...node, inputs }] : [];
  });
}

export function FlowKeyboardConnection({ nodes, edges, conversions, labels, dispatch }: Props) {
  const [open, setOpen] = React.useState(false);
  const [sourceId, setSourceId] = React.useState("");
  const [sourceOption, setSourceOption] = React.useState("");
  const [targetId, setTargetId] = React.useState("");
  const [targetOption, setTargetOption] = React.useState("");
  const [status, setStatus] = React.useState("");
  const pending = React.useRef<{ readonly wire: Wire; readonly present: boolean; readonly text: string } | null>(null);
  const opener = React.useRef<HTMLButtonElement>(null);
  const first = React.useRef<HTMLSelectElement>(null);
  const source = nodes.find(node => node.id === sourceId);
  const sourcePort = source?.outputs.find(port => portOption(port) === sourceOption);
  const targets = connectionTargets(nodes, edges, sourceId, sourcePort ? portHandleId(sourcePort) : null, conversions);
  const target = targets.find(node => node.id === targetId);
  const targetPort = target?.inputs.find(port => portOption(port) === targetOption);
  React.useEffect(() => {
    if (sourceId && !source) setSourceId("");
    if (sourceOption && !sourcePort) setSourceOption("");
    if (targetId && !target) setTargetId("");
    if (targetOption && !targetPort) setTargetOption("");
  }, [sourceId, source, sourceOption, sourcePort, targetId, target, targetOption, targetPort]);
  React.useEffect(() => {
    const expected = pending.current;
    if (!expected || edges.some(edge => sameWire(edge, expected.wire)) !== expected.present) return;
    pending.current = null;
    setStatus(expected.text);
  }, [edges]);
  const portName = (port: Port, fallback: string): string => port.label || portHandleId(port) || fallback;
  const endName = (nodeId: string, portId: string, side: "inputs" | "outputs"): string => {
    const node = nodes.find(entry => entry.id === nodeId);
    const port = node?.[side].find(entry => portHandleId(entry) === portId);
    return `${node?.label || nodeId} · ${port ? portName(port, side === "inputs" ? labels.input : labels.output) : portId}`;
  };
  const wireName = (wire: Wire): string => `${endName(wire.sourceNodeId, wire.sourcePortId, "outputs")} → ${endName(wire.targetNodeId, wire.targetPortId, "inputs")}`;
  const expect = (wire: Wire, present: boolean, text: string) => { setStatus(""); pending.current = { wire, present, text: text.replace("{{name}}", wireName(wire)) }; };
  const close = () => { setOpen(false); setSourceId(""); setSourceOption(""); setTargetId(""); setTargetOption(""); opener.current?.focus(); };
  const cancel = () => { pending.current = null; setStatus(labels.cancelled); close(); };
  return <div className="absolute left-2 top-2 z-20 rounded bg-background p-2 text-foreground" onKeyDown={event => { event.stopPropagation(); if (open && event.key === "Escape") { event.preventDefault(); cancel(); } }}>
    <button type="button" data-testid="flow-connect-open" aria-expanded={open} ref={opener} onClick={() => { setStatus(""); setOpen(true); }}>{labels.open}</button>
    {open && <form className="flex flex-col gap-2" onSubmit={event => { event.preventDefault(); if (!sourcePort || !target || !targetPort) return; const wire = { sourceNodeId: sourceId, sourcePortId: portHandleId(sourcePort), targetNodeId: target.id, targetPortId: portHandleId(targetPort) }; expect(wire, true, labels.connected); dispatch({ operations: [{ operation: "connect", ...wire }] }); close(); }}>
      <label>{labels.sourceNode}<select autoFocus ref={first} data-testid="flow-connect-source-node" value={sourceId} onChange={event => { setSourceId(event.target.value); setSourceOption(""); }}><option value="">{labels.choose}</option>{nodes.filter(node => node.outputs.length).map(node => <option key={node.id} value={node.id}>{node.label || node.id}</option>)}</select></label>
      <label>{labels.sourcePort}<select data-testid="flow-connect-source-port" value={sourceOption} onChange={event => setSourceOption(event.target.value)}><option value="">{labels.choose}</option>{source?.outputs.map(port => <option key={port.id} value={portOption(port)}>{portName(port, labels.output)}</option>)}</select></label>
      <label>{labels.targetNode}<select data-testid="flow-connect-target-node" value={targetId} onChange={event => { setTargetId(event.target.value); setTargetOption(""); }}><option value="">{labels.choose}</option>{targets.map(node => <option key={node.id} value={node.id}>{node.label || node.id}</option>)}</select></label>
      <label>{labels.targetPort}<select data-testid="flow-connect-target-port" value={targetOption} onChange={event => setTargetOption(event.target.value)}><option value="">{labels.choose}</option>{target?.inputs.map(port => <option key={port.id} value={portOption(port)}>{portName(port, labels.input)}</option>)}</select></label>
      <button type="submit" data-testid="flow-connect-submit" disabled={!sourcePort || !targetPort}>{labels.connect}</button>
      <button type="button" data-testid="flow-connect-cancel" onClick={cancel}>{labels.cancel}</button>
      {edges.length > 0 && <ul aria-label={labels.connections} className="max-h-48 overflow-auto">{edges.map(edge => <li key={edge.id}><button type="button" data-testid="flow-connect-disconnect" onClick={() => { expect(edge, false, labels.disconnected); dispatch({ operations: [{ operation: "disconnect", synapseId: edge.id }] }); first.current?.focus(); }}>{labels.disconnect.replace("{{name}}", wireName(edge))}</button></li>)}</ul>}
    </form>}
    <div className="sr-only" role="status" aria-live="polite" data-testid="flow-connect-status">{status}</div>
  </div>;
}
