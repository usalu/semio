import { useCallback, useEffect, useMemo, useRef } from "../⚛️react-port/🟦️.ts";
import { registerSurfacePointV1 } from "../🛠️ShellHelpers/📍️surface-point/🟦️.ts";
import { screenToWorldLogical } from "./📷️camera-math/🟦️.ts";
import { focusDrawingSurfaceV1 } from "../🏛️ShellHost/⌨️gesture-keys/🟦️.ts";
import { Surface, useLabel } from "@semio-tech/ui-react";
import { WasmCanvas } from "@semio-tech/framework/canvas/react-renderer";
import { ContextMenuController } from "@semio-tech/ui-react";
import { type ComponentSceneHostProps } from "@semio-tech/framework";
import { Canvas2dGumballOverlay } from "./🧭️gumball/🟦️.tsx";
import { CanvasTextEditV1Field, canvasTextEditV1 } from "./🔤️text-edit/🟦️.tsx";
import { Canvas2dTextOverlay, parseCanvas2dTextOverlay } from "./🔤️text-overlay/🟦️.tsx";
import { canvasTextAheadV1, useCanvasTypeAheadV1 } from "./🔤️type-ahead/🟦️.tsx";
import { isEditableEventTarget, surfaceKeepsFocusV1 } from "../⌨️editor-input/🟦️.ts";
import { CanvasPresenceOverlayV1 } from "../👕️canvas-presence/🟦️.tsx";
import { CanvasNavigatorV1 } from "./🗺️navigator/🟦️.tsx";
import { CanvasColourVisionV1 } from "./👁️colour-vision/🟦️.tsx";
import { useSceneState } from "./🔶️scene/🟦️.tsx";
import { useSurfaceNameV1 } from "../🗣️Interpreter/🏷️surface-name/🟦️.ts";
import { GestureBarV1 } from "../🎛️gesture-bar/🟦️.tsx";
import { canvasCursorAtV1, canvasCursorZonesV1 } from "./🖱️cursors/🟦️.ts";
import { SelectionOutlineV1, selectionOutlineV1 } from "./🌳️outline/🟦️.tsx";
import { CanvasChartReadoutV1 } from "./📈️chart-readout/🟦️.tsx";
import { CanvasEmptyHintV1 } from "./🕳️empty-hint/🟦️.tsx";
import { useCanvasKeyboardCursorV1 } from "./🎯️keyboard-cursor/🟦️.tsx";
import { canvasEmptyStateV1, canvasGestureFlagsV1 } from "./🧭️navigation/🟦️.ts";
import { SurfaceEmptyStateOverlayV1 } from "../🈳️empty-state/🟦️.tsx";
import { usePublishCatalogueDragState } from "./🔸️publish-catalogue-drag/🟦️.tsx";
import { useContextMenu } from "./🟠️context-menu/🟦️.tsx";

