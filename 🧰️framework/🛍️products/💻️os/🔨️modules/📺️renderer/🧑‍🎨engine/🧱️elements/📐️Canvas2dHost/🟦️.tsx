import { focusDrawingSurfaceV1 } from "../🏛️ShellHost/⌨️gesture-keys/🟦️.ts";
import { Surface, useLabel } from "@semio-tech/ui-react";
import { WasmCanvas } from "@semio-tech/framework/canvas/react-renderer";
import { ContextMenuController } from "@semio-tech/ui-react";
import { type ComponentSceneHostProps } from "@semio-tech/framework";
import { Canvas2dGumballOverlay } from "./🧭️gumball/🟦️.tsx";
import { CanvasPresenceOverlayV1 } from "../👕️canvas-presence/🟦️.tsx";
import { useSceneState } from "./🔶️scene/🟦️.tsx";
import { usePublishCatalogueDragState } from "./🔸️publish-catalogue-drag/🟦️.tsx";
import { useContextMenu } from "./🟠️context-menu/🟦️.tsx";

export function Canvas2dHost({ node, onAction, requestContextMenu }: ComponentSceneHostProps) {
  const { sessionRef, windowInstanceId, containerRef, cameraRef, readLayers, dragOverStateRef, dispatch, mapContextMenu, shellContextMenuFallback, setContextMenu, setViewportSize, scene, emptySceneLabel, onPresencePointerMove, onPresencePointerLeave, sessionFactory, onSessionReady, activeUtility, viewportSize, presenceRuntimeKey, presenceWindowId, localPresenceActor, presenceCamera, contextMenuTitleLabel, contextMenu } = useSceneState({ node, onAction });
  const { handleDragOver, handleDragLeave, handleDrop } = usePublishCatalogueDragState({ windowInstanceId, containerRef, cameraRef, readLayers, dragOverStateRef, dispatch });
  const { onContextMenu } = useContextMenu({ sessionRef, requestContextMenu, node, windowInstanceId, mapContextMenu, shellContextMenuFallback, setContextMenu, containerRef, setViewportSize });
  const surfaceLabel = useLabel("ui.host.canvas2d");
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
      onPointerDownCapture={(event) => focusDrawingSurfaceV1(event.currentTarget)}
      onDragOver={handleDragOver}
      onDragLeave={handleDragLeave}
      onDrop={handleDrop}
      onContextMenu={onContextMenu}
      onPointerMove={onPresencePointerMove}
      onPointerLeave={onPresencePointerLeave}
    >
      <WasmCanvas className="h-full w-full" sessionFactory={sessionFactory} onSessionReady={onSessionReady} />
      <Canvas2dGumballOverlay
        layersJson={scene.layersJson}
        activeUtility={activeUtility}
        camera={cameraRef.current}
        viewportWidth={viewportSize.width}
        viewportHeight={viewportSize.height}
        onDispatch={(action, args) => dispatch(action, args)}
        onGhost={(shapes) => sessionRef.current?.setGestureGhost(shapes)}
      />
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
