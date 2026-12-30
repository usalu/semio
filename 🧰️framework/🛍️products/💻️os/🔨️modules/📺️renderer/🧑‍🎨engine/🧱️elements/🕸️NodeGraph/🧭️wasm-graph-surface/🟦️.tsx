import { pointerPressButtonV1, selectionToggleModifierV1 } from "@semio-tech/ui/modules/keybinding-text-interpretation";
import { Surface } from "@semio-tech/ui-react";
import * as React from "../../⚛️react-port/🟦️.ts";
import { ownWheel } from "../../🛞️own-wheel/🟦️.ts";
import { WasmCanvas } from "@semio-tech/framework/canvas/react-renderer";
import { CanvasPickMenu, ContextMenuController, SelectionMarquee, type CanvasPickTarget } from "@semio-tech/ui-react";
import { type ActionDescriptor, type ContextMenuItemSpec, type NodeGraphScene, type PluginContextMenuRequest, type PluginContextMenuSurfaceTarget } from "@semio-tech/framework";
import { useWindowSurfaceMenuV1 } from "../../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import { parseSelectionDomainsFromSession, selectionGroupsFromDomains } from "@semio-tech/framework-os/modules/renderer/engine/elements/Interpreter/scene-host-contract";
import { type GraphKeyboardPort, graphPinchWheelPlan } from "../🧰️graph-core/🟦️.ts";
import { createGraphWheelClassifier, graphWheelZoomFactor } from "../🎥️camera/🟦️.ts";
import { alignModeToDag, dagScreenToWorld, GraphSliderOverlays, SelectionAlignChrome } from "../🖼️dag-overlays/🟦️.tsx";
import { CATALOGUE_DRAG_MIME, useCatalogueDrag } from "@semio-tech/ui-react";
import { nodeGraphActions } from "@semio-tech/framework";
import { editRowOptIn, paletteInsertRow } from "../✍️edit-rows/🟦️.ts";
import { DEFAULT_NODE_GRAPH_VIEWPORT } from "../🧰️graph-core/🟦️.ts";
import { useGraphPaletteDrop } from "../🧲️palette-drop/🟦️.ts";
import { useWindowInstanceIdState } from "./🔶️window-instance-id/🟦️.tsx";
import { useDispatchGraphEditsState } from "./🔸️dispatch-graph-edits/🟦️.tsx";