export function Canvas2dHost({ node, onAction, requestContextMenu }: ComponentSceneHostProps) {
  const cancelKeyboardGesture = useRef<() => void>(() => {});
  const physicalContact = useRef(false);
  const chartTouchTap = useRef<((clientX: number, clientY: number) => void) | null>(null);
  const { gestureOwner, sessionRef, moveView, windowInstanceId, containerRef, cameraRef, readLayers, dragOverStateRef, dispatch, mapContextMenu, shellContextMenuFallback, setContextMenu, onCanvasResize, scene, emptySceneLabel, onPresencePointerMove, onPresencePointerLeave, sessionFactory, onSessionReady, activeUtility, readUtility, viewportSize, presenceRuntimeKey, presenceWindowId, localPresenceActor, presenceCamera, contextMenuTitleLabel, contextMenu } = useSceneState({ node, onAction, onGestureCancelled: () => cancelKeyboardGesture.current() });
  const { handleDragOver, handleDragLeave, handleDrop } = usePublishCatalogueDragState({ windowInstanceId, containerRef, cameraRef, readLayers, dragOverStateRef, dispatch });
  const { onContextMenu, onContextMenuKey } = useContextMenu({ sessionRef, requestContextMenu, node, mapContextMenu, shellContextMenuFallback, setContextMenu, containerRef, dispatch });
  const surfaceLabel = useSurfaceNameV1(useLabel("ui.host.canvas2d"));
  const gestureFlags = useMemo(() => canvasGestureFlagsV1(scene?.layersJson, activeUtility), [scene?.layersJson, activeUtility]);
  const emptyState = useMemo(() => canvasEmptyStateV1(scene?.layersJson), [scene?.layersJson]);
  const outline = useMemo(() => selectionOutlineV1(scene?.selectionOutlineJson ?? undefined), [scene?.selectionOutlineJson]);
  const textEdit = useMemo(() => canvasTextEditV1(scene?.layersJson), [scene?.layersJson]);
  const onTextEditAction = useCallback((action: string, args?: { readonly value: string }) => void dispatch(action, { ...args, windowId: windowInstanceId ?? node.surfaceId }), [dispatch, windowInstanceId, node.surfaceId]);
  const mounted = !!scene;
  const textAheadKept = useLabel("ui.host.textInputKept");
  const textAheadTooLong = useLabel("ui.host.textInputTooLong");
  const textAheadLate = useLabel("ui.host.textInputLate");
  const textAheadDiscard = useLabel("ui.host.textInputDiscard");
  const textAheadRetry = useLabel("ui.host.textInputRetry");
  const textAheadCopy = useLabel("ui.host.textInputCopy");
  const textAhead = useMemo(() => canvasTextAheadV1(scene?.layersJson), [scene?.layersJson]);
  const typeAhead = useCanvasTypeAheadV1({ surface: containerRef, camera: cameraRef, ahead: textAhead, editing: !!parseCanvas2dTextOverlay(scene?.layersJson), labels: { name: surfaceLabel, kept: textAheadKept, tooLong: textAheadTooLong, late: textAheadLate, retry: textAheadRetry, copy: textAheadCopy, discard: textAheadDiscard } });
  useEffect(() => {
    const element = containerRef.current;
    if (!mounted || element === null) return undefined;
    return registerSurfacePointV1(element, (clientX, clientY) => {
      const box = element.getBoundingClientRect();
      return screenToWorldLogical(clientX - box.left, clientY - box.top, cameraRef.current, box.width, box.height);
    }, gestureOwner, windowInstanceId ?? node.surfaceId);
  }, [mounted, containerRef, cameraRef, gestureOwner, windowInstanceId, node.surfaceId]);
  const cursorZones = useMemo(() => canvasCursorZonesV1(scene?.layersJson), [scene?.layersJson]);
  const showCursor = (event: { readonly clientX: number; readonly clientY: number }) => {
    const element = containerRef.current;
    if (element === null) return;
    const box = element.getBoundingClientRect();
    const { x, y } = screenToWorldLogical(event.clientX - box.left, event.clientY - box.top, cameraRef.current, box.width, box.height);
    element.style.cursor = canvasCursorAtV1(cursorZones, x, y);
  };
  const keyboardCursor = useCanvasKeyboardCursorV1({
    readUtility,
    layersJson: scene?.layersJson,
    camera: cameraRef,
    pointer: () => sessionRef.current,
    pointerBlocked: () => physicalContact.current,
    onFinish: (action) => void dispatch(action),
    onRelease: typeAhead.keyboardRelease,
  });
  cancelKeyboardGesture.current = keyboardCursor.cancelHeld;
  if (!scene) return <div className="semio-canvas-2d-empty">{emptySceneLabel}</div>;
  return (
    <Surface
      ref={containerRef}
      className="semio-canvas-2d-host relative h-full min-h-0 min-w-0 w-full [container-type:size]"
      data-controller-id={node.controllerId}
      data-surface-id={node.surfaceId}
      data-window-instance-id={windowInstanceId || undefined}
      data-drawing-surface=""
      data-canvas-keyboard-utility={keyboardCursor.utility}
      data-gesture-open={gestureFlags.running ? "" : undefined}
      tabIndex={0}
      role="group"
      aria-label={surfaceLabel}
      onPointerDownCapture={(event) => { if (!isEditableEventTarget(event.target) && !(event.target as Element).closest("[data-canvas-outline]")) focusDrawingSurfaceV1(event.currentTarget); }}
      onDragOver={handleDragOver}
      onDragLeave={handleDragLeave}
      onDrop={handleDrop}
      onContextMenu={onContextMenu}
      onKeyDown={(event) => {
        if (keyboardCursor.onKeyDown(event)) return;
        if (event.target === event.currentTarget && !event.ctrlKey && !event.metaKey && !event.altKey && sessionRef.current?.nudgeKeyDown(event.key, event.shiftKey)) {
          event.preventDefault();
          event.stopPropagation();
          return;
        }
        onContextMenuKey(event);
      }}
      onKeyUp={(event) => sessionRef.current?.nudgeKeyUp(event.key)}
      onBlur={(event) => {
        if (event.target === event.currentTarget) sessionRef.current?.commitNudge();
        if (!surfaceKeepsFocusV1(event.currentTarget, event.relatedTarget) && sessionRef.current?.cancelGesture()) keyboardCursor.cancelHeld();
      }}
      onPointerMove={(event) => { showCursor(event); onPresencePointerMove(event); }}
      onPointerLeave={onPresencePointerLeave}
    >
      <CanvasColourVisionV1 layersJson={scene.layersJson} surfaceId={node.surfaceId}>
        <WasmCanvas className="h-full w-full" sessionFactory={sessionFactory} onSessionReady={onSessionReady} onResize={onCanvasResize} onContextLost={keyboardCursor.interruptHeld} onPointerStart={keyboardCursor.interruptHeld} onTouchTap={(x, y) => chartTouchTap.current?.(x, y)} onPhysicalContactChange={(held) => { physicalContact.current = held; }} />
      </CanvasColourVisionV1>
      <CanvasNavigatorV1 layersJson={scene.layersJson} camera={cameraRef} viewport={viewportSize} onMove={moveView} />
      <SelectionOutlineV1
        outline={outline}
        onAction={(action, args) => dispatch(action, { ...args, windowId: windowInstanceId ?? node.surfaceId })}
        onLeave={() => containerRef.current && focusDrawingSurfaceV1(containerRef.current)}
      />
      <CanvasChartReadoutV1 touchTap={chartTouchTap} layersJson={scene.layersJson} camera={cameraRef} surface={containerRef} viewportWidth={viewportSize.width} viewportHeight={viewportSize.height} />
      {!emptyState && <CanvasEmptyHintV1 layersJson={scene.layersJson} surface={containerRef} />}
      {keyboardCursor.crosshair}
      {typeAhead.element}
      {emptyState && <SurfaceEmptyStateOverlayV1 key={emptyState.message} state={emptyState} run={(action, args) => void dispatch(action, args)} />}
      {textEdit && <CanvasTextEditV1Field key={`${textEdit.name} ${textEdit.text}`} edit={textEdit} camera={cameraRef} surface={containerRef} onAction={onTextEditAction} />}
      <GestureBarV1 owner={gestureOwner} windowId={windowInstanceId} running={gestureFlags.running} cycle={gestureFlags.cycle} clear={gestureFlags.selected ? () => void dispatch("clearSelection") : undefined} surface={containerRef} />
      {parseCanvas2dTextOverlay(scene.layersJson) ? null : <Canvas2dGumballOverlay
        layersJson={scene.layersJson}
        activeUtility={activeUtility}
        camera={cameraRef.current}
        viewportWidth={viewportSize.width}
        viewportHeight={viewportSize.height}
        onDispatch={(action, args) => dispatch(action, args)}
        onGhost={(shapes) => sessionRef.current?.setGestureGhost(shapes)}
      />}
      <Canvas2dTextOverlay layersJson={scene.layersJson} camera={cameraRef.current} viewportWidth={viewportSize.width} viewportHeight={viewportSize.height} surface={containerRef} onDispatch={(action, args) => void dispatch(action, args)} prepareTyped={typeAhead.prepare} takeTyped={typeAhead.take} />
      <CanvasPresenceOverlayV1
        runtimeKey={presenceRuntimeKey}
        windowId={presenceWindowId}
        space="canvas"
        myActor={localPresenceActor ?? ""}
        localCanvas={presenceCamera}
        localSizePx={[viewportSize.width, viewportSize.height]}
        scenePath={`canvas/${presenceWindowId}`}
      />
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
