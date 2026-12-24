// #region 🧲️Header
// 💻️ 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📖️stories/🧪️.story.tsx
// Specs: Host the framework renderer's `NodeGraphHost` against real prebuilt WASM engines — the workflow
// `GraphSession` (`framework/surface/node-graph/rs`) for the default DAG variant, and the `FlowSession`
// (`flow/core/rs`) for the flow-graph variant `isFlowGraphScene`/`snapshotJson` routes to.
// Summary: Two stories share one debug-readout host component; each sets `parameters.wasm` to the loader id
// `NodeGraphHost`'s active branch needs so the `withWasm` decorator gates first paint until that engine's
// wasm-bindgen module has booted.
// 2026 Ueli Saluz <ueli@semio-tech.com>
// #endregion 🧲️Header

import type { Meta, StoryObj } from "@storybook/react-vite";
import { useCallback, useState, type ReactElement } from "../../⚛️react-port/🟦️.ts";

import { NodeGraphHost } from "@semio-tech/framework-renderer-react";
import { NODE_GRAPH_MARK_TONES, type ActionDescriptor, type NodeGraphScene, type UiComponentSceneNode } from "@semio-tech/framework";

//#region SceneFixtures
/** 🕸️ Two connected workflow nodes, matching the shape `framework/os/renderer/js/react/index.test.ts` exercises for `NodeGraphHost`. */
const WORKFLOW_SCENE: NodeGraphScene = {
  nodes: [
    { id: "node-a", instanceId: "app-a", label: "Draw", x: 10, y: 20, width: 180, height: 96, inputs: [{ id: "in", resourceKind: "2d.drawing" }], outputs: [{ id: "out", resourceKind: "2d.drawing" }] },
    { id: "node-b", instanceId: "app-b", label: "Composite", x: 260, y: 60, width: 180, height: 96, inputs: [{ id: "in", resourceKind: "2d.drawing" }], outputs: [] },
  ],
  edges: [{ id: "edge-1", sourceNodeId: "node-a", sourcePortId: "out", targetNodeId: "node-b", targetPortId: "in" }],
  viewport: { x: 0, y: 0, zoom: 1 },
  editable: true,
  findItems: [{ id: "app-a", label: "Draw", category: "Workflow" }],
};

/** 🌊️ A `FlowHostSnapshot`-shaped `hostSnapshotJson` — its presence alone routes `NodeGraphHost` to `FlowGraphCanvasHost`/`createFlowSession` (see `isFlowGraphScene`). */
const FLOW_HOST_DOCUMENT_JSON = JSON.stringify({
  schema: "flow.host_snapshot",
  camera: { x: 0, y: 0, zoom: 1 },
  widgets: [
    { kind: "inputSlider", id: "slider", value: 3, min: 0, max: 10, step: 0.1 },
    { kind: "neuron", id: "add", neuronKind: "math.add", params: {}, inputPorts: [], outputPorts: [], preview: true },
    { kind: "outputPreview", id: "preview", preview: {}, expanded: [] },
  ],
  synapses: [
    { id: "s1", from: "slider", to: "add", fromPort: "number", toPort: "a" },
    { id: "s2", from: "add", to: "preview", fromPort: "sum", toPort: "" },
  ],
  layout: {},
});

const FLOW_GRAPH_SCENE: NodeGraphScene = {
  nodes: [],
  edges: [],
  viewport: { x: 0, y: 0, zoom: 1 },
  editable: true,
  capabilitiesJson: '{"engine":"flow"}',
  hostSnapshotJson: FLOW_HOST_DOCUMENT_JSON,
};
/** 🎨️ One node per tone in precedence order, a removed wire and an added port. */
const MARKED_SCENE: NodeGraphScene = {
  nodes: NODE_GRAPH_MARK_TONES.map((tone, index) => ({ id: tone, label: tone, x: (index % 4) * 240 - 360, y: Math.floor(index / 4) * 160 - 80, width: 180, height: 80, inputs: [{ id: "in" }], outputs: [{ id: "out" }] })),
  edges: [{ id: "edge-1", sourceNodeId: "focused", sourcePortId: "out", targetNodeId: "forbidden", targetPortId: "in" }],
  viewport: { x: 0, y: 0, zoom: 1 },
  editable: true,
  capabilitiesJson: '{"editRows":{"insert":true,"insertWired":{"neuronKind":"node","inputPortId":"in","outputPortId":"out"},"delete":true}}',
  marks: [...NODE_GRAPH_MARK_TONES.map((tone) => ({ target: tone, tone, label: `${tone} node` })), { target: "edge-1", tone: "removed" as const, label: "removed wire" }, { target: "added@out", tone: "added" as const, label: "added port" }],
};
//#endregion SceneFixtures

//#region StoryHost
function NodeGraphStoryHost({ scene, controllerId, surfaceId }: { readonly scene: NodeGraphScene; readonly controllerId: string; readonly surfaceId: string }): ReactElement {
  const [lastAction, setLastAction] = useState<ActionDescriptor | null>(null);

  const onAction = useCallback((action: ActionDescriptor): void => {
    setLastAction(action);
  }, []);

  const node: UiComponentSceneNode = { type: "componentScene", surfaceId, controllerId, componentKind: "node-graph", nodeGraph: scene };

  return (
    <div style={{ display: "flex", height: "100%", width: "100%", flexDirection: "column" }}>
      <div style={{ position: "relative", flex: "1 1 auto", minHeight: 0 }}>
        <NodeGraphHost node={node} onAction={onAction} />
      </div>
      <pre data-testid="node-graph-host-debug" style={{ margin: 0, padding: 4, fontSize: 11 }}>
        {JSON.stringify({ lastAction })}
      </pre>
    </div>
  );
}
//#endregion StoryHost

const meta = {
  title: "🛠️framework🔌️hosts/NodeGraphHost",
  component: NodeGraphStoryHost,
  parameters: { layout: "fullscreen" },
  tags: ["autodocs"],
} satisfies Meta<typeof NodeGraphStoryHost>;

export default meta;

type Story = StoryObj<typeof meta>;

/** 🕸️ Default DAG engine composes the OS NodeGraph `GraphSession` through `WasmGraphSurface`. */
export const Workflow: Story = {
  args: { scene: WORKFLOW_SCENE, controllerId: "s-play", surfaceId: "s.play.workflow" },
  parameters: { wasm: ["node-graph"] },
};

/** 🌊️ Flow engine — `FlowGraphCanvasHost` against the real `flow_core` `FlowSession`, routed by `capabilitiesJson.engine === "flow"` (`isFlowGraphScene`). */
export const FlowGraph: Story = {
  args: { scene: FLOW_GRAPH_SCENE, controllerId: "flow-play", surfaceId: "flow.play.canvas" },
  parameters: { wasm: ["flow"] },
};

/** 🏷️ Every mark tone on a node, plus a marked wire and a marked port; hover an element for its label, switch the theme for both palettes. */
export const Marks: Story = {
  args: { scene: MARKED_SCENE, controllerId: "s-play", surfaceId: "s.play.marks" },
  parameters: { wasm: ["node-graph"] },
};
