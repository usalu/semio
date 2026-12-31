/** 🖱️ Board2dHost context menu and drop: the context menu handler, the catalogue drop preview and drop handlers, the host registration, the pointer tracking and the tool-run trace lanes. */
import { usePreviewChannel } from "../../🛠️ShellHelpers/👻️preview-peers/🟦️.ts";
import { useCallback, useEffect, useMemo, type DragEvent, type MouseEvent } from "../../⚛️react-port/🟦️.ts";
import { type CanvasPickTarget, CATALOGUE_DRAG_MIME, useCatalogueDrag } from "@semio-tech/ui-react";
import { suggestionSubmenuTarget } from "../../🎣️suggestion-submenu/🟦️.ts";
import { parseSelectionIds } from "../../🖋️InkCanvasHost/🧾️ink-model/🟦️.ts";
import { useToolRunTraceCursorEcho } from "../../⏯️tool-run-trace/🟦️.tsx";
import { board2dToolRunTracePathForShape, board2dToolRunTraceShapes } from "../⏯️tool-run-trace/🟦️.tsx";
import { useWindowSurfaceMenuV1 } from "../../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import { board2dVitals, type BoardDropPayload, parseBoardCamera, parseBoardCatalogueDragPayload } from "../🔬️board-parsing/🟦️.ts";
import { boardCatalogueDropHostContainsPoint, boardCatalogueDropPointOverRect, type BoardCatalogueDropRect, boardDropPreviewJson, boardScreenToWorld, registerBoardCatalogueDropHost } from "../📍️drop-and-camera/🟦️.ts";
import { pushBoardDropPreview } from "../🔄️session-sync/🟦️.ts";
import type { BoardCore4 } from "../👆️board-pointer-and-keyboard/🟦️.ts";

