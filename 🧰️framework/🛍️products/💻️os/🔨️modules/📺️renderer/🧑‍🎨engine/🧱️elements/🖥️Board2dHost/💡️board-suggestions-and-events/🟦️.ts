/** 💡️ Board2dHost suggestions and events: the suggestion menu and its rows, the hover paint and dispatch and the buffered board event drain, flush, snapshot and selection application with the peer gesture end and camera interaction settle. */
import { useCallback, useEffect, useMemo, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { type Board2dScene } from "@semio-tech/framework";
import { useTreeWindowContext } from "../../🗣️Interpreter/🪟️tree-windows/🟦️.ts";
import { createCoalescingActionDispatcher } from "../../🛠️ShellHelpers/🛑️extension-io/🟦️.ts";
import { suggestionPopupOwnsWindow, suggestionRowsWithFocus, useSuggestionSubmenuSearch } from "../../🎣️suggestion-submenu/🟦️.ts";
import { EMPTY_BOARD2D_SNAPSHOT, projectBoard2dSnapshot, board2dHoverActionArgs, board2dKindDomainById, board2dKindHoverFromElementId, board2dSuggestionMenuItems, board2dSuggestionMenuOwnsWindow, type BoardCamera, type BoardEventRow, latestBoard2dHoverId, parseBoard2dSuggestionMenu, parseBoardCamera } from "../🔬️board-parsing/🟦️.ts";
import { bufferBoard2dEvents, coalesceBoard2dEventRows, collectBoardLiveMirrorMutations, partitionBoardEventActions } from "../📡️board-events/🟦️.ts";
import { applyBoard2dHighlightedIds, applySnapshotToSession, applyToSession, boardPeerOwnsGesture, pushBoardLiveMirrorMutations, shouldDeferBoardSnapshot } from "../🔄️session-sync/🟦️.ts";
import type { BoardCore1 } from "../🧰️board-session-state/🟦️.ts";
import { type Board2dWasmSession } from "@semio-tech/framework/canvas/react-renderer";

// #region Board2dHost
/** 💡️ Wires the suggestion menu, hover and the buffered board event flush. */
export function useBoardSuggestionsAndEvents(core: BoardCore1) {
  const { appliedGuestSelectionRef, setContextMenu, setSnapshotRefused, setSnapshotPending, bootSyncedRef, boardStatusRef, boardSelectionPendingRef, cameraInteractionActiveRef, cameraSettleTimeoutRef, canvasRef, containerRef, contextMenu, hoverActiveRef, dispatch, dispatchSettled, dispatchBoardDocument, dispatchSuggestion, mapSuggestionMenu, node, onPeerGestureEndedRef, peerScope, pendingCameraDispatchRef, pendingEventRowsRef, pendingSelectionJsonRef, pendingSnapshotSceneRef, publishBoardVitals, scene, sceneRef, sessionEpoch, sessionRef, rememberGuestSelection, setLocalSelectionJson, selectionRef, setSuggestionFocus, suggestionCheckingPlacementLabel, suggestionNoPlacementLabel, windowInstanceId } = core;
  const pageWindow = useTreeWindowContext();
  const acceptedSnapshotRef = useRef<{ session: Board2dWasmSession; snapshotJson: string; selectionAction?: string } | null>(null);
  const hasAcceptedSnapshot = useCallback(() => {
    const accepted = acceptedSnapshotRef.current;
    return accepted !== null && accepted.session === sessionRef.current && boardStatusRef.current.snapshotParsed === true;
  }, [boardStatusRef, sessionRef]);
  const acknowledgePage = useCallback((applied: Board2dScene) => {
    const page = applied.pageResolution;
    if (!windowInstanceId || !page || !Number.isInteger(page.requested) || !Number.isInteger(page.resolved) || !Number.isInteger(page.generation) || page.generation <= 0 || page.generation > 0xffff_ffff || page.requested < 0 || page.requested > 0xffff_ffff || page.resolved < 0 || page.resolved >= page.requested) return;
    pageWindow?.resolveFormPage?.(windowInstanceId, page.requested, page.resolved, page.generation);
  }, [pageWindow, windowInstanceId]);
  useEffect(() => {
    const accepted = acceptedSnapshotRef.current;
    if (scene && accepted?.session === sessionRef.current && accepted.snapshotJson === scene.snapshotJson && boardStatusRef.current.snapshotParsed === true && !pendingSnapshotSceneRef.current) acknowledgePage(scene);
  }, [scene?.snapshotJson, scene?.pageResolution?.requested, scene?.pageResolution?.resolved, scene?.pageResolution?.generation, sessionEpoch, acknowledgePage]);
  useEffect(() => {
    const accepted = acceptedSnapshotRef.current;
    if (!scene || !accepted || accepted.session !== sessionRef.current || accepted.snapshotJson !== scene.snapshotJson || boardStatusRef.current.snapshotParsed !== true || pendingSnapshotSceneRef.current) return;
    const action = typeof scene.selectionAction === "string" && scene.selectionAction.length > 0 ? scene.selectionAction : undefined;
    if (accepted.selectionAction === action) return;
    accepted.session.setExtendedSelectionEnabled?.(action !== undefined);
    accepted.selectionAction = action;
  }, [scene?.snapshotJson, scene?.selectionAction, sessionEpoch]);
  //#region SuggestionMenu
  const suggestionMenu = useMemo(() => parseBoard2dSuggestionMenu(scene?.suggestionMenuJson), [scene?.suggestionMenuJson]);
  const suggestionMenuOwnsThisWindow = board2dSuggestionMenuOwnsWindow(suggestionMenu, windowInstanceId ?? undefined);
  const suggestionPopupOwnsThisWindow = suggestionPopupOwnsWindow(suggestionMenu, windowInstanceId ?? undefined);
  useSuggestionSubmenuSearch(contextMenu?.suggestTarget ?? null, { x: contextMenu?.x ?? 0, y: contextMenu?.y ?? 0 }, windowInstanceId ?? undefined, dispatch, () => setSuggestionFocus(null));
  useEffect(() => {
    if (!suggestionMenuOwnsThisWindow) setSuggestionFocus(null);
  }, [suggestionMenuOwnsThisWindow]);
  /** 📂️ The candidate rows one suggestion menu lists — the context menu's "suggest" submenu and the floating
   * popup share them. A submenu whose search has not echoed back yet lists the pending row. */
  const suggestionRows = useMemo(() => {
    const listed = suggestionMenuOwnsThisWindow && suggestionMenu ? suggestionMenu : { open: true, x: 0, y: 0, hoveredIndex: 0, submenu: true, pending: true, candidates: [] };
    const rows = mapSuggestionMenu(board2dSuggestionMenuItems(listed, { checkingPlacement: suggestionCheckingPlacementLabel, noPlacement: suggestionNoPlacementLabel }));
    return suggestionRowsWithFocus(rows, listed, setSuggestionFocus);
  }, [mapSuggestionMenu, suggestionCheckingPlacementLabel, suggestionMenu, suggestionMenuOwnsThisWindow, suggestionNoPlacementLabel]);
  const closeSuggestionMenu = useCallback(() => dispatchSuggestion("closeHandleSuggestions"), [dispatchSuggestion]);

  useEffect(() => {
    const session = sessionRef.current;
    if (!session) return;
    if (!suggestionPopupOwnsThisWindow || !suggestionMenu?.handleId) {
      applyToSession(session, (s) => s.brushCancelSlot?.());
      return;
    }
    applyToSession(session, (s) => {
      s.brushOpenSlot?.(suggestionMenu.handleId!);
      s.brushSetCandidateIndex?.(suggestionMenu.hoveredIndex);
    });
  }, [sessionEpoch, suggestionMenu?.handleId, suggestionMenu?.hoveredIndex, suggestionPopupOwnsThisWindow]);

  //#endregion SuggestionMenu

  //#region Hover
  const [boardVitals, setBoardVitals] = useState(EMPTY_BOARD2D_SNAPSHOT);
  const granularityByIdRef = useRef(EMPTY_BOARD2D_SNAPSHOT.granularityById);
  const [acceptedGlyphCatalogsJson, setAcceptedGlyphCatalogsJson] = useState("{}");
  const appliedStyleRef = useRef<{ session: Board2dWasmSession; glyphCatalogsJson?: string; placementCompatibilityJson?: string } | null>(null);
  const syncBoardStyle = useCallback((session: Board2dWasmSession, current: Board2dScene) => {
    if (appliedStyleRef.current?.session !== session) appliedStyleRef.current = { session };
    const applied = appliedStyleRef.current;
    if (applied.glyphCatalogsJson !== current.glyphCatalogsJson) {
      applyToSession(session, (engine) => {
        engine.setKindCatalogsJson(current.glyphCatalogsJson);
        applied.glyphCatalogsJson = current.glyphCatalogsJson;
        setAcceptedGlyphCatalogsJson(current.glyphCatalogsJson);
      });
    }
    if (applied.placementCompatibilityJson !== current.placementCompatibilityJson) {
      applyToSession(session, (engine) => {
        engine.setHandleLinkCompatJson?.(current.placementCompatibilityJson);
        applied.placementCompatibilityJson = current.placementCompatibilityJson;
      });
    }
  }, []);
  const setSnapshotProjection = useCallback((snapshotJson?: string) => {
    if (snapshotJson === undefined) {
      appliedStyleRef.current = null;
      setAcceptedGlyphCatalogsJson("{}");
    }
    const projection = snapshotJson === undefined ? EMPTY_BOARD2D_SNAPSHOT : projectBoard2dSnapshot(snapshotJson);
    granularityByIdRef.current = projection.granularityById;
    setContextMenu(null);
    setBoardVitals(projection);
  }, [setContextMenu]);
  const interactionDomainId = scene?.domainId;
  /** 🩺️ Imperative mirror of the painted hover — no React state, so a pointermove never re-renders the host. */
  const publishHoverPaint = useCallback((id: string | null) => {
    const container = containerRef.current;
    if (!container) return;
    if (id === null) container.removeAttribute("data-board-hover-paint-id");
    else container.setAttribute("data-board-hover-paint-id", id);
  }, []);

  const syncGuestHover = useCallback((session: Board2dWasmSession, hoveredId: string | null) => {
    if (hoverActiveRef.current) return;
    publishHoverPaint(hoveredId);
    applyToSession(session, (engine) => engine.setHoveredIdSilent?.(hoveredId));
  }, [publishHoverPaint]);

  /** 🖱️ Transitive KIND hover: pointing at a catalogue kind row anywhere in the chrome paints every
   * node/handle/edge of that kind on EVERY board pane, the 2d twin of puzzle 3d's `hoveredKindId`. The
   * engine already owns the whole mechanism (`set_hovered_kind_silent` → `ids_matching_kind_hover` →
   * `hovered_style_kind`); nothing called it, which is why 2B had to leave the catalogue rows unbound.
   *
   * 🧲️ It listens on the document rather than taking a per-row action, for two reasons: a hover is not a
   * document verb (it must never cost a guest round trip or a repaint), and a per-row `UiValue` arg map
   * is exactly the tree-row cost that starves sibling panels. The row is recognised by ITS OWN kind id
   * matched against this board's catalogs, so no panel id scheme and no plugin name is hard-coded here. */
  const kindDomainById = useMemo(() => board2dKindDomainById(acceptedGlyphCatalogsJson), [acceptedGlyphCatalogsJson]);
  const kindDomainByIdRef = useRef(kindDomainById);
  kindDomainByIdRef.current = kindDomainById;
  useEffect(() => {
    const container = containerRef.current;
    let painted: string | null = null;
    const paint = (hover: { readonly domain: string; readonly kindId: string } | null): void => {
      const next = hover ? `${hover.domain}:${hover.kindId}` : null;
      if (next === painted) return;
      painted = next;
      applyToSession(sessionRef.current, (session) => session.setHoveredKindSilent?.(hover?.domain ?? null, hover?.kindId ?? null));
      if (!container) return;
      if (next === null) container.removeAttribute("data-board-hovered-kind");
      else container.setAttribute("data-board-hovered-kind", next);
    };
    const onPointerOver = (event: globalThis.PointerEvent): void => {
      const target = event.target instanceof globalThis.Element ? event.target.closest<globalThis.HTMLElement>("[id]") : null;
      paint(board2dKindHoverFromElementId(target?.id, kindDomainByIdRef.current));
    };
    globalThis.document.addEventListener("pointerover", onPointerOver, true);
    return () => {
      globalThis.document.removeEventListener("pointerover", onPointerOver, true);
      paint(null);
    };
  }, [sessionEpoch]);
  /** 🐁️ At most one `interactionHover` round trip outstanding, the rest coalesced onto the latest
   * target — the board twin of `World3dHost`'s `dispatchInstanceHover`. An app declaring no interaction
   * domain publishes nothing rather than dispatching a verb no window kind owns. */
  const dispatchBoardHover = useMemo(
    () =>
      createCoalescingActionDispatcher<string | null>((id) => {
        if (!interactionDomainId) return undefined;
        const domain = id && granularityByIdRef.current.get(id);
        return dispatchSettled("interactionHover", board2dHoverActionArgs(interactionDomainId, domain === "ambiguous" ? "node" : domain || "node", domain === "ambiguous" ? null : id));
      }),
    [dispatchSettled, interactionDomainId],
  );
  //#endregion Hover

  //#region BoardEventFlush
  const drainIntoBuffer = useCallback((includeCamera = true): boolean => {
    const session = sessionRef.current;
    if (!session) return false;
    try {
      const json = session.drainEventsJson();
      if (!json || json === "[]") return false;
      const rows = JSON.parse(json) as BoardEventRow[];
      const hovered = latestBoard2dHoverId(rows);
      if (hovered !== undefined) {
        publishHoverPaint(hovered);
        dispatchBoardHover(hovered);
      }
      const mutations = collectBoardLiveMirrorMutations(rows);
      pushBoardLiveMirrorMutations(peerScope, node.controllerId, node.surfaceId, mutations);
      if (mutations.selectionIds) setLocalSelectionJson(JSON.stringify(mutations.selectionIds));
      const pending = pendingEventRowsRef.current;
      const added = bufferBoard2dEvents(pending, rows, includeCamera);
      if (pending.length !== boardStatusRef.current.pendingEvents) {
        boardStatusRef.current.pendingEvents = pending.length;
        publishBoardVitals();
      }
      return added;
    } catch {}
    return false;
  }, [dispatchBoardHover, peerScope, node.controllerId, node.surfaceId, publishBoardVitals, publishHoverPaint]);

  /** 🐢️ Mirror of `applyPendingSnapshotIfReady` for the selection-only echo — a peer-owned gesture defers the plugin's `selectionJson` so it doesn't clobber a mirrored preselect highlight mid-marquee. */
  const applyPendingSelectionIfReady = useCallback(
    (session: Board2dWasmSession): void => {
      const pendingSelectionJson = pendingSelectionJsonRef.current;
      if (pendingSelectionJson === null || pendingSnapshotSceneRef.current) return;
      if (boardPeerOwnsGesture(peerScope, node.controllerId, node.surfaceId)) return;
      pendingSelectionJsonRef.current = null;
      applyToSession(session, (s) => {
        if (s.setSelectionIdsJsonSilent) s.setSelectionIdsJsonSilent(pendingSelectionJson);
        else s.setSelectionIdsJson(pendingSelectionJson);
        rememberGuestSelection(pendingSelectionJson);
      });
    },
    [peerScope, node.controllerId, node.surfaceId, rememberGuestSelection],
  );

  /** 🩺️ Records one snapshot-apply verdict into the status vitals and republishes them, so a
   * refused snapshot names itself in the DOM instead of only in the console. */
  const recordSnapshotVerdict = useCallback(
    (applied: Board2dScene, parsed: boolean): void => {
      if (parsed) setSnapshotProjection(applied.snapshotJson);
      else setContextMenu(null);
      setSnapshotRefused(!parsed);
      boardStatusRef.current.snapshotParsed = parsed;
      boardStatusRef.current.snapshotChars = applied.snapshotJson.length;
      boardStatusRef.current.refusalReason = parsed ? "" : "engine refused the snapshot";
      boardStatusRef.current.guestRevision += 1;
      containerRef.current?.setAttribute("data-board-snapshot-parsed", String(parsed));
      publishBoardVitals();
    },
    [publishBoardVitals, setContextMenu, setSnapshotProjection],
  );

  const acceptedCameraRef = useRef<{session:Board2dWasmSession;cameraJson:string}|null>(null);
  const snapshotFrameRef = useRef<number | null>(null);
  const heldGestureSnapshotRef = useRef<{ session: Board2dWasmSession; scene: Board2dScene } | null>(null);
  const retryFocusRef = useRef<{ scene: Board2dScene; trigger: HTMLElement } | null>(null);
  const cancelSnapshotFrame = useCallback(() => {
    if (snapshotFrameRef.current !== null) cancelAnimationFrame(snapshotFrameRef.current);
    snapshotFrameRef.current = null;
  }, []);
  const discardPendingSnapshot = useCallback(() => {
    cancelSnapshotFrame();
    pendingSnapshotSceneRef.current = null;
    heldGestureSnapshotRef.current = null;
    retryFocusRef.current = null;
    setSnapshotPending(false);
  }, [cancelSnapshotFrame, setSnapshotPending]);
  useEffect(() => () => cancelSnapshotFrame(), [cancelSnapshotFrame]);

  const applyPendingSnapshotIfReady = useCallback(
    (session: Board2dWasmSession, liveCamera?: BoardCamera): void => {
      const pendingScene = pendingSnapshotSceneRef.current;
      if (!pendingScene || (heldGestureSnapshotRef.current?.session === session && heldGestureSnapshotRef.current.scene === pendingScene)) return;
      if (session.defersDescriptorSyncFromJs?.() || cameraInteractionActiveRef.current || boardPeerOwnsGesture(peerScope, node.controllerId, node.surfaceId)) return;
      const apply = () => {
        snapshotFrameRef.current = null;
        if (sessionRef.current !== session || pendingSnapshotSceneRef.current !== pendingScene) return;
        if (session.defersDescriptorSyncFromJs?.() || cameraInteractionActiveRef.current || boardPeerOwnsGesture(peerScope, node.controllerId, node.surfaceId)) return;
        pendingSnapshotSceneRef.current = null;
        const retryFocus = retryFocusRef.current;
        retryFocusRef.current = null;
        const currentScene = sceneRef.current?.snapshotJson === pendingScene.snapshotJson ? sceneRef.current : pendingScene;
        pendingSelectionJsonRef.current = null;
        applyToSession(session, (s) => {
          let browseCamera:BoardCamera|undefined;
          const accepted=acceptedCameraRef.current;
          if(currentScene.browse && !currentScene.interactive && accepted?.session===s && accepted.cameraJson===currentScene.cameraJson){
            try{browseCamera=parseBoardCamera(s.cameraJson()) ?? undefined;}catch{}
          }
          const parsed = applySnapshotToSession(s, currentScene, liveCamera ?? browseCamera);
          if (parsed) {
            acceptedCameraRef.current={session:s,cameraJson:currentScene.cameraJson};
            const selectionAction = typeof currentScene.selectionAction === "string" && currentScene.selectionAction.length > 0 ? currentScene.selectionAction : undefined;
            s.setExtendedSelectionEnabled?.(selectionAction !== undefined);
            acceptedSnapshotRef.current={session:s,snapshotJson:currentScene.snapshotJson,selectionAction};
            rememberGuestSelection(currentScene.selectionJson);
            syncBoardStyle(s, currentScene);
            syncGuestHover(s, currentScene.hoveredId ?? null);
            applyBoard2dHighlightedIds(s, currentScene);
          }
          recordSnapshotVerdict(currentScene, parsed);
          if (parsed && sessionRef.current === s) {
            acknowledgePage(currentScene);
            if (retryFocus?.scene === pendingScene && retryFocus.trigger.ownerDocument.activeElement === retryFocus.trigger) canvasRef.current?.focus({ preventScroll: true });
          }
        });
        if (!bootSyncedRef.current) {
          bootSyncedRef.current = true;
          try { session.drainEventsJson(); } catch {}
        }
        setSnapshotPending(false);
      };
      cancelSnapshotFrame();
      if (!shouldDeferBoardSnapshot(pendingScene) || typeof requestAnimationFrame !== "function") apply();
      else {
        setSnapshotPending(true);
        snapshotFrameRef.current = requestAnimationFrame(() => { snapshotFrameRef.current = requestAnimationFrame(apply); });
      }
    },
    [peerScope, node.controllerId, node.surfaceId, recordSnapshotVerdict, cancelSnapshotFrame, setSnapshotPending, syncGuestHover, rememberGuestSelection, syncBoardStyle, acknowledgePage],
  );

  const retrySnapshot = useCallback((trigger: HTMLElement) => {
    const session = sessionRef.current;
    const requested = sceneRef.current;
    if (!session || !requested || boardStatusRef.current.snapshotParsed !== false || pendingSnapshotSceneRef.current) return;
    retryFocusRef.current = { scene: requested, trigger };
    pendingSnapshotSceneRef.current = requested;
    setSnapshotPending(true);
    applyPendingSnapshotIfReady(session);
  }, [applyPendingSnapshotIfReady, setSnapshotPending]);

  const holdGestureSnapshot = useCallback((session: Board2dWasmSession) => {
    const pending = pendingSnapshotSceneRef.current;
    if (!pending) return null;
    cancelSnapshotFrame();
    const held = { session, scene: pending };
    heldGestureSnapshotRef.current = held;
    return held;
  }, [cancelSnapshotFrame]);

  const resumeGestureSnapshot = useCallback((held: NonNullable<typeof heldGestureSnapshotRef.current>, camera?: BoardCamera) => {
    if (heldGestureSnapshotRef.current !== held) return;
    heldGestureSnapshotRef.current = null;
    if (sessionRef.current === held.session && pendingSnapshotSceneRef.current === held.scene) {
      applyPendingSnapshotIfReady(held.session, camera);
    }
  }, [applyPendingSnapshotIfReady]);

  const dispatchBoardEventRows = useCallback((rows: readonly BoardEventRow[], held?: NonNullable<typeof heldGestureSnapshotRef.current> | null) => {
    const selection = rows.some(row => row.name === "select");
    const pendingSelection = boardSelectionPendingRef.current;
    const localSelection = selectionRef.current;
    const guestSelection = appliedGuestSelectionRef.current;
    if (selection) pendingSelection.count += 1;
    const tasks = partitionBoardEventActions(rows, acceptedSnapshotRef.current?.selectionAction).map(item => dispatchBoardDocument(item.action, item.args));
    return Promise.all(tasks).then(results => {
      if (selection) pendingSelection.count -= 1;
      if (held) resumeGestureSnapshot(held);
      if (!selection) return;
      if (pendingSelection !== boardSelectionPendingRef.current || pendingSelection.count !== 0 || selectionRef.current !== localSelection) return;
      const accepted = appliedGuestSelectionRef.current;
      if (accepted === guestSelection && !results.includes(false)) return;
      const session = sessionRef.current;
      if (!session) return;
      pendingSelectionJsonRef.current = accepted.json;
      applyPendingSelectionIfReady(session);
    });
  }, [applyPendingSelectionIfReady, dispatchBoardDocument, resumeGestureSnapshot]);
  const dispatchBufferedEvents = useCallback((batch?: ReturnType<typeof coalesceBoard2dEventRows>, held?: typeof heldGestureSnapshotRef.current): Promise<void> | null => {
    if (pendingEventRowsRef.current.length === 0) return null;
    const { rows, camera } = batch ?? coalesceBoard2dEventRows(pendingEventRowsRef.current);
    pendingEventRowsRef.current = [];
    boardStatusRef.current.pendingEvents = 0;
    publishBoardVitals();
    if (camera) dispatch("setCamera", { camera });
    if (rows.length) return dispatchBoardEventRows(rows, held);
    if (held) resumeGestureSnapshot(held, camera ?? undefined);
    return null;
  }, [dispatch, dispatchBoardEventRows, publishBoardVitals, resumeGestureSnapshot]);

  const drainAndMaybeFlush = useCallback((): void => {
    if (!drainIntoBuffer()) return;
    const batch = coalesceBoard2dEventRows(pendingEventRowsRef.current);
    if (batch.flushNow) dispatchBufferedEvents(batch);
  }, [drainIntoBuffer, dispatchBufferedEvents]);

  const flushBoardEvents = useCallback((): void => {
    drainIntoBuffer();
    dispatchBufferedEvents();
  }, [drainIntoBuffer, dispatchBufferedEvents]);

  onPeerGestureEndedRef.current = settlement => {
    const session = sessionRef.current;
    if (!session) return;
    if (settlement) {
      const held = holdGestureSnapshot(session);
      void settlement.then(() => {
        if (held) resumeGestureSnapshot(held);
        if (sessionRef.current === session) applyPendingSelectionIfReady(session);
      });
      return;
    }
    applyPendingSnapshotIfReady(session);
    applyPendingSelectionIfReady(session);
  };

  /** 🫧️ Keeps an incoming scene held through the gesture's document action, without discarding it. */
  const settleGestureEnd = useCallback(
    (session: Board2dWasmSession): Promise<void> | null => {
      drainIntoBuffer();
      if (pendingEventRowsRef.current.length) {
        const held = holdGestureSnapshot(session);
        pendingSelectionJsonRef.current = null;
        return dispatchBufferedEvents(undefined, held);
      }
      applyPendingSnapshotIfReady(session);
      applyPendingSelectionIfReady(session);
      return null;
    },
    [applyPendingSnapshotIfReady, applyPendingSelectionIfReady, dispatchBufferedEvents, drainIntoBuffer, holdGestureSnapshot],
  );

  /** 🐁️ Marks a wheel-zoom gesture in flight so scene-driven camera echoes (which lag several ticks behind during a fast scroll) don't fight the live local zoom — mirrors `defersDescriptorSyncFromJs` for pan/drag, which the engine doesn't track for wheel. */
  const beginCameraInteraction = useCallback((): void => {
    cameraInteractionActiveRef.current = true;
    if (cameraSettleTimeoutRef.current) clearTimeout(cameraSettleTimeoutRef.current);
    cameraSettleTimeoutRef.current = setTimeout(() => {
      cameraInteractionActiveRef.current = false;
      cameraSettleTimeoutRef.current = null;
      const session = sessionRef.current;
      const pendingCamera = pendingCameraDispatchRef.current;
      if (session) applyPendingSnapshotIfReady(session, pendingCamera?.camera);
      if (pendingCamera) {
        pendingCameraDispatchRef.current = null;
        dispatch("setCamera", pendingCamera);
      }
    }, 350);
  }, [applyPendingSnapshotIfReady, dispatch]);

  useEffect(
    () => () => {
      if (cameraSettleTimeoutRef.current) clearTimeout(cameraSettleTimeoutRef.current);
    },
    [],
  );
  //#endregion BoardEventFlush
  return { hasAcceptedSnapshot, retrySnapshot, acceptedGlyphCatalogsJson, boardVitals, granularityByIdRef, setSnapshotProjection, syncBoardStyle, applyPendingSelectionIfReady, applyPendingSnapshotIfReady, cancelSnapshotFrame, discardPendingSnapshot, beginCameraInteraction, closeSuggestionMenu, dispatchBoardEventRows, drainAndMaybeFlush, drainIntoBuffer, flushBoardEvents, interactionDomainId, syncGuestHover, recordSnapshotVerdict, settleGestureEnd, suggestionMenu, suggestionMenuOwnsThisWindow, suggestionPopupOwnsThisWindow, suggestionRows };
}

export type BoardCore2 = BoardCore1 & ReturnType<typeof useBoardSuggestionsAndEvents>;
// #endregion Board2dHost
