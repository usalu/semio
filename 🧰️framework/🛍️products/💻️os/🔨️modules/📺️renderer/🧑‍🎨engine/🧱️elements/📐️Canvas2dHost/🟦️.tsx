import { useCallback, useMemo } from "../⚛️react-port/🟦️.ts";
import { focusDrawingSurfaceV1 } from "../🏛️ShellHost/⌨️gesture-keys/🟦️.ts";
import { Surface, useLabel } from "@semio-tech/ui-react";
import { WasmCanvas } from "@semio-tech/framework/canvas/react-renderer";
import { ContextMenuController } from "@semio-tech/ui-react";
import { type ComponentSceneHostProps } from "@semio-tech/framework";
import { Canvas2dGumballOverlay } from "./🧭️gumball/🟦️.tsx";
import { Canvas2dTextOverlay } from "./🔤️text-overlay/🟦️.tsx";
import { isEditableEventTarget } from "../🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import { CanvasOutlineV1 } from "./🌳️outline/🟦️.tsx";
import { CanvasPresenceOverlayV1 } from "../👕️canvas-presence/🟦️.tsx";
import { useSceneState } from "./🔶️scene/🟦️.tsx";
import { CanvasTextEditV1Field, canvasTextEditV1 } from "./🔤️text-edit/🟦️.tsx";
import { GestureBarV1 } from "../🎛️gesture-bar/🟦️.tsx";
import { canvasGestureFlagsV1 } from "./🧭️navigation/🟦️.ts";
import { usePublishCatalogueDragState } from "./🔸️publish-catalogue-drag/🟦️.tsx";
import { useContextMenu } from "./🟠️context-menu/🟦️.tsx";

export function Canvas2dHost({ node, onAction, requestContextMenu }: ComponentSceneHostProps) {
  const { sessionRef, windowInstanceId, containerRef, cameraRef, readLayers, dragOverStateRef, dispatch, mapContextMenu, shellContextMenuFallback, setContextMenu, setViewportSize, scene, emptySceneLabel, onPresencePointerMove, onPresencePointerLeave, sessionFactory, onSessionReady, activeUtility, viewportSize, presenceRuntimeKey, presenceWindowId, localPresenceActor, presenceCamera, contextMenuTitleLabel, contextMenu } = useSceneState({ node, onAction });
  const { handleDragOver, handleDragLeave, handleDrop } = usePublishCatalogueDragState({ windowInstanceId, containerRef, cameraRef, readLayers, dragOverStateRef, dispatch });
  const { onContextMenu, onContextMenuKey } = useContextMenu({ sessionRef, requestContextMenu, node, windowInstanceId, mapContextMenu, shellContextMenuFallback, setContextMenu, containerRef, setViewportSize, dispatch });
  const surfaceLabel = useLabel("ui.host.canvas2d");
  const gestureFlags = useMemo(() => canvasGestureFlagsV1(scene?.layersJson, activeUtility), [scene?.layersJson, activeUtility]);
  const textEdit = useMemo(() => canvasTextEditV1(scene?.layersJson), [scene?.layersJson]);
  const onTextEditAction = useCallback((action: string, args?: { readonly value: string }) => void dispatch(action, { ...args, windowId: windowInstanceId ?? node.surfaceId }), [dispatch, windowInstanceId, node.surfaceId]);
  if (!scene) return <div className="semio-canvas-2d-empty">{emptySceneLabel}</div>;
  return (
    <Surface
      ref={containerRef}
      className="semio-canvas-2d-host relative h-full min-h-[24rem] w-full"
      data-controller-id={node.controllerId}
      data-surface-id={node.surfaceId}
      data-window-instance-id={windowInstanceId || undefined}
      data-drawing-surface=""
      tabIndex={0}
      role="group"
      aria-label={surfaceLabel}
      onPointerDownCapture={(event) => { if (!isEditableEventTarget(event.target) && !(event.target as Element).closest("[data-canvas-outline]")) focusDrawingSurfaceV1(event.currentTarget); }}
      onDragOver={handleDragOver}
      onDragLeave={handleDragLeave}
      onDrop={handleDrop}
      onContextMenu={onContextMenu}
      onKeyDown={onContextMenuKey}
      onPointerMove={onPresencePointerMove}
      onPointerLeave={onPresencePointerLeave}
    >
      <WasmCanvas className="h-full w-full" sessionFactory={sessionFactory} onSessionReady={onSessionReady} />
      <CanvasOutlineV1 layersJson={scene.layersJson} onSelect={(args) => dispatch("interactionSelect", args)} onLeave={() => containerRef.current && focusDrawingSurfaceV1(containerRef.current)} />
      <GestureBarV1 windowId={windowInstanceId} running={gestureFlags.running} cycle={gestureFlags.cycle} clear={gestureFlags.selected ? () => void dispatch("clearSelection") : undefined} surface={containerRef} />
      {textEdit && <CanvasTextEditV1Field key={`${textEdit.name} ${textEdit.text}`} edit={textEdit} camera={cameraRef} surface={containerRef} onAction={onTextEditAction} />}
      <Canvas2dGumballOverlay
        layersJson={scene.layersJson}
        activeUtility={activeUtility}
        camera={cameraRef.current}
        viewportWidth={viewportSize.width}
        viewportHeight={viewportSize.height}
        onDispatch={(action, args) => dispatch(action, args)}
        onGhost={(shapes) => sessionRef.current?.setGestureGhost(shapes)}
      />
      <Canvas2dTextOverlay layersJson={scene.layersJson} camera={cameraRef.current} viewportWidth={viewportSize.width} viewportHeight={viewportSize.height} surface={containerRef} onDispatch={(action, args) => void dispatch(action, args)} />
      <CanvasPresenceOverlayV1
        runtimeKey={presenceRuntimeKey}
        windowId={presenceWindowId}
        space="canvas"
        myActor={localPresenceActor ?? ""}
        locale={typeof document !== "undefined" ? document.documentElement.lang : undefined}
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
