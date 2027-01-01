// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/NodeGraph/component.tsx
/** 🕸️ `NodeGraph` — the node-graph/flow program scene host: wasm dag-engine canvas surface,
 * the flow-engine (React Flow) canvas host, the catalogue double-click spotlight, label/slider/marquee
 * canvas overlays shared by both engines, and the SSR-safe `Diagram`-based fallback. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { pointerPressButtonV1, selectionToggleModifierV1 } from "@semio-tech/ui/modules/keybinding-text-interpretation";
import { surfaceActionArgs } from "../🗣️Interpreter/🌉️scene-host-contract/surface-action.ts";
import { decodeDagSelectionJson } from "@semio-tech/framework/infinite/board/io/text/dag-input";
import type { DagSelectionDomains } from "@semio-tech/framework/infinite/board/schema/dag-input";
import { editorCanvasOwnsKey } from "../⌨️editor-input/🟦️.ts";
import * as React from "../⚛️react-port/🟦️.ts";
import { ownWheel } from "../🛞️own-wheel/🟦️.ts";
import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState
} from "../⚛️react-port/🟦️.ts";
import {
  Button,
  SharedBorderPrompt,
  CanvasPickMenu,
  ContextMenuController,
  DiagramLiveRegion,
  pickMostSpecificCanvasTarget,
  SelectionMarquee,
  SharedBorderRow,
  SharedBorderRowCell,
  useDiagramTranslate,
  useLabel,
  useUiTranslation,
  type CanvasPickTarget
} from "@semio-tech/ui-react";
import {
  nodeGraphActions,
  type ComponentSceneHostProps,
  type NodeGraphScene,
  type PluginContextMenuSurfaceTarget,
  type PresencePeer
} from "@semio-tech/framework";
import { mapContextMenuSpecs, useWindowSurfaceMenuV1 } from "../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import { parseJsonArray, selectionGroupsFromDomains, useAppCatalogue, WindowInstanceIdContext } from "@semio-tech/framework-os/modules/renderer/engine/elements/Interpreter/scene-host-contract";
import { isFlowGraphScene } from "@semio-tech/framework-os/modules/renderer/engine/elements/WasmSessionLoader";
import { useUIFindSafe } from "@semio-tech/framework-os/modules/renderer/engine/elements/ShellSearch";
import {
  catalogueConversions,
  flowJsonText,
  type GraphKeyboardPort,
  graphPinchWheelPlan,
  handleGraphKeyboard,
  nodeGraphEditRows,
  nodeGraphInputDecodeControl,
  publishNodeGraphSelection
} from "./🧰️graph-core/🟦️.ts";
import { GraphControls } from "./🎛️controls/🟦️.tsx";
import { FlowKeyboardConnection } from "./🔌️keyboard-connection/🟦️.tsx";
import { FlowSpotlight } from "./🪄️catalogue-spotlight/🟦️.tsx";
import { parseWireDrop, wireDropSections } from "./🪢️wire-drop/🟦️.ts";
import { declaredWireRow, editRowOptIn } from "./✍️edit-rows/🟦️.ts";
import { DiagramGraphFallback } from "./🔷️diagram-node/🟦️.tsx";
import { WasmGraphSurface } from "./🧭️wasm-graph-surface/🟦️.tsx";
import { GraphAccessibleOutline, type GraphOutlineActions, type GraphOutlineLabels } from "./♿️outline/🟦️.tsx";
import { graphEvaluation, GraphEvaluationBar, type GraphEvaluationLabels } from "./⏳️evaluation/🟦️.tsx";
import { GraphProvisionalMarks, provisionalMarks, provisionalNodes } from "./✋️provisional/🟦️.tsx";
import { useFlowKeys } from "./⌨️flow-keys/🟦️.ts";
import { useFlowViewTools } from "./🪟️view-tools/🟦️.ts";
import { catalogueProblems, catalogueTranslations, localizeCatalogueSections } from "./🧩️extension-texts/🟦️.ts";
import { droppedNodeRows } from "./🧲️placement/🟦️.ts";
import { GraphNoteEditor, GraphSliderOverlays, parseDagMinimapWidgetOccluder, SelectionAlignChrome } from "./🖼️dag-overlays/🟦️.tsx";
import { issueFlowGestureStep, observeFlowTask, readFlowTask } from "./🔄️flow-session-sync/🟦️.ts";
import { flowGestureIsCameraPan, flowSurfaceCanvasKey } from "./🧷️flow-canvas-contract/🟦️.ts";
import { useFlowSurfaceState, type FlowGraphCanvasHostProps } from "./🧱️flow-surface-state/🟦️.ts";
import { operatorInputEditors } from "./🎛️operator-inputs/🟦️.ts";
import { parseCanvasLabelFrame } from "./🔤️canvas-labels/🟦️.ts";
import { OperatorInputEditors, type OperatorInputLabels } from "./🎛️operator-inputs/🖱️editors/🟦️.tsx";
import { ClusterPathBar, useClusterLevels, type ClusterPathLabels } from "./🗂️cluster-level/🧭️path-bar/🟦️.tsx";
import { functionSections } from "./🗂️cluster-level/📞️functions/🟦️.ts";
import { useFlowDispatchAndGestures } from "./🎬️flow-gestures/🟦️.ts";
import { useFlowOverlayAndRender } from "./🎨️flow-overlay-render/🟦️.ts";
import { useFlowCanvasSurface } from "./📏️flow-canvas-surface/🟦️.ts";
import { useFlowInteractionPublication } from "./🧾️flow-interaction-lane/🟦️.ts";
import { useFlowSessionAttach } from "./🔌️flow-session-attach/🟦️.ts";
import { GraphShortcutHelp } from "./❔️shortcut-help/🟦️.tsx";
import { GraphEmptyHint, GraphSearchButton, touchSearchAvailable } from "./🫥️empty-hint/🟦️.tsx";
import { graphKeyIntent } from "./⌨️keymap/🟦️.ts";
import { useCanvasAdditions } from "./🗒️annotations/🪝️canvas/🟦️.tsx";
import { useFlowPickAndSpotlight, type FlowCoreAfterFlowPickAndSpotlight } from "./🎯️flow-pick-spotlight/🟦️.ts";
// #endregion 🔌️Adapters

export {
  flowAddWidgetArgs,
  GRAPH_WHEEL_ZOOM_NOTCH,
  type GraphPinchWheelCall,
  graphPinchWheelPlan,
  nodeGraphConnectionIsValid,
  nodeGraphEditRows,
  nodeGraphHoverActionArgs,
  nodeGraphPickChannel,
  nodeGraphSelectionActionArgs,
  nodeGraphViewportActionArgs,
  parseNodeGraphSessionViewport,
  portValueTypes,
  portValueTypesCompatible,
  resolveHostSnapshotWidgetInstanceId,
  wireRefusalLabelOptions
} from "./🧰️graph-core/🟦️.ts";

export {
  type CatalogueAppDragPayload,
  catalogueGhostDescriptorJson,
  type FlowCatalogueGroup,
  type FlowCatalogueItem,
  flowCatalogueItemDescriptor,
  type FlowCatalogueSection,
  flowRankCatalogueSuggestions,
  flowSpotlightSuggestionListScrollClass,
  parseCatalogueAppDragPayload
} from "./🪄️catalogue-spotlight/🟦️.tsx";

export {
  workflowNodesToDiagramNodes
} from "./🔷️diagram-node/🟦️.tsx";

export {
  alignModeToDag,
  computeDagMarqueeOverlay,
  DAG_CONTENT_FIT_PADDING_PX,
  DAG_CONTENT_FRAMED_MIN_COVERAGE,
  DAG_CONTENT_REFIT_MAX_COVERAGE,
  type DagCameraState,
  dagContentBounds,
  type DagContentBounds,
  dagContentCoverage,
  dagElementInteractionChrome,
  dagFitCamera,
  type DagMarqueeOverlay,
  type DagPreselectSnapshot,
  dagScreenToWorld,
  type DagSelectionBounds,
  type DagSliderOverlayRow,
  dagStartupCamera,
  dagWorldToScreen,
  type FlowGraphSurfaceProbe,
  GraphSliderOverlays,
  nodeGraphContentSignature,
  paintDagLabelOverlays,
  parseDagCameraState,
  parseDagMinimapWidgetCursor,
  parseDagMinimapWidgetOccluder,
  parseDagNodeIdArray,
  parseDagOverlayCamera,
  parseDagPreselectJson,
  parseDagSelectionUnionBoundsScreen,
  parseDagSliderOverlays,
  sceneToSyncJson,
  sceneToSyncPack,
  SelectionAlignChrome
} from "./🖼️dag-overlays/🟦️.tsx";
export { resizeCanvasBackingStore } from "../📐️Canvas2dHost/📏️backing-store/🟦️.ts";

export {
  createFlowSharedPayloadCoalescer,
  FLOW_SHARED_PAYLOAD_COALESCE_MS,
  type FlowSharedPayloadCoalescerPorts
} from "./🔄️flow-session-sync/🟦️.ts";

export {
  createNodeGraphInteractionLedger,
  type NodeGraphHoverMark,
  nodeGraphHoverMarkKey,
  nodeGraphSelectionMarkKey,
  type NodeGraphSelectionMarks
} from "./🫱️interaction-publication/🟦️.ts";

export {
  createFlowCameraGesture,
  FLOW_CAMERA_GESTURE_SETTLE_MS,
  type FlowCameraGesturePorts,
  flowGestureIsCameraPan,
  flowSurfaceCanvasKey,
  flowSurfaceRenderAllowed
} from "./🧷️flow-canvas-contract/🟦️.ts";

//#region 🔖️NodeGraphHost
//#region NodeGraphHost
//#region Helpers
// 🚪️ Exported (unlike the rest of this Helpers subregion) — `TextEditorHost` in the sibling `✏️TextEditor`
// element also needs the SSR-safe client-mount gate; shared here rather than duplicated.
export const useClient = () => {
  const [client, setClient] = useState(false);
  useEffect(() => setClient(true), []);
  return client;
};

export function PeerSelectionCount({ count }: { readonly count: number }) {
  const selected = useLabel("ui.presence.selected", { count });
  return <span className="shrink-0">{selected}</span>;
}

function PresencePeersOverlay({ peers }: { readonly peers: readonly PresencePeer[] }) {
  if (peers.length === 0) return null;
  return (
    <SharedBorderRow orientation="vertical" framed={false} data-presence-peers="" scrollable className="max-h-32">
      {peers.map((peer) => (
        <SharedBorderRowCell key={peer.clientId} className="justify-between gap-2 text-muted-foreground">
          <span className="truncate font-medium text-foreground">{peer.name}</span>
          <PeerSelectionCount count={peer.selectionCount} />
        </SharedBorderRowCell>
      ))}
    </SharedBorderRow>
  );
}
/**
 * 🪜️ The graph host's root class. `isolate` is load-bearing: it keeps this host's OWN layer numbers —
 * the full-bleed pointer overlay at `z-30`, the label canvas at `z-40`, the marquee at `z-50` — inside
 * its own stacking context.
 *
 * Without it those raw numbers competed directly with the shell's z ladder (`--z-pane: 20`,
 * `🖌️ui/🎨️.css`), so the pointer overlay painted ON TOP of the window's floating pane chrome and ate
 * every click on `Window Options` (which is where the LOD picker lives), `Actions` and `Utilities`.
 * The chips stayed visible and focusable and were completely dead to a pointer, while the same chips
 * on a sibling `World3dHost` window worked — that host has no such overlay. Measured on the React
 * serve 2026-09-14: `elementsFromPoint` over the chip's centre answered the graph overlay, and a
 * programmatic `.click()` opened the rail the pointer could not reach
 * (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
 */
