/** 🖱️ Board2dHost context menu and drop: the context menu handler, the catalogue drop preview and drop handlers, the host registration, the pointer tracking and the tool-run trace lanes. */
import { editorMenuAnchor, editorMenuKey } from "../../⌨️editor-input/menu.ts";
import { captureEditorSurfaceOwner } from "../../⌨️editor-input/🟦️.ts";
import { asPersonChoice } from "../../🗣️Interpreter/🙋️person-choice/🟦️.ts";
import { boardDeleteMenuAction } from "../⌨️keyboard/delete-menu.ts";
import { usePreviewChannel } from "../../🛠️ShellHelpers/👻️preview-peers/🟦️.ts";
import { useCallback, useEffect, useMemo, useRef, type DragEvent, type KeyboardEvent, type MouseEvent } from "../../⚛️react-port/🟦️.ts";
import { type CanvasPickTarget, CATALOGUE_DRAG_MIME, useCatalogueDrag } from "@semio-tech/ui-react";
import { suggestionSubmenuTarget } from "../../🎣️suggestion-submenu/🟦️.ts";
import { parseSelectionIds } from "../../🖋️InkCanvasHost/🧾️ink-model/🟦️.ts";
import { useToolRunTraceCursorEcho } from "../../⏯️tool-run-trace/🟦️.tsx";
import { board2dToolRunTracePathForShape, board2dToolRunTraceShapes } from "../⏯️tool-run-trace/🟦️.tsx";
import { useWindowSurfaceMenuV1 } from "../../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import { type BoardDropPayload, parseBoardCamera, parseBoardCatalogueDragPayload } from "../🔬️board-parsing/🟦️.ts";
import { boardCatalogueDropHostContainsPoint, boardCatalogueDropPointOverRect, type BoardCatalogueDropRect, boardDropPreviewJson, boardScreenToWorld, registerBoardCatalogueDropHost } from "../📍️drop-and-camera/🟦️.ts";
import { pushBoardDropPreview } from "../🔄️session-sync/🟦️.ts";
import type { BoardCore4 } from "../👆️board-pointer-and-keyboard/🟦️.ts";