// #region Board2dHost
/** 🖱️ Builds the context menu and catalogue drop handlers and the tool-run trace lanes. */
export function useBoardContextMenuAndDrop(core: BoardCore4) {
  const transfer = useCatalogueDrag();
  const previewChannel = usePreviewChannel(core.node.controllerId);
  const { containerRef, dispatch, localSelectionJson, mapContextMenu, node, peerScope, readContainerSize, requestContextMenu, scene, sceneRef, sessionRef, setContextMenu, setLocalSelectionJson, shellContextMenuFallback, windowInstanceId } = core;

  //#region ContextMenu
  const startMenu = useWindowSurfaceMenuV1(node.controllerId, node.surfaceId, !!scene?.interactive && !!requestContextMenu, setContextMenu);
  const onContextMenu = useCallback(
    (event: MouseEvent<HTMLDivElement>): void => {
      if (!scene?.interactive || !requestContextMenu) return;
      const session = sessionRef.current;
      if (!session?.pickTargetsAtScreenJson) return;
      const pickTargetsAtScreenJson = session.pickTargetsAtScreenJson.bind(session);
      event.preventDefault();
      event.stopPropagation();
      const { clientX: x, clientY: y, currentTarget: host } = event;
      void startMenu(host, async (openMenu) => {
        const rect = host.getBoundingClientRect();
        const sx = x - rect.left;
        const sy = y - rect.top;
        const world = boardScreenToWorld(session.cameraJson(), { w: rect.width, h: rect.height }, { x: sx, y: sy });
        let targets: CanvasPickTarget[] = [];
        try {
          targets = JSON.parse(pickTargetsAtScreenJson(sx, sy)) as CanvasPickTarget[];
        } catch {
          targets = [];
        }
        const [primaryHit] = targets;
        let selectionIds = parseSelectionIds(localSelectionJson ?? scene.selectionJson);
        if (primaryHit && !selectionIds.includes(primaryHit.id)) {
          selectionIds = [primaryHit.id];
          if (session.setSelectionIdsJsonSilent) {
            const selectionJson = JSON.stringify(selectionIds);
            session.setSelectionIdsJsonSilent(selectionJson);
            setLocalSelectionJson(selectionJson);
          }
          try {
            session.renderFrame();
          } catch {}
          dispatch("applyBoardEvents", { eventsJson: JSON.stringify([{ name: "select", payload: { ids: selectionIds, exitHighlightIds: [] } }]) });
        }
        const hits = targets.map((target) => ({ domain: target.domain, id: target.id, label: target.label }));
        const suggest = { target: null as string | null };
        const menu = await openMenu(
          requestContextMenu,
          {
            menu: { id: "board2d", args: world },
            surface: {
              surfaceId: node.surfaceId,
              kind: "board2d",
              hits,
              selection: selectionIds.length > 0 ? [{ domain: "node", ids: selectionIds }] : [],
            },
            point: { x, y },
          },
          (specs) => {
            suggest.target = suggestionSubmenuTarget(specs);
            return mapContextMenu(specs);
          },
          shellContextMenuFallback,
        );
        if (!menu) return;
        if (sessionRef.current === session && sceneRef.current?.interactive) {
          setContextMenu({ x, y, ...menu, suggestTarget: suggest.target });
        }
      });
    },
    [startMenu, dispatch, localSelectionJson, mapContextMenu, node.surfaceId, requestContextMenu, scene?.interactive, scene?.selectionJson, sceneRef, sessionRef, setContextMenu, setLocalSelectionJson, shellContextMenuFallback],
  );
  //#endregion ContextMenu

  //#region DropPreviewHandlers
  const clearCatalogueDropPreview = useCallback(() => {
    pushBoardDropPreview(peerScope, node.controllerId, null);
  }, [peerScope, node.controllerId]);

  const placeCatalogueDrop = useCallback(
    (payload: BoardDropPayload, clientX: number, clientY: number, rect: BoardCatalogueDropRect) => {
      const session = sessionRef.current;
      if (!session) return;
      const world = boardScreenToWorld(session.cameraJson(), readContainerSize(), { x: clientX - rect.left, y: clientY - rect.top });
      if (!world) return;
      dispatch("addNode", {
        kind: payload.kindId,
        x: world.x,
        y: world.y,
        shape: payload.shape,
        radius: payload.radius,
        width: payload.width,
        height: payload.height,
        iconKind: payload.iconKind,
      });
    },
    [dispatch, readContainerSize],
  );

  const previewCatalogueDropAt = useCallback(
    (clientX: number, clientY: number): boolean => {
      const host = containerRef.current;
      const session = sessionRef.current;
      if (!sceneRef.current?.interactive || !host || !session?.setDropPreviewJson) return false;
      const rect = host.getBoundingClientRect();
      if (!boardCatalogueDropPointOverRect(clientX, clientY, rect)) {
        if (!boardCatalogueDropHostContainsPoint(previewChannel, clientX, clientY)) clearCatalogueDropPreview();
        return false;
      }
      const payload = parseBoardCatalogueDragPayload(transfer.payload());
      if (!payload) return false;
      const world = boardScreenToWorld(session.cameraJson(), readContainerSize(), { x: clientX - rect.left, y: clientY - rect.top });
      if (!world) return false;
      pushBoardDropPreview(peerScope, node.controllerId, boardDropPreviewJson(payload, world.x, world.y));
      return true;
    },
    [transfer, previewChannel, clearCatalogueDropPreview, node.controllerId, peerScope, readContainerSize],
  );

  const onDragOver = useCallback(
    (event: DragEvent<HTMLDivElement>): void => {
      if (!scene?.interactive || !transfer.acceptsNative()) return;
      if (!event.dataTransfer.types.includes(CATALOGUE_DRAG_MIME) && !transfer.payload()) return;
      if (!sessionRef.current?.setDropPreviewJson) return;
      if (!parseBoardCatalogueDragPayload(transfer.payload()) && !event.dataTransfer.types.includes(CATALOGUE_DRAG_MIME)) return;
      event.preventDefault();
      previewCatalogueDropAt(event.clientX, event.clientY);
    },
    [transfer, previewCatalogueDropAt, scene?.interactive],
  );

  const onDragLeave = useCallback((event: DragEvent<HTMLDivElement>): void => {
    if (event.relatedTarget instanceof Node && event.currentTarget.contains(event.relatedTarget)) return;
    if (!boardCatalogueDropHostContainsPoint(previewChannel, event.clientX, event.clientY)) clearCatalogueDropPreview();
  }, [clearCatalogueDropPreview, previewChannel]);

  const onDrop = useCallback(
    (event: DragEvent<HTMLDivElement>): void => {
      if (!scene?.interactive || !transfer.acceptsNative()) return;
      const encoded = event.dataTransfer.getData(CATALOGUE_DRAG_MIME) || transfer.payload();
      const payload = parseBoardCatalogueDragPayload(encoded);
      const session = sessionRef.current;
      const rect = event.currentTarget.getBoundingClientRect();
      clearCatalogueDropPreview();
      if (!payload || !session) return;
      event.preventDefault();
      placeCatalogueDrop(payload, event.clientX, event.clientY, rect);
    },
    [transfer, clearCatalogueDropPreview, placeCatalogueDrop, scene?.interactive],
  );

  useEffect(() => {
    if (!scene?.interactive) return undefined;
    const hostId = windowInstanceId ?? node.surfaceId;
    return registerBoardCatalogueDropHost(previewChannel, hostId, (clientX, clientY) => {
      const host = containerRef.current;
      if (!host) return false;
      return boardCatalogueDropPointOverRect(clientX, clientY, host.getBoundingClientRect());
    });
  }, [previewChannel, node.surfaceId, scene?.interactive, windowInstanceId]);

  useEffect(() => {
    const onPointerMove = (event: PointerEvent) => {
      if (!transfer.pointer(event)) return;
      previewCatalogueDropAt(event.clientX, event.clientY);
    };
    const onPointerUp = (event: PointerEvent) => {
      const data = transfer.pointer(event);
      if (!data) return;
      const host = containerRef.current;
      const payload = parseBoardCatalogueDragPayload(data.payload);
      if (!host || !payload || !sceneRef.current?.interactive) return;
      const rect = host.getBoundingClientRect();
      if (!boardCatalogueDropPointOverRect(event.clientX, event.clientY, rect)) {
        if (!boardCatalogueDropHostContainsPoint(previewChannel, event.clientX, event.clientY)) clearCatalogueDropPreview();
        return;
      }
      clearCatalogueDropPreview();
      placeCatalogueDrop(payload, event.clientX, event.clientY, rect);
    };
    window.addEventListener("pointermove", onPointerMove);
    window.addEventListener("pointerup", onPointerUp, true);
    const unsubscribe = transfer.onCancel(clearCatalogueDropPreview);
    const cancel = (event: PointerEvent) => { if (transfer.pointer(event)) clearCatalogueDropPreview(); };
    window.addEventListener("pointercancel", cancel, true);
    return () => {
      window.removeEventListener("pointermove", onPointerMove);
      window.removeEventListener("pointerup", onPointerUp, true);
      unsubscribe();
      window.removeEventListener("pointercancel", cancel, true);
    };
  }, [transfer, clearCatalogueDropPreview, previewChannel, placeCatalogueDrop, previewCatalogueDropAt]);
  //#endregion DropPreviewHandlers

  const toolRunTraceCamera = useMemo(() => parseBoardCamera(scene?.cameraJson ?? "") ?? { x: 0, y: 0, zoom: 1 }, [scene?.cameraJson]);
  const boardVitals = useMemo(() => board2dVitals(scene?.snapshotJson ?? ""), [scene?.snapshotJson]);
  const toolRunTracePathForShape = useMemo(() => board2dToolRunTracePathForShape(board2dToolRunTraceShapes(scene?.glyphCatalogsJson ?? "")), [scene?.glyphCatalogsJson]);
  const onToolRunTraceCursor = useToolRunTraceCursorEcho(windowInstanceId);
  return { boardVitals, onContextMenu, onDragLeave, onDragOver, onDrop, onToolRunTraceCursor, toolRunTraceCamera, toolRunTracePathForShape };
}

export type BoardCore5 = BoardCore4 & ReturnType<typeof useBoardContextMenuAndDrop>;
// #endregion Board2dHost