export const NODE_GRAPH_HOST_CLASS = "semio-node-graph-host isolate relative h-full min-h-0 w-full overflow-hidden";

/** 🎯️ What THIS graph surface has selected, hovered and highlighted, exactly as the guest published it
 * in `NodeGraphScene` — the graph twin of `🌐️World3dHost`'s `data-selection-json`.
 *
 * A node picked from the Artifact panel's outline row, from the canvas, or by a traversal chord is one
 * and the same `graph`-domain selection, and until this existed the ONLY surface in the shell that
 * published a selection lane was the 3D pane — whose ids are mesh ids (`extrude@solid`), never node ids.
 * So "selecting through the document panel does not select" could not be told from "the surface that
 * holds the selection never says so": measured on generation3d 6018, clicking
 * `panel:procedural-play-graph/height` marked its row and invoked `interactionSelect`, while the only
 * `[data-selection-json]` in the document was the preview's, with `selectedIds: []`
 * (`🗑️generated/react-reds/recon/recon.json` `doc-panel-select`). */
export function nodeGraphSurfaceSelectionDomV1(scene: NodeGraphScene | undefined): Record<string, unknown> {
  const hover = scene?.hover;
  return {
    selectedIds: [...(scene?.selection ?? [])],
    highlightedIds: [...(scene?.highlighted ?? [])],
    hoverTarget: hover?.edgeId ? { edgeId: hover.edgeId } : hover?.nodeId ? { nodeId: hover.nodeId, portId: hover.portId ?? null } : null,
    editable: scene?.editable ?? true,
  };
}
//#endregion Helpers

