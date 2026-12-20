/** 🔌️ Explicit keyboard-accessible Flow port selection. */
import * as React from "../../⚛️react-port/🟦️.ts";
import type { NodeGraphScene } from "@semio-tech/framework";
import { portHandleId, portValueTypes, portValueTypesCompatible } from "../🧰️graph-core/🟦️.ts";

type Labels = { readonly open: string; readonly sourceNode: string; readonly sourcePort: string; readonly targetNode: string; readonly targetPort: string; readonly choose: string; readonly connect: string; readonly cancel: string };
type Props = { readonly nodes: NonNullable<NodeGraphScene["nodes"]>; readonly labels: Labels; readonly dispatch: (args: { operations: readonly Record<string, string>[] }) => void };

export function FlowKeyboardConnection({ nodes, labels, dispatch }: Props) {
  const [open, setOpen] = React.useState(false);
  const [sourceId, setSourceId] = React.useState("");
  const [sourcePortId, setSourcePortId] = React.useState("");
  const [targetId, setTargetId] = React.useState("");
  const [targetPortId, setTargetPortId] = React.useState("");
  const opener = React.useRef<HTMLButtonElement>(null);
  const source = nodes.find(node => node.id === sourceId);
  const target = nodes.find(node => node.id === targetId);
  const sourcePort = source?.outputs.find(port => portHandleId(port) === sourcePortId);
  const targetPort = target?.inputs.find(port => portHandleId(port) === targetPortId);
  React.useEffect(() => {
    if (sourceId && !source) setSourceId("");
    if (sourcePortId && !sourcePort) setSourcePortId("");
    if (targetId && !target) setTargetId("");
    if (targetPortId && !targetPort) setTargetPortId("");
  }, [sourceId, source, sourcePortId, sourcePort, targetId, target, targetPortId, targetPort]);
  const valid = !!sourceId && !!targetId && !!sourcePortId && !!targetPortId && !!sourcePort && !!targetPort && portValueTypesCompatible(portValueTypes(sourcePort), portValueTypes(targetPort));
  const close = () => { setOpen(false); setSourceId(""); setSourcePortId(""); setTargetId(""); setTargetPortId(""); opener.current?.focus(); };
  return <div className="absolute left-2 top-2 z-20 rounded bg-background p-2 text-foreground" onKeyDown={event => { event.stopPropagation(); if (open && event.key === "Escape") { event.preventDefault(); close(); } }}>
    <button type="button" data-testid="flow-connect-open" aria-expanded={open} ref={opener} onClick={() => setOpen(true)}>{labels.open}</button>
    {open && <form className="flex flex-col gap-2" onSubmit={event => { event.preventDefault(); if (!valid) return; dispatch({ operations: [{ operation: "connect", sourceNodeId: sourceId, sourcePortId, targetNodeId: targetId, targetPortId }] }); close(); }}>
      <label>{labels.sourceNode}<select autoFocus data-testid="flow-connect-source-node" value={sourceId} onChange={event => { setSourceId(event.target.value); setSourcePortId(""); }}><option value="">{labels.choose}</option>{nodes.filter(node => node.outputs.length).map(node => <option key={node.id} value={node.id}>{node.label || node.id}</option>)}</select></label>
      <label>{labels.sourcePort}<select data-testid="flow-connect-source-port" value={sourcePortId} onChange={event => setSourcePortId(event.target.value)}><option value="">{labels.choose}</option>{source?.outputs.map(port => <option key={port.id} value={portHandleId(port)}>{port.label || portHandleId(port)}</option>)}</select></label>
      <label>{labels.targetNode}<select data-testid="flow-connect-target-node" value={targetId} onChange={event => { setTargetId(event.target.value); setTargetPortId(""); }}><option value="">{labels.choose}</option>{nodes.filter(node => node.inputs.length).map(node => <option key={node.id} value={node.id}>{node.label || node.id}</option>)}</select></label>
      <label>{labels.targetPort}<select data-testid="flow-connect-target-port" value={targetPortId} onChange={event => setTargetPortId(event.target.value)}><option value="">{labels.choose}</option>{target?.inputs.map(port => <option key={port.id} value={portHandleId(port)}>{port.label || portHandleId(port)}</option>)}</select></label>
      <button type="submit" data-testid="flow-connect-submit" disabled={!valid}>{labels.connect}</button>
      <button type="button" data-testid="flow-connect-cancel" onClick={close}>{labels.cancel}</button>
    </form>}
  </div>;
}
