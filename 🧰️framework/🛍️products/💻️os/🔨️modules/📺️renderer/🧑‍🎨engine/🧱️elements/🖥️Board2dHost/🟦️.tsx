import { SelectionOutlineV1 } from "../📐️Canvas2dHost/🌳️outline/🟦️.tsx";
import { useBoardOutline } from "./🌳️outline/⚛️view.tsx";
import { BoardAnnotations } from "./🏷️annotations/🟦️.tsx";
import { useMapContextMenuSpecs } from "../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import { GpuUnavailableNotice } from "../🐚️Shell/🧯️fault-boundary/🟦️.tsx";
import { gpuFailureOfV1 } from "../🛠️ShellHelpers/🏷️labels/🎮️gpu-unavailable/🟦️.ts";
import { WindowInstanceIdContext } from "../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/🖥️Board2dHost/component.tsx
/** 🧩️ `🖥️Board2dHost` — board-2d `ComponentSceneHost`: drives the board wasm session (snapshot
 * sync, coalesced event drain/flush, marquee/pick pointer routing, catalogue catalogue-drop preview),
 * plus the cross-pane live-mirror peer registry that keeps a triptych of panes on the same
 * `controllerId` in sync during a gesture without a plugin round trip. Reuses `World3dHost`'s
 * window-instance context and `🟦️Interpreter`'s surface context-menu plumbing. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { ContextMenuController, SharedBorderRow, useLabel } from "@semio-tech/ui-react";
import { type ComponentSceneHostProps } from "@semio-tech/framework";
import { withSuggestionSubmenu } from "../🎣️suggestion-submenu/🟦️.ts";
// 🐢️ Direct element-to-element imports — `World3dHost`/`🟦️Interpreter` already landed in a prior batch.
import { ToolRunTrace2dLayer } from "../📐️Canvas2dHost/⏯️tool-run-trace/🟦️.tsx";
import { CanvasPresenceOverlayV1 } from "../👕️canvas-presence/🟦️.tsx";
import { board2dStatusJson } from "./🔬️board-parsing/🟦️.ts";
import { useBoardSessionState } from "./🧰️board-session-state/🟦️.ts";
import { useBoardSuggestionsAndEvents } from "./💡️board-suggestions-and-events/🟦️.ts";
import { useBoardLifecycleAndSync } from "./🔁️board-lifecycle-and-sync/🟦️.ts";
import { useBoardPointerAndKeyboard } from "./👆️board-pointer-and-keyboard/🟦️.ts";
import { useBoardContextMenuAndDrop, type BoardCore5 } from "./🖱️board-context-menu-and-drop/🟦️.ts";
// #endregion 🔌️Adapters

//#region 🔖️Board2dHost
//#region Board2dHost
export function Board2dHost(props: ComponentSceneHostProps) {
  const surfaceLabel = useLabel("ui.host.boardSurface");
  const snapshotErrorLabel = useLabel("ui.host.boardSnapshotRefused");
  const retryLabel = useLabel("ui.common.retry");
  const loadingLabel = useLabel("ui.common.loading");
  const core = {} as BoardCore5;
  Object.assign(core, useBoardSessionState(props));
  Object.assign(core, useBoardSuggestionsAndEvents(core));
  Object.assign(core, useBoardLifecycleAndSync(core));
  Object.assign(core, useBoardPointerAndKeyboard(core));
  Object.assign(core, useBoardContextMenuAndDrop(core));
  const boardOutline = useBoardOutline(core);
  const { annotationFrame, retrySnapshot, snapshotRefused, snapshotPending, boardStatusRef, boardVitals, canvasRef, closeSuggestionMenu, containerRef, readUtility, contextMenu, contextMenuTitleLabel, emptySceneLabel, interactionDomainId, localPresenceActor, effectiveSelectionJson, node, onContextMenu, onContextMenuKey, onOutlineContextMenu, onDragLeave, onDragOver, onDrop, onToolRunTraceCursor, presenceWindowId, presentedViewport, scene, sessionError, setContextMenu, suggestionFocus, suggestionMenu, suggestionMenuTitleLabel, suggestionPopupOwnsThisWindow, suggestionRows, overlayCamera, toolRunTracePathForShape, windowInstanceId , presenceRuntimeKey } = core;

  if (sessionError) {
    const gpu = gpuFailureOfV1(sessionError);
    if (!gpu) throw sessionError;
    return <GpuUnavailableNotice fault={gpu} />;
  }
  if (!scene) return <div className="semio-board-2d-empty text-muted-foreground p-2 text-xs">{emptySceneLabel}</div>;

  return (
    <div
      ref={containerRef}
      className="semio-board-2d-host absolute inset-0 box-border min-h-0 min-w-0 overflow-hidden select-none"
      data-surface-id={node.surfaceId}
      data-controller-id={node.controllerId}
      data-window-instance-id={windowInstanceId ?? ""}
      data-board-nodes={boardVitals.nodes}
      data-board-edges={boardVitals.edges}
      data-board-handles={boardVitals.handles}
      data-board-positions-json={boardVitals.positionsJson}
      data-board-selection-json={effectiveSelectionJson}
      data-board-guest-selection-json={scene.selectionJson}
      data-board-camera-json={scene.cameraJson}
      data-board-hovered-id={scene.hoveredId ?? ""}
      data-board-highlighted-ids-json={scene.highlightedIdsJson ?? "[]"}
      data-board-active-utility={readUtility()}
      data-board-suggestion-menu-json={scene.suggestionMenuJson ?? ""}
      data-suggestion-focus={suggestionFocus === null ? undefined : String(suggestionFocus)}
      data-board-status-json={board2dStatusJson(boardStatusRef.current)}
      style={{ touchAction: scene.browse && !scene.interactive ? "pan-y" : "none" }}
      onContextMenu={onContextMenu}
      onDragOver={onDragOver}
      onDragLeave={onDragLeave}
      onDrop={onDrop}
    >
      {snapshotRefused ? <SharedBorderRow className="absolute top-0 right-0 z-50 max-w-full bg-background text-sm text-foreground"><span role="alert" data-shared-border-cell="" className="px-single py-single">{snapshotErrorLabel}</span><button type="button" data-shared-border-cell="" className="min-h-medium px-single py-single pointer-coarse:min-h-11" aria-disabled={snapshotPending} onClick={(event) => retrySnapshot(event.currentTarget)}>{retryLabel}</button></SharedBorderRow> : null}
      <div role="status" className="sr-only">{snapshotPending ? loadingLabel : ""}</div>
      {snapshotPending && !snapshotRefused ? <SharedBorderRow aria-hidden="true" className="absolute top-0 right-0 z-10 bg-background text-sm text-foreground"><span data-shared-border-cell="" className="px-single py-single">{loadingLabel}</span></SharedBorderRow> : null}
      <canvas ref={canvasRef} aria-busy={snapshotPending} tabIndex={scene.interactive || scene.browse ? 0 : undefined} aria-label={surfaceLabel}
        aria-haspopup={!snapshotRefused && scene.interactive && props.requestContextMenu ? "menu" : undefined}
        aria-keyshortcuts={!snapshotRefused && scene.interactive && props.requestContextMenu ? "ContextMenu Shift+F10" : scene.browse && !scene.interactive ? "ArrowUp ArrowDown ArrowLeft ArrowRight" : undefined}
        onKeyDown={onContextMenuKey} style={{touchAction: scene.browse && !scene.interactive ? "pan-y" : "none"}} className="absolute inset-0 block size-full touch-none" />
      <div onKeyDown={onContextMenuKey} onContextMenu={onOutlineContextMenu}><SelectionOutlineV1 {...boardOutline} /></div>
      <BoardAnnotations frame={annotationFrame} />
      <ToolRunTrace2dLayer lane={scene.toolRunTrace} camera={overlayCamera} pathForShape={toolRunTracePathForShape} onCursor={onToolRunTraceCursor} focus={suggestionFocus} />
      <ContextMenuController
        title={contextMenuTitleLabel}
        open={!snapshotRefused && contextMenu != null && !suggestionPopupOwnsThisWindow}
        position={contextMenu ?? { x: 0, y: 0 }}
        items={contextMenu?.suggestTarget ? withSuggestionSubmenu(contextMenu.items, suggestionRows) : (contextMenu?.items ?? [])}
        onOpenChange={(open) => {
          if (!open) setContextMenu(null);
        }}
      />
      {!snapshotRefused && suggestionPopupOwnsThisWindow && suggestionMenu ? (
        <ContextMenuController
          title={suggestionMenuTitleLabel}
          open
          closeOnSelect={false}
          position={{ x: suggestionMenu.x, y: suggestionMenu.y }}
          items={suggestionRows}
          onOpenChange={(open) => {
            if (!open) closeSuggestionMenu();
          }}
        />
      ) : null}
      <CanvasPresenceOverlayV1
        runtimeKey={presenceRuntimeKey}
        windowId={presenceWindowId}
        space="canvas"
        myActor={localPresenceActor ?? ""}
        localCanvas={overlayCamera}
        localSizePx={presentedViewport?.size}
        domain={interactionDomainId}
        scenePath={`board/${presenceWindowId}`}
      />
    </div>
  );
}
//#endregion Board2dHost
//#endregion 🔖️Board2dHost

/** 🏷️ Paints the board engine’s per-frame annotation projection without intercepting input. */
export { BoardAnnotations } from "./🏷️annotations/🟦️.tsx";