//#region Component
export function NodeGraphHost(props: ComponentSceneHostProps) {
  const windowInstanceId = React.useContext(WindowInstanceIdContext);
  const language = useUiTranslation().i18n.language;
  return language ? <LocalizedNodeGraphHost key={JSON.stringify([windowInstanceId, props.node.surfaceId, props.node.paneId ?? props.node.controllerId])} {...props} language={language} /> : null;
}

function LocalizedNodeGraphHost({ node, onAction: onDocumentAction, requestContextMenu, language }: ComponentSceneHostProps & { readonly language: string }) {
  const appCatalogue = useAppCatalogue();
  const graphHost = useRef<HTMLDivElement>(null);
  const levels = useClusterLevels(node.nodeGraph, appCatalogue?.operators, onDocumentAction, node.controllerId, node.surfaceId, graphHost);
  const { scene, onAction } = levels;
  const inCluster = levels.crumbs.length > 0;
  const clusterPathLabels: ClusterPathLabels = { path: useLabel("ui.nodeGraph.clusterPath"), root: useLabel("ui.nodeGraph.clusterRoot"), readOnly: useLabel("ui.nodeGraph.clusterReadOnly"), addInput: useLabel("ui.nodeGraph.clusterAddInput"), addOutput: useLabel("ui.nodeGraph.clusterAddOutput"), item: useLabel("ui.nodeGraph.clusterItem"), previousItem: useLabel("ui.nodeGraph.clusterPreviousItem"), nextItem: useLabel("ui.nodeGraph.clusterNextItem"), round: useLabel("ui.nodeGraph.clusterRound"), previousRound: useLabel("ui.nodeGraph.clusterPreviousRound"), nextRound: useLabel("ui.nodeGraph.clusterNextRound"), loading: useLabel("ui.nodeGraph.clusterValuesLoading"), cancel: useLabel("ui.nodeGraph.clusterValuesCancel"), ports: useLabel("ui.nodeGraph.clusterPorts"), inputs: useLabel("ui.nodeGraph.clusterInputs"), outputs: useLabel("ui.nodeGraph.clusterOutputs"), portName: useLabel("ui.nodeGraph.clusterPortName"), list: useLabel("ui.nodeGraph.clusterPortList"), moveUp: useLabel("ui.nodeGraph.clusterPortUp"), moveDown: useLabel("ui.nodeGraph.clusterPortDown"), remove: useLabel("ui.nodeGraph.clusterPortRemove") };
  const editable = scene?.editable ?? true;
  const parsedNodes = useMemo(() => scene?.nodes ?? [], [scene?.nodes]);
  const parsedEdges = useMemo(() => scene?.edges ?? [], [scene?.edges]);
  const findItems = useMemo(() => scene?.findItems ?? [], [scene?.findItems]);
  const presencePeers = useMemo(() => parseJsonArray<PresencePeer>(scene?.presencePeersJson), [scene?.presencePeersJson]);
  const isClient = useClient();
  const emptySceneLabel = useLabel("ui.host.emptyScene");
  const graphLabel = useLabel("ui.diagram.label");
  const graphRoleDescriptionLabel = useLabel("ui.diagram.roleDescription");
  const graphKeyboardHelpLabel = useLabel("ui.nodeGraph.keyboardHelp");
  const extensionTexts = useMemo(() => ({ translations: catalogueTranslations(appCatalogue), language }), [appCatalogue, language]);
  const outlineLabels: GraphOutlineLabels = {
    nodes: useLabel("ui.nodeGraph.nodes"), wires: useLabel("ui.nodeGraph.wires"), problems: useLabel("ui.nodeGraph.problems"), input: useLabel("ui.nodeGraph.input"), output: useLabel("ui.nodeGraph.output"), open: useLabel("ui.nodeGraph.unconnected"), value: useLabel("ui.nodeGraph.value"), result: useLabel("ui.nodeGraph.result"), items: useLabel("ui.nodeGraph.items"), more: useLabel("ui.nodeGraph.more"), previous: useLabel("ui.nodeGraph.previousEntries"), next: useLabel("ui.nodeGraph.nextEntries"), of: useLabel("ui.nodeGraph.entriesOf"), all: useLabel("ui.nodeGraph.allConnections"),
    kinds: { node: useLabel("ui.nodeGraph.kind.node"), neuron: useLabel("ui.nodeGraph.kind.neuron"), inputSlider: useLabel("ui.nodeGraph.kind.inputSlider"), inputNote: useLabel("ui.nodeGraph.kind.inputNote"), inputImage: useLabel("ui.nodeGraph.kind.inputImage"), variable: useLabel("ui.nodeGraph.kind.variable"), outputPreview: useLabel("ui.nodeGraph.kind.outputPreview"), outputAction: useLabel("ui.nodeGraph.kind.outputAction"), outputExport: useLabel("ui.nodeGraph.kind.outputExport"), cluster: useLabel("ui.nodeGraph.kind.cluster") },
    states: { ok: useLabel("ui.nodeGraph.state.ok"), queued: useLabel("ui.nodeGraph.state.queued"), computing: useLabel("ui.nodeGraph.state.computing"), error: useLabel("ui.nodeGraph.state.error"), blocked: useLabel("ui.nodeGraph.state.blocked"), skipped: useLabel("ui.nodeGraph.state.skipped"), disabled: useLabel("ui.nodeGraph.state.disabled") },
  };
  const outlineActionLabels = { duplicate: useLabel("ui.nodeGraph.duplicate"), group: useLabel("ui.nodeGraph.group"), ungroup: useLabel("ui.nodeGraph.ungroup"), rename: useLabel("ui.nodeGraph.renameCluster"), openCluster: useLabel("ui.nodeGraph.openCluster"), openDefinition: useLabel("ui.nodeGraph.openDefinition"), disable: useLabel("ui.nodeGraph.disable"), enable: useLabel("ui.nodeGraph.enable") };
  const connectionLabels = { open: useLabel("ui.nodeGraph.connectPorts"), sourceNode: useLabel("ui.nodeGraph.sourceNode"), sourcePort: useLabel("ui.nodeGraph.sourcePort"), targetNode: useLabel("ui.nodeGraph.targetNode"), targetPort: useLabel("ui.nodeGraph.targetPort"), choose: useLabel("ui.nodeGraph.choosePort"), connect: useLabel("ui.nodeGraph.connect"), cancel: useLabel("ui.nodeGraph.cancelConnection"), input: useLabel("ui.nodeGraph.input"), output: useLabel("ui.nodeGraph.output"), connections: useLabel("ui.nodeGraph.connections"), disconnect: useLabel("ui.nodeGraph.disconnect"), connected: useLabel("ui.nodeGraph.connected"), disconnected: useLabel("ui.nodeGraph.disconnected"), cancelled: useLabel("ui.nodeGraph.connectionCancelled") };
  const evaluationLabels: GraphEvaluationLabels = { computing: useLabel("ui.nodeGraph.evaluationProgress"), of: useLabel("ui.nodeGraph.evaluationOf"), cancel: useLabel("ui.nodeGraph.cancelEvaluation"), skipped: useLabel("ui.nodeGraph.state.skipped"), run: useLabel("ui.nodeGraph.evaluateAgain") };
  const graphNodesLabel = useLabel("ui.diagram.nodes");
  const graphEdgesLabel = useLabel("ui.diagram.edges");
  const graphKeyboardHelpId = React.useId();
  const diagramTranslate = useDiagramTranslate();
  const [keyboardFocusedNodeId, setKeyboardFocusedNodeId] = useState<string | null>(null);
  const keyboardPortRef = useRef<GraphKeyboardPort | null>(null);
  const [keyboardAnnouncement, setKeyboardAnnouncement] = useState("");
  const [shortcutsOpen, setShortcutsOpen] = useState(false);
  const presentNodeId = (id: string | null): string | null => (id !== null && parsedNodes.some((record) => record.id === id) ? id : null);
  const liveKeyboardFocusedNodeId = presentNodeId(keyboardFocusedNodeId);
  const pressedFocusRef = useRef(keyboardFocusedNodeId);
  pressedFocusRef.current = keyboardFocusedNodeId;

  const dispatch = useCallback(
    (action: string, args?: Record<string, unknown>) => {
      onAction({ controllerId: node.controllerId, action, args: surfaceActionArgs(node.surfaceId, args) });
    },
    [node.controllerId, node.surfaceId, onAction],
  );

  const findContext = useUIFindSafe();
  const onFindItemRef = useRef<(itemId: string) => void>(() => {});
  onFindItemRef.current = (itemId: string) => {
    const mediaNode = parsedNodes.find((entry) => entry.instanceId === itemId);
    if (!mediaNode) return;
    publishNodeGraphSelection(dispatch, scene?.interactionDomain, { nodeIds: [mediaNode.id] });
    dispatch("selectInstance", { instanceId: mediaNode.instanceId! });
  };

  useEffect(() => {
    if (!findContext?.setFindItems || findItems.length === 0) return;
    findContext.setFindItems(findItems);
  }, [findContext?.setFindItems, findItems]);

  useEffect(() => {
    if (!findContext?.setOnFindItem || findItems.length === 0) return;
    findContext.setOnFindItem((itemId) => onFindItemRef.current(itemId));
    return () => findContext.setOnFindItem?.(undefined);
  }, [findContext?.setOnFindItem, findItems.length]);

  const focusNode = useCallback((nodeId: string) => {
    setKeyboardFocusedNodeId(nodeId);
    keyboardPortRef.current?.focus(nodeId);
  }, []);

  const outlineActions: GraphOutlineActions = {
    labels: outlineActionLabels,
    editable,
    onOpen: levels.open,
    onRename: (nodeId) => keyboardPortRef.current?.rename?.(nodeId),
    onEdit: (operations) => dispatch(nodeGraphActions.edit, { operations }),
  };

  if (!scene) return <div className="semio-node-graph-empty">{emptySceneLabel}</div>;

  const useFlowEngine = isFlowGraphScene(scene.capabilitiesJson) || Boolean(scene.hostSnapshotJson);

  const evaluation = graphEvaluation(scene);

  return (
    <div
      ref={graphHost}
      className={NODE_GRAPH_HOST_CLASS}
      data-surface-id={node.surfaceId}
      data-status-json={scene.statusJson ?? undefined}
      data-host-snapshot-json={scene.hostSnapshotJson ?? undefined}
      data-selection-json={JSON.stringify(nodeGraphSurfaceSelectionDomV1(scene))}
      data-diagram-focused-node={liveKeyboardFocusedNodeId ?? undefined}
      role="application"
      tabIndex={0}
      aria-roledescription={graphRoleDescriptionLabel}
      aria-label={`${graphLabel} — ${parsedNodes.length} ${graphNodesLabel}, ${parsedEdges.length} ${graphEdgesLabel}`}
      aria-describedby={graphKeyboardHelpId}
      onKeyDown={(event) => {
        if (event.defaultPrevented || !editorCanvasOwnsKey(event.currentTarget, event.nativeEvent)) return;
        if (useFlowEngine && graphKeyIntent(event)?.kind === "help") {
          event.preventDefault();
          setShortcutsOpen(true);
          return;
        }
        if (evaluation?.phase === "running" && event.key === "Escape" && event.shiftKey) {
          event.preventDefault();
          event.stopPropagation();
          dispatch(evaluation.cancel);
          return;
        }
        if (inCluster && event.key === "Escape" && event.target === event.currentTarget) {
          event.preventDefault();
          levels.show(levels.crumbs.length - 1);
          return;
        }
        handleGraphKeyboard(event, editable, scene, presentNodeId(pressedFocusRef.current), keyboardPortRef.current, dispatch, (focusedId, announcement) => {
          pressedFocusRef.current = focusedId;
          setKeyboardFocusedNodeId(focusedId);
          setKeyboardAnnouncement(announcement);
        }, diagramTranslate);
      }}
    >
      <span id={graphKeyboardHelpId} className="sr-only">
        {graphKeyboardHelpLabel}
      </span>
      <DiagramLiveRegion text={keyboardAnnouncement} />
      <GraphAccessibleOutline scene={scene} texts={extensionTexts} labels={outlineLabels} actions={useFlowEngine ? outlineActions : undefined} onFocusNode={focusNode} />
      {isClient ? (
        useFlowEngine ? (
          <FlowGraphCanvasHost key={JSON.stringify(levels.crumbs.map((crumb) => crumb.id))} scene={scene} surfaceId={node.surfaceId} controllerId={node.controllerId} editable={editable} requestContextMenu={requestContextMenu} onAction={onAction} keyboardPort={keyboardPortRef} onOpenCluster={levels.open} functions={levels.functions} overlay={<>
            {editable && !inCluster && parsedNodes.length === 0 && <GraphEmptyHint language={language} onSearch={() => keyboardPortRef.current?.intent?.({ kind: "search" }, null)} />}
          </>} />
        ) : (
          <WasmGraphSurface scene={scene} surfaceId={node.surfaceId} controllerId={node.controllerId} editable={editable} requestContextMenu={requestContextMenu} onAction={onAction} keyboardPort={keyboardPortRef} />
        )
      ) : (
        <DiagramGraphFallback scene={scene} node={node} editable={editable} parsedNodes={parsedNodes} parsedEdges={parsedEdges} findItems={findItems} requestContextMenu={requestContextMenu} onAction={onAction} />
      )}
      {(useFlowEngine || inCluster || (evaluation && evaluation.phase !== "idle") || presencePeers.length > 0) && (
        <GraphControls>
          {evaluation && <GraphEvaluationBar evaluation={evaluation} labels={evaluationLabels} onAction={dispatch} />}
          {useFlowEngine && (
            <SharedBorderRow framed={false} wrap>
              <GraphShortcutHelp open={shortcutsOpen} onOpenChange={setShortcutsOpen} language={language} />
              {touchSearchAvailable(editable, useFlowEngine, inCluster, parsedNodes.length) && <GraphSearchButton language={language} onSearch={() => keyboardPortRef.current?.intent?.({ kind: "search" }, null)} />}
              {editable && <FlowKeyboardConnection key={JSON.stringify(levels.crumbs.map(({ id }) => id))} nodes={parsedNodes} edges={parsedEdges} conversions={catalogueConversions(appCatalogue)} labels={connectionLabels} dispatch={args => dispatch(nodeGraphActions.edit, args)} />}
            </SharedBorderRow>
          )}
          <ClusterPathBar levels={levels} editable={editable} labels={clusterPathLabels} />
          <PresencePeersOverlay peers={presencePeers} />
        </GraphControls>
      )}
    </div>
  );
}
//#endregion Component
//#endregion NodeGraphHost