// #region Board2dHost
/** 🖱️ Builds the context menu and catalogue drop handlers and the tool-run trace lanes. */
export function useBoardContextMenuAndDrop(core: BoardCore4) {
  const transfer = useCatalogueDrag();
  const previewChannel = usePreviewChannel(core.node.controllerId);
  const { canvasRef, containerRef, dispatch, granularityByIdRef, mapContextMenu, node, peerScope, readContainerSize, requestContextMenu, scene, sceneRef, sessionRef, setContextMenu, setLocalSelectionJson, shellContextMenuFallback, selectionRef, windowInstanceId } = core;

  //#region ContextMenu
  const menuEnabled = Boolean(scene?.interactive && requestContextMenu);
  const startMenu = useWindowSurfaceMenuV1(node.controllerId, node.surfaceId, menuEnabled, setContextMenu);
  const openMenuAt = useCallback(
    (host: HTMLDivElement, point: { readonly x: number; readonly y: number }, pointer: boolean, focusTarget?: HTMLElement): boolean => {
      if (!scene?.interactive || !requestContextMenu) return false;
      const session = sessionRef.current;
      if (!session || (pointer && !session.pickTargetsAtScreenJson)) return false;
      const { x, y } = point;
      const accepted = granularityByIdRef.current;
      let menuSelection = selectionRef.current;
      void startMenu(host, async (openMenu) => {
        const rect = host.getBoundingClientRect();
        const sx = x - rect.left;
        const sy = y - rect.top;
        const world = pointer ? boardScreenToWorld(session.cameraJson(), { w: rect.width, h: rect.height }, { x: sx, y: sy }) : undefined;
        let targets: CanvasPickTarget[] = [];
        try {
          const picked: unknown = pointer ? JSON.parse(session.pickTargetsAtScreenJson?.(sx, sy) ?? "[]") : [];
          if (Array.isArray(picked)) targets = picked.filter(target => target && typeof target.domain === "string" && typeof target.id === "string");
        } catch {
          targets = [];
        }
        const [primaryHit] = targets;
        let selectionIds = parseSelectionIds(menuSelection.json);
        if (!pointer) selectionIds = selectionIds.filter(id => {
          const domain = accepted.get(id);
          return domain === "node" || domain === "edge" || domain === "handle";
        });
        if (primaryHit && !selectionIds.includes(primaryHit.id)) {
          selectionIds = [primaryHit.id];
          if (session.setSelectionIdsJsonSilent) {
            const selectionJson = JSON.stringify(selectionIds);
            session.setSelectionIdsJsonSilent(selectionJson);
            setLocalSelectionJson(selectionJson);
            menuSelection = selectionRef.current;
          }
          try {
            session.renderFrame();
          } catch {}
          dispatch("applyBoardEvents", { eventsJson: JSON.stringify([{ name: "select", payload: { ids: selectionIds, exitHighlightIds: [] } }]) });
        }
        const hits = targets.map(({ domain, id, label }) => ({ domain, id, label }));
        const hitDomains = new Map<string, string>();
        for (const { id, domain } of hits) {
          const earlier = hitDomains.get(id);
          hitDomains.set(id, earlier && earlier !== domain ? "ambiguous" : domain);
        }
        const byDomain = new Map<string, string[]>();
        for (const id of selectionIds) {
          const snapshotDomain = accepted.get(id);
          const hitDomain = hitDomains.get(id);
          const domain = snapshotDomain && hitDomain && snapshotDomain !== hitDomain ? "ambiguous" : snapshotDomain ?? hitDomain ?? "unknown";
          const ids = byDomain.get(domain);
          if (ids) ids.push(id);
          else byDomain.set(domain, [id]);
        }
        const suggest = { target: null as string | null };
        const menu = await openMenu(
          requestContextMenu,
          {
            menu: { id: "board2d", ...(pointer ? { args: world } : {}) },
            surface: {
              surfaceId: node.surfaceId,
              kind: "board2d",
              hits,
              selection: Array.from(byDomain, ([domain, ids]) => ({ domain, ids })),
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
      }, focusTarget, () => sessionRef.current === session && granularityByIdRef.current === accepted && selectionRef.current === menuSelection);
      return true;
    },
    [startMenu, dispatch, selectionRef, granularityByIdRef, mapContextMenu, node.surfaceId, requestContextMenu, scene?.interactive, sceneRef, sessionRef, setContextMenu, setLocalSelectionJson, shellContextMenuFallback],
  );
  const onContextMenu = useCallback((event: MouseEvent<HTMLDivElement>) => {
    const host = event.currentTarget;
    const pointer = event.button === 2 || event.ctrlKey ||
      ("pointerType" in event.nativeEvent && event.nativeEvent.pointerType === "touch");
    const focusTarget = !pointer && event.target instanceof HTMLElement ? event.target : undefined;
    if (!openMenuAt(host, pointer ? { x: event.clientX, y: event.clientY } : editorMenuAnchor(host), pointer, focusTarget)) return;
    event.preventDefault();
    event.stopPropagation();
  }, [openMenuAt]);
  const deleteRequest = useRef(0);
  const deletePending = useRef(false);
  useEffect(() => () => { deleteRequest.current += 1; deletePending.current = false; }, [node.controllerId, node.surfaceId, windowInstanceId]);
  const ownsDeleteTarget = useCallback((target: HTMLElement): boolean => {
    const host = containerRef.current;
    return !!host && host.contains(target) && target.ownerDocument.activeElement === target && (target === canvasRef.current || (target.getAttribute("role") === "listbox" && !!target.closest("[data-canvas-outline]")));
  }, [canvasRef, containerRef]);
  const requestDelete = useCallback((target: HTMLElement): boolean => {
    const host = containerRef.current;
    const session = sessionRef.current;
    const canvas = canvasRef.current;
    if (!host || !canvas || !ownsDeleteTarget(target) || !scene?.interactive || !requestContextMenu || !session || session.defersDescriptorSyncFromJs?.() || deletePending.current) return false;
    const accepted = granularityByIdRef.current;
    const selection = selectionRef.current;
    const grouped = new Map<string, string[]>();
    for (const id of parseSelectionIds(selection.json)) {
      const domain = accepted.get(id);
      if (domain !== "node" && domain !== "edge" && domain !== "handle") continue;
      const ids = grouped.get(domain);
      if (ids) ids.push(id); else grouped.set(domain, [id]);
    }
    if (!grouped.has("node") && !grouped.has("edge")) return false;
    const owns = captureEditorSurfaceOwner(host, target);
    const request = ++deleteRequest.current;
    deletePending.current = true;
    const point = editorMenuAnchor(canvas);
    void requestContextMenu({ windowInstanceId: windowInstanceId ?? undefined, menu: { id: "board2d" }, surface: { surfaceId: node.surfaceId, kind: "board2d", hits: [], selection: Array.from(grouped, ([domain, ids]) => ({ domain, ids })) }, point }).then(items => {
      if (deleteRequest.current !== request || !owns(target) || !ownsDeleteTarget(target) || sessionRef.current !== session || !sceneRef.current?.interactive || granularityByIdRef.current !== accepted || selectionRef.current !== selection) return;
      const item = boardDeleteMenuAction(items);
      if (item?.action) asPersonChoice(() => dispatch(item.action!, { ...item.args, ...(windowInstanceId == null ? {} : { windowId: windowInstanceId }) }));
    }).catch(() => {}).finally(() => { if (deleteRequest.current === request) deletePending.current = false; });
    return true;
  }, [canvasRef, containerRef, dispatch, granularityByIdRef, node.surfaceId, ownsDeleteTarget, requestContextMenu, scene?.interactive, sceneRef, selectionRef, sessionRef, windowInstanceId]);
  const onContextMenuKey = useCallback((event: KeyboardEvent<HTMLElement>) => {
    const host = containerRef.current;
    const target = event.target instanceof HTMLElement ? event.target : event.currentTarget;
    if ((event.key === "Delete" || event.key === "Backspace") && !event.nativeEvent.isComposing && !event.ctrlKey && !event.metaKey && !event.altKey && !event.shiftKey && !event.defaultPrevented && ownsDeleteTarget(target) && scene?.interactive) {
      if (event.repeat || deletePending.current || requestDelete(target)) {
        event.preventDefault();
        event.stopPropagation();
      }
      return;
    }
    const activeId = target.getAttribute("aria-activedescendant");
    const active = activeId ? target.ownerDocument.getElementById(activeId) : null;
    const anchor = active && target.contains(active) ? active : target;
    if (!host || !editorMenuKey(event) || !openMenuAt(host, editorMenuAnchor(anchor), false, target)) return;
    event.preventDefault();
    event.stopPropagation();
  }, [containerRef, openMenuAt, ownsDeleteTarget, requestDelete, scene?.interactive]);
  const onOutlineContextMenu = useCallback((event: MouseEvent<HTMLElement>) => {
    const host = containerRef.current;
    const target = event.target instanceof HTMLElement ? event.target : event.currentTarget;
    if (!host || !openMenuAt(host, editorMenuAnchor(target), false, target)) return;
    event.preventDefault();
    event.stopPropagation();
  }, [containerRef, openMenuAt]);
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

  const cameraJson = core.presentedViewport?.cameraJson ?? scene?.cameraJson ?? "";
  const overlayCamera = useMemo(() => parseBoardCamera(cameraJson) ?? { x: 0, y: 0, zoom: 1 }, [cameraJson]);
  const { acceptedGlyphCatalogsJson } = core;
  const toolRunTracePathForShape = useMemo(() => board2dToolRunTracePathForShape(board2dToolRunTraceShapes(acceptedGlyphCatalogsJson)), [acceptedGlyphCatalogsJson]);
  const onToolRunTraceCursor = useToolRunTraceCursorEcho(windowInstanceId);
  return { menuEnabled, onContextMenu, onContextMenuKey, onOutlineContextMenu, onDragLeave, onDragOver, onDrop, onToolRunTraceCursor, overlayCamera, toolRunTracePathForShape };
}

export type BoardCore5 = BoardCore4 & ReturnType<typeof useBoardContextMenuAndDrop>;
// #endregion Board2dHost