//#region 🔖️NodeGraphHost
//#region WasmGraphSurface
export function WasmGraphSurface({
  scene,
  surfaceId,
  controllerId,
  editable,
  requestContextMenu,
  onAction,
  keyboardPort,
}: {
  readonly scene: NodeGraphScene;
  readonly surfaceId: string;
  readonly controllerId: string;
  readonly editable: boolean;
  readonly requestContextMenu?: (request: PluginContextMenuRequest) => Promise<readonly ContextMenuItemSpec[]>;
  readonly onAction: (action: ActionDescriptor) => void;
  readonly keyboardPort: React.MutableRefObject<GraphKeyboardPort | null>;
}) {
  const transfer = useCatalogueDrag();
  const { sessionRef, paintOverlays, onCanvasResize, emitInteractionState, dispatch, containerRef, sceneRef, windowInstanceId, mapContextMenu, shellContextMenuFallback, setContextMenu, sessionFactory, onSessionReady, labelCanvasRef, selectionBounds, marquee, gestureRecognizer, pinchLogScaleRef, sliderStateJson, overlaySize, sliderLane, contextMenuTitleLabel, contextMenu } = useWindowInstanceIdState({ scene, onAction, controllerId, surfaceId });
  const startMenu = useWindowSurfaceMenuV1(controllerId, surfaceId, editable && !!requestContextMenu, setContextMenu);
  const { pickInteraction, dispatchGraphEdits } = useDispatchGraphEditsState({ keyboardPort, sessionRef, paintOverlays, emitInteractionState, dispatch, containerRef, sceneRef });
  const [wheelClassifier] = React.useState(() => createGraphWheelClassifier());
  const wheelLogScaleRef = React.useRef(0);
  const insertAt = (payload: string, clientX: number, clientY: number): boolean => {
    const rect = containerRef.current?.getBoundingClientRect();
    if (!payload || !rect) return false;
    const camera = (sessionRef.current?.viewport() as typeof DEFAULT_NODE_GRAPH_VIEWPORT | undefined) ?? scene.viewport ?? DEFAULT_NODE_GRAPH_VIEWPORT;
    const row = paletteInsertRow(editRowOptIn(scene.capabilitiesJson, editable), payload, dagScreenToWorld(camera, rect.width, rect.height, clientX - rect.left, clientY - rect.top));
    if (!row) return false;
    dispatch(nodeGraphActions.edit, { operations: [row] });
    return true;
  };
  useGraphPaletteDrop(containerRef, insertAt);
  return (
    <Surface
      ref={containerRef}
      className="relative h-full w-full"
      onContextMenu={(event) => {
        if (!editable || !requestContextMenu) return;
        event.preventDefault();
        event.stopPropagation();
        void startMenu(event.currentTarget, async (openMenu) => {
          const session = sessionRef.current;
          const container = containerRef.current;
          let hits: NonNullable<PluginContextMenuSurfaceTarget["hits"]> = [];
          let domains = { nodes: [] as string[], edges: [] as string[], handles: [] as string[] };
          if (session && container) {
            const rect = container.getBoundingClientRect();
            const sx = event.clientX - rect.left;
            const sy = event.clientY - rect.top;
            try {
              const targets = JSON.parse(session.pickTargetsAtScreenJson(sx, sy)) as CanvasPickTarget[];
              hits = targets.map((target) => ({ domain: target.domain, id: target.id, label: target.label }));
            } catch {
              hits = [];
            }
            try {
              domains = session.selectionDomainsJson ? parseSelectionDomainsFromSession(session.selectionDomainsJson()) : { nodes: session.selectedNodeIds(), edges: [], handles: [] };
            } catch {
              domains = { nodes: [], edges: [], handles: [] };
            }
          }
          const menu = await openMenu(
            requestContextMenu,
            {
              menu: { id: "nodeGraph", args: null },
              surface: { surfaceId, kind: "nodeGraph", hits, selection: selectionGroupsFromDomains(domains) },
              point: { x: event.clientX, y: event.clientY },
            },
            mapContextMenu,
            shellContextMenuFallback,
          );
          if (!menu) return;
          setContextMenu({ x: event.clientX, y: event.clientY, ...menu });
        });
      }}
      onPointerUp={emitInteractionState}
      onDragOver={(event) => {
        if (transfer.acceptsNative() && editRowOptIn(scene.capabilitiesJson, editable).insert) event.preventDefault();
      }}
      onDrop={(event) => {
        if (!transfer.acceptsNative()) return;
        const payload = event.dataTransfer.getData(CATALOGUE_DRAG_MIME) || event.dataTransfer.getData("text/plain") || transfer.payload() || "";
        if (insertAt(payload, event.clientX, event.clientY)) event.preventDefault();
      }}
    >
      <WasmCanvas className="absolute inset-0" sessionFactory={sessionFactory} onSessionReady={onSessionReady} onResize={onCanvasResize} enablePointer={false} />
      <canvas ref={labelCanvasRef} className="pointer-events-none absolute inset-0 z-40" />
      {selectionBounds ? <div className="pointer-events-none absolute z-20 border-2 border-accent" style={{ left: selectionBounds.x, top: selectionBounds.y, width: selectionBounds.width, height: selectionBounds.height }} /> : null}
      {marquee ? (
        marquee.kind === "lasso" ? (
          <SelectionMarquee className="z-50" coverage={marquee.coverage ?? "full"} shape="polygon" points={marquee.points ?? []} />
        ) : (
          <SelectionMarquee className="z-50" coverage={marquee.coverage ?? "full"} shape="rect" rect={{ x: marquee.x ?? 0, y: marquee.y ?? 0, width: marquee.width ?? 0, height: marquee.height ?? 0 }} />
        )
      ) : null}
      <div
        ref={ownWheel}
        className="absolute inset-0 z-30 touch-none"
        data-gesture-surface="dag"
        onPointerDown={(event) => {
          const rect = event.currentTarget.getBoundingClientRect();
          const verdict = gestureRecognizer.down({ pointerId: event.pointerId, x: event.clientX - rect.left, y: event.clientY - rect.top });
          if (verdict.kind === "pinchBegin") {
            const session = sessionRef.current;
            pinchLogScaleRef.current = 0;
            pickInteraction.onCanvasPointerCancel();
            for (const tracked of gestureRecognizer.pointers) event.currentTarget.setPointerCapture?.(tracked.pointerId);
            session?.pointerCancelScreen?.();
            session?.renderFrame();
            paintOverlays();
            return;
          }
          if (verdict.kind !== "single") return;
          if (!editable) return;
          if (event.button === 2) return;
          const session = sessionRef.current;
          if (!session?.pointerDownScreen) return;
          const client = { x: event.clientX, y: event.clientY };
          pickInteraction.onCanvasPointerDown(client);
          session.pointerDownScreen(event.clientX - rect.left, event.clientY - rect.top, pointerPressButtonV1(event), event.shiftKey, selectionToggleModifierV1(event), event.altKey);
          session.renderFrame();
          paintOverlays();
        }}
        onPointerMove={(event) => {
          const session = sessionRef.current;
          const rect = event.currentTarget.getBoundingClientRect();
          const verdict = gestureRecognizer.move({ pointerId: event.pointerId, x: event.clientX - rect.left, y: event.clientY - rect.top });
          if (verdict.kind === "pinch") {
            if (!session?.wheelScreen) return;
            const plan = graphPinchWheelPlan(verdict.step, pinchLogScaleRef.current);
            pinchLogScaleRef.current = plan.pendingLogScale;
            if (plan.calls.length === 0) return;
            for (const call of plan.calls) session.wheelScreen(call.sx, call.sy, call.deltaX, call.deltaY, call.zoomGesture);
            session.renderFrame();
            paintOverlays();
            return;
          }
          if (verdict.kind !== "single") return;
          if (!session?.pointerMoveScreen) return;
          const client = { x: event.clientX, y: event.clientY };
          pickInteraction.onCanvasPointerMove(client);
          session.pointerMoveScreen(event.clientX - rect.left, event.clientY - rect.top, event.shiftKey, selectionToggleModifierV1(event), event.altKey);
          session.renderFrame();
          paintOverlays();
        }}
        onPointerUp={(event) => {
          const session = sessionRef.current;
          const verdict = gestureRecognizer.up(event.pointerId);
          if (verdict.kind === "pinchEnd") {
            pinchLogScaleRef.current = 0;
            emitInteractionState();
          }
          if (verdict.kind !== "single") return;
          if (!session?.pointerUpScreen) return;
          const rect = event.currentTarget.getBoundingClientRect();
          const client = { x: event.clientX, y: event.clientY };
          pickInteraction.onCanvasPointerUp(client, { shift: event.shiftKey, ctrlOrMeta: selectionToggleModifierV1(event), alt: event.altKey });
          session.pointerUpScreen(event.clientX - rect.left, event.clientY - rect.top, event.shiftKey, selectionToggleModifierV1(event), event.altKey);
          session.renderFrame();
          emitInteractionState();
          dispatchGraphEdits();
        }}
        onPointerCancel={(event) => {
          const session = sessionRef.current;
          const verdict = gestureRecognizer.up(event.pointerId);
          if (verdict.kind === "pinchEnd") {
            pinchLogScaleRef.current = 0;
            emitInteractionState();
          }
          if (verdict.kind !== "single") return;
          pickInteraction.onCanvasPointerCancel();
          if (!session?.pointerCancelScreen) return;
          session.pointerCancelScreen();
          session.renderFrame();
          paintOverlays();
        }}
        onPointerLeave={() => pickInteraction.onCanvasPointerLeave()}
        onWheel={(event) => {
          const session = sessionRef.current;
          if (!session?.wheelScreen) return;
          const rect = event.currentTarget.getBoundingClientRect();
          const { deltaX, deltaY, deltaMode, ctrlKey, metaKey, timeStamp } = event;
          const sample = { deltaX, deltaY, deltaMode, ctrlKey, metaKey, timeStamp, wheelDeltaY: (event.nativeEvent as { readonly wheelDeltaY?: number }).wheelDeltaY };
          const kind = wheelClassifier(sample);
          const sx = event.clientX - rect.left;
          const sy = event.clientY - rect.top;
          if (kind === "pan") session.wheelScreen(sx, sy, -deltaX, -deltaY, false);
          else {
            const plan = graphPinchWheelPlan({ centroidX: sx, centroidY: sy, scale: graphWheelZoomFactor(sample, kind), panX: 0, panY: 0 }, wheelLogScaleRef.current);
            wheelLogScaleRef.current = plan.pendingLogScale;
            for (const call of plan.calls) session.wheelScreen(call.sx, call.sy, call.deltaX, call.deltaY, call.zoomGesture);
          }
          session.renderFrame();
          emitInteractionState();
        }}
      />
      {selectionBounds && editable && (scene.selection?.length ?? 0) > 1 ? (
        <SelectionAlignChrome
          bounds={selectionBounds}
          onAlign={(mode) => {
            const session = sessionRef.current;
            if (!session?.alignSelection) return;
            session.alignSelection(alignModeToDag(mode));
            dispatchGraphEdits();
            session.renderFrame();
            emitInteractionState();
          }}
        />
      ) : null}
      <GraphSliderOverlays
        scopeId={JSON.stringify([windowInstanceId, controllerId, surfaceId])}
        stateJson={sliderStateJson}
        logicalW={overlaySize.w}
        logicalH={overlaySize.h}
        editable={editable}
        onSliderChange={(widgetId, value) => sliderLane(widgetId).offer(value)}
        onSliderCommit={(widgetId, value) => sliderLane(widgetId).commit(value)}
        onSliderAbort={(widgetId, reason) => sliderLane(widgetId).abort(reason)}
      />
      <CanvasPickMenu request={pickInteraction.pickMenu} hoveredKey={pickInteraction.menuHoveredKey} onHoverKey={pickInteraction.onMenuHoverKey} onPick={pickInteraction.onMenuPick} onDismiss={pickInteraction.dismissPickMenu} />
      <ContextMenuController
        title={contextMenuTitleLabel}
        open={contextMenu != null}
        position={contextMenu ?? { x: 0, y: 0 }}
        items={contextMenu?.items ?? []}
        onOpenChange={(open) => {
          if (!open) setContextMenu(null);
        }}
      />
    </Surface>
  );
}

//#endregion WasmGraphSurface
//#endregion 🔖️NodeGraphHost