/** 🧷️ The one core object `FlowGraphCanvasHost` threads through its hooks: each hook reads the bindings of the hooks before it and its own bag is merged in call order, so the hooks together run the statements the single closure used to run. A binding an earlier hook reads before a later hook declares it travels through `FlowForwardSlots`, assigned the moment its declaration runs. */
type FlowCore = FlowCoreAfterFlowPickAndSpotlight;

//#region 🔖️flow-graph-canvas-host
//#region FlowGraphCanvasHost
export function FlowGraphCanvasHost(props: FlowGraphCanvasHostProps) {
  const language = useUiTranslation().i18n.language;
  return language ? <LocalizedFlowGraphCanvasHost {...props} language={language} /> : null;
}

function LocalizedFlowGraphCanvasHost(props: FlowGraphCanvasHostProps & { readonly language: string }) {
  const core = {} as FlowCore;
  Object.assign(core, useFlowSurfaceState(props));
  Object.assign(core, useFlowDispatchAndGestures(core));
  Object.assign(core, useFlowOverlayAndRender(core));
  Object.assign(core, useFlowCanvasSurface(core));
  Object.assign(core, useFlowInteractionPublication(core));
  Object.assign(core, useFlowSessionAttach(core));
  Object.assign(core, useFlowPickAndSpotlight(core));

  const {
    surfaceId, controllerId, editable, requestContextMenu, windowInstanceId, sessionRef, schedulerRef, gpuCanvasRef,
    labelCanvasRef, containerRef, canvasGeneration, contextMenu, setContextMenu, contextMenuTitleLabel, wireRefusal,
    setWireRefusal, wireRefusalText, selectionBounds, marquee, labelStateJson, sliderStateJson, containerSize, spotlight,
    spotlightSections, dispatch, flowMenuKeysByActionId, shellContextMenuFallback, buildFlowMenuDispatch, cameraPanRef,
    cameraOnlyGestureEndRef, endGesture, publishCameraRef, wheelGesture, handleGesturePointerDown, sliderLane,
    gestureRecognizer, pinchLogScaleRef, paintOverlays, renderFlow, contextMenuRequestRef, handleGesturePointerUp,
    emitInteractionState, pickInteraction, clearGhostPreview, closeSpotlight, previewSpotlightItem, commitSpotlightItem,
    onDragOverCanvas, onDrop, onCanvasDoubleClick, applyWheel, sceneRef, scene, sessionUnavailable, retrySession
  } = core;
  const startMenu = useWindowSurfaceMenuV1(controllerId, surfaceId, editable && !!requestContextMenu, setContextMenu);
  const { exactEntry, noteEntry, closeNoteEntry } = useFlowKeys(core);
  const appCatalogue = useAppCatalogue();
  const { language } = props;
  const viewTools = useFlowViewTools(core, language, useLabel("ui.nodeGraph.tidySelection"));
  const noteLabel = useLabel("ui.nodeGraph.noteText");
  const clusterNameLabel = useLabel("ui.nodeGraph.clusterName");
  const provisionalLabel = useLabel("ui.nodeGraph.provisional");
  const canvasUnavailableLabel = useLabel("ui.host.canvasUnavailable");
  const retryLabel = useLabel("ui.common.retry");
  const additions = useCanvasAdditions({
    scene, catalogue: appCatalogue, language, camera: parseCanvasLabelFrame(labelStateJson).camera, size: containerSize, editable, dispatch,
    onWheel: (event) => {
      const rect = containerRef.current?.getBoundingClientRect();
      if (rect) applyWheel({ deltaX: event.deltaX, deltaY: event.deltaY, deltaMode: event.deltaMode, ctrlKey: event.ctrlKey, metaKey: event.metaKey, timeStamp: event.timeStamp, wheelDeltaY: (event.nativeEvent as { readonly wheelDeltaY?: number }).wheelDeltaY }, { x: event.clientX - rect.left, y: event.clientY - rect.top });
    },
  });
  const operatorInputLabels: OperatorInputLabels = { edit: useLabel("ui.nodeGraph.editInput"), reset: useLabel("ui.nodeGraph.resetInput"), apply: useLabel("ui.nodeGraph.applyInput"), tooLarge: useLabel("ui.nodeGraph.inputTooLarge") };

  return (
    <div
      ref={containerRef}
      className="relative h-full w-full"
      style={{ contain: "layout paint" }}
      onDragOver={onDragOverCanvas}
      onDragLeave={() => {
        if (!editable) return;
        clearGhostPreview();
      }}
      onDrop={onDrop}
      onContextMenu={(event) => {
        if (!editable || !requestContextMenu) return;
        event.preventDefault();
        event.stopPropagation();
        const request=++contextMenuRequestRef.current;
        void startMenu(event.currentTarget, async (openMenu, current, bind) => {
          const session = sessionRef.current;
          const container = containerRef.current;
          let widgetId: string | undefined;
          let hits: NonNullable<PluginContextMenuSurfaceTarget["hits"]> = [];
          let domains:DagSelectionDomains={nodes:[],edges:[],handles:[]};
          if (session) {
            try {
              domains=await decodeDagSelectionJson(flowJsonText(await readFlowTask(session.selectionDomainsJson())),nodeGraphInputDecodeControl(()=>sessionRef.current===session&&containerRef.current===container&&request===contextMenuRequestRef.current,()=>schedulerRef.current?.invalidate()));
            } catch {
              return;
            }
          }
          if (session && container) {
            const rect = container.getBoundingClientRect();
            const sx = event.clientX - rect.left;
            const sy = event.clientY - rect.top;
            try {
              const targets = JSON.parse(flowJsonText(await readFlowTask(session.pickTargetsAtScreenJson(sx, sy)))) as CanvasPickTarget[];
              hits = targets.map((target) => ({ domain: target.domain, id: target.id, label: target.label }));
              widgetId = pickMostSpecificCanvasTarget(targets)?.id;
            } catch {
              widgetId = undefined;
            }
          }
          if (!widgetId) {
            const hovered = session ? await readFlowTask(session.hoveredWidgetId()).catch(() => undefined) : undefined;
            widgetId = typeof hovered === "string" ? hovered : undefined;
          }
          if(!current()||sessionRef.current!==session||containerRef.current!==container||request!==contextMenuRequestRef.current)return;
          if (widgetId && !domains.nodes.includes(widgetId)) {
            domains = { nodes: [widgetId], edges: [], handles: [] };
            if (session) {
              observeFlowTask(session, "setSelection", session.setSelection(JSON.stringify(domains)));
              renderFlow();
            }
            dispatch("contextMenuAt", { id: widgetId });
          } else if (widgetId) {
            dispatch("contextMenuAt", { id: widgetId });
          }
          const menu = await openMenu(
            requestContextMenu,
            {
              menu: { id: "nodeGraph", args: null },
              surface: {
                surfaceId,
                kind: "nodeGraph",
                hits,
                selection: selectionGroupsFromDomains(domains),
              },
              point: { x: event.clientX, y: event.clientY },
            },
            (specs) => mapContextMenuSpecs(specs, buildFlowMenuDispatch(widgetId, event.clientX, event.clientY), flowMenuKeysByActionId),
            shellContextMenuFallback,
          );
          if (!menu) return;
          if(!current()||sessionRef.current!==session||containerRef.current!==container||request!==contextMenuRequestRef.current)return;
          const tidy = viewTools.tidyMenuItem(domains.nodes.length);
          const bounds = containerRef.current!.getBoundingClientRect();
          const added = additions.menuItems({ x: event.clientX - bounds.left, y: event.clientY - bounds.top }, domains.nodes);
          setContextMenu({ x: event.clientX, y: event.clientY, widgetId, ...menu, items: [...menu.items, ...bind([...(tidy ? [tidy] : []), ...added])] });
          paintOverlays();
        });
      }}
    >
      <canvas key={flowSurfaceCanvasKey(surfaceId, canvasGeneration)} ref={gpuCanvasRef} className="absolute inset-0 block h-full w-full" />
      {sessionUnavailable && (
        <div className="absolute inset-0 z-50 flex bg-background p-2">
          <SharedBorderPrompt message={canvasUnavailableLabel} alert>
            <Button icon="rotate-ccw" text={retryLabel} onClick={retrySession} />
          </SharedBorderPrompt>
        </div>
      )}
      {additions.layers}
      <canvas ref={labelCanvasRef} className="pointer-events-none absolute inset-0 z-40" />
      <GraphSliderOverlays
        scopeId={JSON.stringify([windowInstanceId, controllerId, surfaceId])}
        stateJson={sliderStateJson}
        logicalW={containerSize.w}
        logicalH={containerSize.h}
        editable={editable}
        editRequest={exactEntry}
        occluderRect={parseDagMinimapWidgetOccluder(labelStateJson)}
        onSliderChange={(widgetId, value) => {
          const session = sessionRef.current;
          if (!session) return;
          observeFlowTask(session, "setSliderValue", session.setSliderValue(widgetId, value));
          sliderLane(widgetId).offer(value);
          renderFlow();
          paintOverlays();
        }}
        onSliderCommit={(widgetId, value) => sliderLane(widgetId).commit(value)}
        onSliderAbort={(widgetId, reason) => sliderLane(widgetId).abort(reason)}
        onSliderPointerDown={() => handleGesturePointerDown()}
        onSliderPointerUp={() => handleGesturePointerUp()}
      />
      {selectionBounds ? (
        <>
          <div className="pointer-events-none absolute z-20 border-2 border-accent" style={{ left: selectionBounds.x, top: selectionBounds.y, width: selectionBounds.width, height: selectionBounds.height }} />
          {editable && (scene.selection?.length ?? 0) > 1 ? (
            <SelectionAlignChrome
              bounds={selectionBounds}
              onAlign={(mode) => {
                const session = sessionRef.current;
                if (session)
                  issueFlowGestureStep(session.alignSelection(mode), (value) => {
                    if (sessionRef.current !== session) return;
                    const operations = nodeGraphEditRows(flowJsonText(value));
                    if (operations.length > 0) dispatch(nodeGraphActions.edit, { operations });
                  });
                paintOverlays();
              }}
            />
          ) : null}
        </>
      ) : null}
      {marquee ? (
        marquee.kind === "lasso" ? (
          <SelectionMarquee className="z-50" coverage={marquee.coverage ?? "full"} shape="polygon" points={marquee.points ?? []} />
        ) : (
          <SelectionMarquee className="z-50" coverage={marquee.coverage ?? "full"} shape="rect" rect={{ x: marquee.x ?? 0, y: marquee.y ?? 0, width: marquee.width ?? 0, height: marquee.height ?? 0 }} />
        )
      ) : null}
      <div
        className="absolute inset-0 z-30 touch-none"
        data-gesture-surface="flow"
        onPointerDown={(event) => {
          const rect = event.currentTarget.getBoundingClientRect();
          const verdict = gestureRecognizer.down({ pointerId: event.pointerId, x: event.clientX - rect.left, y: event.clientY - rect.top });
          if (verdict.kind === "pinchBegin") {
            const session = sessionRef.current;
            pinchLogScaleRef.current = 0;
            cameraPanRef.current = false;
            cameraOnlyGestureEndRef.current = false;
            setWireRefusal(null);
            pickInteraction.onCanvasPointerCancel();
            for (const tracked of gestureRecognizer.pointers) event.currentTarget.setPointerCapture?.(tracked.pointerId);
            endGesture("gesture");
            if (session) issueFlowGestureStep(session.pointerCancelScreen(), () => schedulerRef.current?.invalidate());
            return;
          }
          if (verdict.kind !== "single") return;
          if (!editable) return;
          if (event.button === 2) return;
          const session = sessionRef.current;
          if (!session) return;
          const client = { x: event.clientX, y: event.clientY };
          try {
            event.currentTarget.setPointerCapture(event.pointerId);
          } catch {}
          pickInteraction.onCanvasPointerDown(client);
          cameraPanRef.current = flowGestureIsCameraPan(event.button, event.buttons);
          issueFlowGestureStep(session.pointerDownScreen(event.clientX - rect.left, event.clientY - rect.top, pointerPressButtonV1(event), event.shiftKey, selectionToggleModifierV1(event), event.altKey, cameraPanRef.current));
          handleGesturePointerDown();
        }}
        onPointerMove={(event) => {
          const session = sessionRef.current;
          if (!session) return;
          const rect = event.currentTarget.getBoundingClientRect();
          const verdict = gestureRecognizer.move({ pointerId: event.pointerId, x: event.clientX - rect.left, y: event.clientY - rect.top });
          if (verdict.kind === "pinch") {
            const plan = graphPinchWheelPlan(verdict.step, pinchLogScaleRef.current);
            pinchLogScaleRef.current = plan.pendingLogScale;
            if (plan.calls.length === 0) return;
            for (const call of plan.calls) issueFlowGestureStep(session.wheelScreen(call.sx, call.sy, call.deltaX, call.deltaY, call.zoomGesture));
            wheelGesture.tick();
            core.cameraDriver.reset();
            return;
          }
          if (verdict.kind !== "single") return;
          pickInteraction.onCanvasPointerMove({ x: event.clientX, y: event.clientY });
          issueFlowGestureStep(session.pointerMoveScreen(event.clientX - rect.left, event.clientY - rect.top, event.shiftKey, selectionToggleModifierV1(event), event.altKey));
          schedulerRef.current?.invalidate();
        }}
        onPointerUp={(event) => {
          const verdict = gestureRecognizer.up(event.pointerId);
          if (verdict.kind === "pinchEnd") pinchLogScaleRef.current = 0;
          if (verdict.kind !== "single") return;
          if (event.button === 2) return;
          const session = sessionRef.current;
          if (!session) return;
          const rect = event.currentTarget.getBoundingClientRect();
          const client = { x: event.clientX, y: event.clientY };
          try {
            if (event.currentTarget.hasPointerCapture(event.pointerId)) event.currentTarget.releasePointerCapture(event.pointerId);
          } catch {}
          pickInteraction.onCanvasPointerUp(client, { shift: event.shiftKey, ctrlOrMeta: selectionToggleModifierV1(event), alt: event.altKey });
          setWireRefusal(null);
          const wasCameraPan = cameraPanRef.current;
          cameraPanRef.current = false;
          cameraOnlyGestureEndRef.current = wasCameraPan;
          issueFlowGestureStep(session.pointerUpScreen(event.clientX - rect.left, event.clientY - rect.top, event.shiftKey, selectionToggleModifierV1(event), event.altKey), (value) => {
            const operations = droppedNodeRows(nodeGraphEditRows(flowJsonText(value)), sceneRef.current.nodes ?? [], sceneRef.current.edges ?? [], catalogueConversions(appCatalogue));
            if (operations.length > 0) dispatch(nodeGraphActions.edit, { operations });
            observeFlowTask(session, "takeWireDropJson", session.takeWireDropJson(), (result) => {
              const drop = parseWireDrop(flowJsonText(result));
              if (!drop) return;
              const row = declaredWireRow(editRowOptIn(sceneRef.current.capabilitiesJson, editable), drop);
              if (row) dispatch(nodeGraphActions.edit, { operations: [row] });
              else core.openSpotlightForWire(drop);
            });
          });
          core.cameraDriver.reset();
          handleGesturePointerUp();
          if (wasCameraPan) publishCameraRef.current();
          else emitInteractionState();
        }}
        onPointerCancel={(event) => {
          const verdict = gestureRecognizer.up(event.pointerId);
          if (verdict.kind === "pinchEnd") pinchLogScaleRef.current = 0;
          if (verdict.kind !== "single") return;
          const session = sessionRef.current;
          try {
            if (event.currentTarget.hasPointerCapture(event.pointerId)) event.currentTarget.releasePointerCapture(event.pointerId);
          } catch {}
          setWireRefusal(null);
          cameraPanRef.current = false;
          cameraOnlyGestureEndRef.current = false;
          pickInteraction.onCanvasPointerCancel();
          endGesture("gesture");
          if (!session) return;
          issueFlowGestureStep(session.pointerCancelScreen(), () => {
            schedulerRef.current?.invalidate();
            paintOverlays();
          });
        }}
        onPointerLeave={() => {
          setWireRefusal(null);
          pickInteraction.onCanvasPointerLeave();
        }}
        onDoubleClick={onCanvasDoubleClick}
        ref={ownWheel}
        onWheel={(event) => {
          const rect = event.currentTarget.getBoundingClientRect();
          const { deltaX, deltaY, deltaMode, ctrlKey, metaKey, timeStamp } = event;
          applyWheel({ deltaX, deltaY, deltaMode, ctrlKey, metaKey, timeStamp, wheelDeltaY: (event.nativeEvent as { readonly wheelDeltaY?: number }).wheelDeltaY }, { x: event.clientX - rect.left, y: event.clientY - rect.top });
        }}
      />
      {props.overlay}
      <GraphProvisionalMarks ids={provisionalNodes(scene.capabilitiesJson)} marks={provisionalMarks(provisionalNodes(scene.capabilitiesJson), parseCanvasLabelFrame(labelStateJson), containerSize, scene.hostSnapshotJson)} label={provisionalLabel} />
      {editable ? (
        <OperatorInputEditors
          size={containerSize}
          editors={operatorInputEditors(parseCanvasLabelFrame(labelStateJson), containerSize, scene.hostSnapshotJson, appCatalogue, language, scene.nodes)}
          labels={operatorInputLabels}
          onSet={(nodeId, key, value) => dispatch(nodeGraphActions.edit, { operations: [{ operation: "setNodeParam", nodeId, key, value }] })}
        />
      ) : null}
      {noteEntry ? <GraphNoteEditor key={noteEntry.widgetId} label={noteEntry.field === "text" ? noteLabel : clusterNameLabel} text={noteEntry.text} at={noteEntry.at} onClose={closeNoteEntry} /> : null}
      {wireRefusal ? (
        <SharedBorderRow
          role="status"
          aria-live="polite"
          overlay="chip"
          data-wire-refusal-json={JSON.stringify(wireRefusal)}
          className="pointer-events-none absolute bottom-2 left-1/2 z-30 -translate-x-1/2 px-2 py-1 text-[0.6875rem] text-destructive"
        >
          {wireRefusalText}
        </SharedBorderRow>
      ) : null}
      <CanvasPickMenu request={pickInteraction.pickMenu} hoveredKey={pickInteraction.menuHoveredKey} onHoverKey={pickInteraction.onMenuHoverKey} onPick={pickInteraction.onMenuPick} onDismiss={pickInteraction.dismissPickMenu} />
      {spotlight ? (
        <FlowSpotlight state={spotlight} sections={spotlight.wire ? localizeCatalogueSections(wireDropSections(spotlightSections, scene.operators ?? appCatalogue.operators ?? [], spotlight.wire, catalogueConversions(appCatalogue)), appCatalogue, language) : [...functionSections(props.functions ?? [], language), ...localizeCatalogueSections(spotlightSections, appCatalogue, language), ...additions.sections]} problems={catalogueProblems(spotlightSections, appCatalogue, language)} onPreview={(item) => previewSpotlightItem(item && (additions.owns(item) || item.kind === "call") ? null : item)} onCommit={(item) => {
          if (!additions.owns(item)) return commitSpotlightItem(item);
          additions.commit(item, spotlight.world);
          closeSpotlight();
        }} onClose={closeSpotlight} />
      ) : null}
      <ContextMenuController
        title={contextMenuTitleLabel}
        open={contextMenu != null}
        position={contextMenu ?? { x: 0, y: 0 }}
        items={contextMenu?.items ?? []}
        onOpenChange={(open) => {
          if (!open) setContextMenu(null);
        }}
      />
    </div>
  );
}
//#endregion FlowGraphCanvasHost
//#endregion 🔖️flow-graph-canvas-host
//#endregion 🔖️NodeGraphHost
