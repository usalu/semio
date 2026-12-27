/** 🔸️ The document transfer ref phase of useDocumentTransferAndTabs. */
import { lostGesturesV1 } from "../../../📐️Canvas2dHost/🫥️lost-gesture/🟦️.ts";
import { KEY_SELECTS_V1, toolChoiceV1 } from "../../🧰️tool-choice/🟦️.ts";
import { keptWindowConfigsV1 } from "../../../💾️kept-view/🪟️window-configs/🟦️.ts";
import { localizedLabelTextV1 } from "../../📣️replay-refusal/🟦️.ts";
import { whenTransfersEndV1 } from "../../🗃️browser-documents/🟦️.ts";
import { resolveRuntimeKeyV1 } from "../../🗄️shell-uri-documents/🔑️runtime-key/🟦️.ts";
import { useCallback, useEffect, useMemo, useRef, useState } from "../../../⚛️react-port/🟦️.ts";
import { FOCUS_ROW_CONTROL_ACTION_ID, FOCUS_ROW_CONTROL_ARG_ROW, type LocalizedLabel, panelTabKindId, resolveModeTools, resolveProgramCommandAddressV1, resolveWindowActions, SET_ACTIVE_TOOL_ACTION_ID, SET_ACTIVE_UTILITY_ACTION_ID } from "@semio-tech/framework";
import { focusedRowKeyV1, isFocusRowControlKeyV1 } from "../../🎯️focus-row-control/🟦️.ts";
import { canvasKeepsEscapeV1, createEntryStepsV1, cycleWindowV1, drawingSurfaceWindowV1, entryWindowV1, gestureWindowV1, resolveGestureKeyV1 } from "../../⌨️gesture-keys/🟦️.ts";
import { handleGripFocusKeyV1 } from "../../🎯️grip-focus/🟦️.ts";
import { KEYBINDING_UNOWNED_CODE, effectiveChordsV1, hoveredWindowIdV1, historyVerbForChordV1, keybindingUnownedTextV1, modeLayoutStacksV1, reservedShellChordsV1, toolRunStartArgsV1, routeAppKeybindingV1, type WindowScopeInstanceV1, type WindowScopeKindV1 } from "../../⌨️window-scope/🟦️.ts";
import { appFindV1, declaredAppFindV1, keybindingControlIdV1, shellOverridesForAppV1 } from "../../../../../../../../../🔨️modules/🛂️manifest/⌨️shortcuts/🟦️.ts";
import { SEARCH_LINE_RELEASE_EVENT_V1, SHELL_KEYBINDINGS, formatKeybindingShortcut, registerEscapeKeeperV1, useShellKeydown } from "@semio-tech/ui-react";
import { localDocumentOwnerIdentityForSessionV1 } from "../../../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { actionStageKey } from "../../../🐚️Shell/🗃️state-shapes/🟦️.ts";
import { actionRequiresStagedForm } from "../../../🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🟦️.tsx";
import { cleanInterpreterFieldYieldsHistory, controlOwnsKeyboardEvent, isEditableEventTarget, keyboardEventMatchesChord, resolveKeybindingIntent, keybindingInvokesWithArgs, resolveToolShortcutIdV1, resolveUtilityShortcutIdV1, toolShortcutBlockedByFocus } from "../../../🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import { resolveAppLabel, resolveManifestLabel } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { panelAnchorForGroup } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import type { BrowserActorPanelHostV1 } from "../../../🛠️ShellHelpers/🌳️tree-windows/🟦️.tsx";
import { uiIntentToActionDescriptor } from "../../../🗣️Interpreter/🎬️intent-descriptor/🟦️.ts";
import { captureSystemMediaPaste, workspacePasteKeybinding } from "../../../🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts";
import { MEDIA_SIZE_REFUSED_CODE_V1, mediaClipboardNoticeCodeV1, mediaClipboardNoticeTextV1, mediaClipboardPortsV1, offerPastedMediaV1, routeMediaFilesV1, SYSTEM_MEDIA_ARG, SYSTEM_MEDIA_PLACE_ARG, systemPasteArgsV1 } from "../../../🛠️ShellHelpers/🖼️media-clipboard/🟦️.ts";
import { droppedSetNoticeTextV1, importDroppedFilesV1, takesDroppedSetV1 } from "../../../🛠️ShellHelpers/🛬️file-drop-port/🟦️.ts";
import { resolveDispatchTarget } from "../../🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🟦️.ts";
import { surfacePointV1 } from "../../../🛠️ShellHelpers/📍️surface-point/🟦️.ts";
import { externalTextFragment } from "../../../🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts";
import { droppedSizeV1, planDroppedFilesV1 } from "../../🛬️natural-file-drop/🧩️placement/🟦️.ts";
import { naturalFileActionV1 } from "../../⚡️host-effects/📥️document-load-effects/📚️natural-file-action/🟦️.ts";
import { commandWireMarkupBytesV1 } from "../../../🛠️ShellHelpers/🎞️media-import/🟦️.ts";
import { documentTransferNoticeTextV1 } from "../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { SVG_MEDIA_TYPE_V1 } from "../../../🛠️ShellHelpers/🖼️media-clipboard/🧭️route/🟦️.ts";
import { FRAMEWORK_CHAT_PANEL_ID } from "../../../📌️ChromePanels/🆔️panel-ids/🟦️.ts";
import { focusAgentApprovalV1 } from "../../../🤖️AgentApprovals/🟦️.tsx";
import type { ShellCoreAfterThemeDriverSettings } from "../../🎨️theme-driver-settings/🟦️.tsx";
import type { buildScopeState } from "../🔶️scope/🟦️.tsx";
import { gestureCommandsOfActionsV1, registerGestureCommandSourceV1 } from "../../../🎛️gesture-bar/🟦️.tsx";
import { runAfterGestureLanesV1 } from "../../🎯️input-ledger/🟦️.ts";
import { createKeyChainV1 } from "../../⛓️key-chain/🟦️.ts";
import { actsOncePerPressV1, heldCommandsV1 } from "../../⏸️held-command/🟦️.ts";
import { droppedWindowV1, installNaturalFileDropV1, type NaturalFileHoldV1, type NaturalFilePlacementV1 } from "../../🛬️natural-file-drop/🟦️.ts";
import { openingStateV1 } from "../../🔀️document-switch/🟦️.ts";
import { DROP_OPENING_POLL_MS_V1, droppedFilesHeldV1, droppedOpeningCodeV1, droppedOpeningTextV1, holdDroppedFilesV1, type DroppedDocumentSignalsV1 } from "../../🛬️natural-file-drop/⏳️opening/🟦️.ts";
import { documentOpeningV1 } from "../../🛟️browser-recovery/🟦️.ts";
import { NEW_DOCUMENT_COMMAND_V1, offersNewDocumentV1 } from "../../🆕️new-document/🟦️.ts";
import { currentDocumentNameV1 } from "../../🗂️local-documents/🟦️.ts";
import { shellInputBarrierV1 } from "../../../🚦️input-order/🟦️.ts";

const keyChain = createKeyChainV1();
/** 🚦️ A key command holds viewport input from the keystroke on, also while it waits behind the key before it or a gesture. */
const chainKeyDispatch = (run: () => Promise<unknown>): Promise<unknown> => shellInputBarrierV1.until(keyChain(run));
const afterGestureLanes = <T,>(run: () => Promise<T>): Promise<T> => shellInputBarrierV1.until(runAfterGestureLanesV1(run));
const entrySteps = createEntryStepsV1();


/** 📥️ The kind a file dropped while a drawing opens is kept under until the opening is over. */
const DROPPED_FILES_CHOICE_V1 = "openDroppedFiles";

/** 🔹 Builds documentTransferRef, revealAgentApproval, revealedApprovalIdsRef, handleAppKeydown of useDocumentTransferAndTabs. */
export function useDocumentTransferRefState({ openKeptFile, returnToProgram, exportDocumentArchive, importDocumentArchive, exportMediaFile, saveNaturalFile, openNaturalFile, newDocument, saveDocument, renameDocument, trackDocumentTransfer, notifyDocumentTransfer, core, dispatch, agentBridge, session, focusedApp, focusedWindowInstancesRef, activeWindowIdRef, focusedSpawnedId, effectiveModeLayoutRef, uiKeybindingOverrides, activeUtilityByWindowIdRef, onAction, utilityGenerationFor, activeToolIdRef, toolGeneration, appLabelsOverlay, uiTerminology, uiLocale, showTransientNotice, clipboardFragmentRef, clipboardQueue, actionPaneExpandedByWindowIdRef, actionPaneStagedArgsByKeyRef, scope, openDocumentSessionsRef, localDocumentOwnerRegistry, panel, foldSpaceDirectoryRef, browserActorUiByRuntimeKeyRef, browserActorUiVersion, onBrowserActorIntent, onActionStable }: Pick<ReturnType<typeof buildScopeState>, "openKeptFile" | "returnToProgram" | "exportDocumentArchive" | "importDocumentArchive" | "exportMediaFile" | "saveNaturalFile" | "openNaturalFile" | "newDocument" | "saveDocument" | "renameDocument" | "trackDocumentTransfer" | "notifyDocumentTransfer" | "dispatch" | "agentBridge" | "session" | "focusedApp" | "focusedWindowInstancesRef" | "activeWindowIdRef" | "focusedSpawnedId" | "effectiveModeLayoutRef" | "uiKeybindingOverrides" | "activeUtilityByWindowIdRef" | "onAction" | "utilityGenerationFor" | "activeToolIdRef" | "toolGeneration" | "appLabelsOverlay" | "uiTerminology" | "uiLocale" | "showTransientNotice" | "clipboardFragmentRef" | "clipboardQueue" | "actionPaneExpandedByWindowIdRef" | "actionPaneStagedArgsByKeyRef" | "scope" | "openDocumentSessionsRef" | "localDocumentOwnerRegistry" | "panel" | "foldSpaceDirectoryRef" | "browserActorUiByRuntimeKeyRef" | "browserActorUiVersion" | "onBrowserActorIntent" | "onActionStable"> & { readonly core: ShellCoreAfterThemeDriverSettings }) {
  const [documentsView, setDocumentsView] = useState<Readonly<{ renaming: string | null }> | null>(null);
  const showDocuments = (): void => setDocumentsView({ renaming: null });
  const renameCurrentDocument = async (): Promise<void> => {
    const documentId = await saveDocument();
    if (documentId !== null) setDocumentsView({ renaming: documentId });
  };
  const whenTransfersEnd = (ended: () => void) => whenTransfersEndV1(core.documentTransfersRef, core.taskManagerListenersRef, ended);
  const transfer = { openKeptFile, returnToProgram, exportDocumentArchive, importDocumentArchive, exportMediaFile, saveNaturalFile, openNaturalFile, newDocument, saveDocument, showDocuments, renameCurrentDocument, trackDocumentTransfer, notifyDocumentTransfer, whenTransfersEnd };
  const documentTransferRef = useRef(transfer);
  documentTransferRef.current = transfer;
  core.documentTransferRef = documentTransferRef;
  const importDroppedFiles = (files: readonly File[], target: EventTarget | null, tree?: () => Promise<readonly File[]>): Promise<void> | undefined => {
    const windowId = droppedWindowV1(document, target, activeWindowIdRef.current)?.element.id;
    if (!session || !windowId) return undefined;
    const { app } = resolveDispatchTarget({ ...core, panel, session, action: { controllerId: session.app.controllerId, action: "", args: { windowId } } }).targetSession;
    const ports: Parameters<typeof importDroppedFilesV1>[3] = { open: (file) => documentTransferRef.current.openNaturalFile(file), dispatch: async (action) => void (await onAction(action)), refuse: (name, maximumBytes) => documentTransferRef.current.notifyDocumentTransfer("import-size-limit", name, "error", { maximumBytes }), report: (report) => {
      const text = droppedSetNoticeTextV1(report, uiLocale);
      if (text !== undefined) showTransientNotice(text, "warning", "file-drop.skipped");
    } };
    if (tree === undefined || !takesDroppedSetV1(app)) return importDroppedFilesV1(app, windowId, files, ports);
    const failed = () => documentTransferRef.current.notifyDocumentTransfer("import-failed", files[0]?.name ?? "", "error");
    return tree().then((inside) => importDroppedFilesV1(app, windowId, inside, ports) ?? failed(), (error: unknown) => {
      failed();
      console.warn("[os-shell] dropped folder reading failed", error);
    });
  };
  const placeDroppedFilesRef = useRef<NaturalFilePlacementV1>(() => undefined);
  useEffect(() => lostGesturesV1.subscribe(() => notifyDocumentTransfer("stroke-lost", "", "error")), [notifyDocumentTransfer]);
  placeDroppedFilesRef.current = (files, target, client, tree) => {
    const found = droppedWindowV1(document, target, activeWindowIdRef.current);
    const surface = found?.under === false ? found.element.querySelector("[data-drawing-surface]") : (target as Partial<Element> | null)?.closest?.("[data-drawing-surface]");
    const app = focusedApp ?? session?.app;
    const ports = mediaClipboardPortsV1(app);
    if (!surface || !app || ports.length === 0 || files.length === 0) return importDroppedFiles(files, target, tree);
    const windowId = surface.getAttribute("data-window-instance-id") ?? undefined;
    const point = found?.under === false ? undefined : surfacePointV1(surface, client.x, client.y);
    return (async () => {
      const routed = await routeMediaFilesV1(ports, files);
      for (const { file, maximumBytes } of routed.refused) showTransientNotice(documentTransferNoticeTextV1("import-size-limit", file.name, uiLocale, maximumBytes), "warning", MEDIA_SIZE_REFUSED_CODE_V1);
      for (const group of routed.groups.filter((entry) => entry.port.maximumCount !== undefined))
        await onAction({ controllerId: app.controllerId, action: "paste", args: { windowId, [SYSTEM_MEDIA_ARG]: offerPastedMediaV1(group.files), ...(point === undefined ? {} : { [SYSTEM_MEDIA_PLACE_ARG]: point }) } });
      const single = routed.groups.filter((entry) => entry.port.maximumCount === undefined).flatMap((entry) => entry.files);
      const steps = await planDroppedFilesV1(single, point, droppedSizeV1, ports.some((port) => port.mimeTypes.includes(SVG_MEDIA_TYPE_V1)) && !ports.some((port) => naturalFileActionV1(app, port.action) !== null), commandWireMarkupBytesV1(session?.pluginId ?? ""));
      if (steps.length > 1) showTransientNotice(mediaClipboardNoticeTextV1("drop-steps", uiLocale), "warning", mediaClipboardNoticeCodeV1("drop-steps"));
      for (const step of steps) {
        if (step.kind === "paste") {
          const [first, ...more] = step.texts;
          await onAction({ controllerId: app.controllerId, action: "paste", args: { windowId, fragment: externalTextFragment(first!, more), ...(step.position === undefined ? {} : { position: step.position, anchor: step.anchor }) } });
        } else await onAction({ controllerId: app.controllerId, action: "paste", args: { windowId, [SYSTEM_MEDIA_ARG]: offerPastedMediaV1([step.file]), ...(step.args === undefined ? {} : { [SYSTEM_MEDIA_PLACE_ARG]: step.args }) } });
      }
      for (const file of routed.unrouted) await (importDroppedFiles([file], target) ?? documentTransferRef.current.openNaturalFile(file));
    })();
  };
  const droppedDocumentSignals = (): DroppedDocumentSignalsV1 => {
    const focused = core.sessionRef.current;
    return { opening: documentOpeningV1.get()?.kind ?? null, ...core.browserOpeningRef.current, loading: focused !== null && core.documentLoadGateRef.current.loading(focused.pluginId, focused.instanceId) };
  };
  const holdDroppedRef = useRef<NaturalFileHoldV1>(() => undefined);
  holdDroppedRef.current = (files, client) => {
    if (!droppedFilesHeldV1(droppedDocumentSignals())) return undefined;
    const names = files.map((file) => file.name).join(", ");
    const tell = (notice: "waiting" | "not-opened") => showTransientNotice(droppedOpeningTextV1(notice, names, uiLocale), notice === "waiting" ? "info" : "warning", droppedOpeningCodeV1(notice));
    return holdDroppedFilesV1(droppedDocumentSignals, () => tell("waiting"), () => new Promise((resolve) => setTimeout(resolve, DROP_OPENING_POLL_MS_V1))).then((outcome) => {
      if (outcome !== "not-opened") return document.elementFromPoint?.(client.x, client.y) ?? document.body;
      tell("not-opened");
      return null;
    });
  };
  useEffect(() => installNaturalFileDropV1(window, (file) => {
    const open = () => documentTransferRef.current.openNaturalFile(file);
    return openingStateV1.keep(DROPPED_FILES_CHOICE_V1, () => void open()) ? Promise.resolve() : open();
  }, (files, target, client, tree) => {
    const place = () => placeDroppedFilesRef.current(files, target, client, tree);
    return openingStateV1.keep(DROPPED_FILES_CHOICE_V1, () => void place()) ? undefined : place();
  }, (files, client) => holdDroppedRef.current(files, client)), []);
  //#endregion 📤️DocumentTransfer
  /** ⛩️ An approval request has ONE affordance: its row in the agent conversation. Revealing the chat panel
   * is what makes it visible; `focus` additionally moves keyboard focus onto it (the footer notice's
   * Review), retried across a few frames while the panel mounts. */
  const revealAgentApproval = useCallback((approvalId: string, focus = true) => {
    dispatch({ type: "SET_PANEL_PATH", anchor: "top-right", value: [FRAMEWORK_CHAT_PANEL_ID] });
    dispatch({ type: "SET_PANEL_VISIBLE", anchor: "top-right", value: true });
    if (!focus) return;
    let frames = 0;
    const attempt = () => {
      if (focusAgentApprovalV1(approvalId) || frames++ >= 30) return;
      requestAnimationFrame(attempt);
    };
    requestAnimationFrame(attempt);
  }, []);
  /** 🔔️ Every NEWLY arrived approval reveals the conversation it lives in — without taking focus from what
   * the human is typing; the footer notice and its live region carry the announcement. */
  const revealedApprovalIdsRef = useRef(new Set<string>());
  useEffect(() => {
    for (const approval of agentBridge.pendingApprovals) {
      if (revealedApprovalIdsRef.current.has(approval.approvalId)) continue;
      revealedApprovalIdsRef.current.add(approval.approvalId);
      revealAgentApproval(approval.approvalId, false);
    }
  }, [agentBridge.pendingApprovals, revealAgentApproval]);

  const spaceTapRef = useRef<(() => void) | null>(null);
  useEffect(() => registerEscapeKeeperV1((event) => {
    const windowIds = modeLayoutStacksV1(effectiveModeLayoutRef.current).flatMap((stack) => [...stack.windowIds]);
    const surfaceWindowId = drawingSurfaceWindowV1(event.target);
    return canvasKeepsEscapeV1({
      running: (!isEditableEventTarget(event.target) || entryWindowV1(event.target) !== null) && gestureWindowV1(windowIds) !== null,
      surface: surfaceWindowId !== null,
      utility: surfaceWindowId === null ? "" : (activeUtilityByWindowIdRef.current[surfaceWindowId] ?? ""),
    });
  }), []);
  const handleAppKeydown = useCallback(
    (event: globalThis.KeyboardEvent) => {
      if (event.defaultPrevented || event.isComposing || !session) return;
      const keyApp = focusedApp ?? session.app;
      if (heldCommandsV1.open()) {
        if (event.key === "Escape") {
          event.preventDefault();
          heldCommandsV1.cancel();
          return;
        }
        const merges = (binding: (typeof keyApp.keybindings)[number]) => keyApp.windowKinds.some((kind) => resolveWindowActions(keyApp, kind).some((action) => action.id === binding.action.action && action.repeatMerges))
          && effectiveChordsV1(binding.keys, keybindingControlIdV1(binding.action.action, binding.action.args), uiKeybindingOverrides).some((chord) => keyboardEventMatchesChord(event, chord));
        if (!["Shift", "Control", "Alt", "Meta"].includes(event.key) && !keyApp.keybindings.some(merges)) heldCommandsV1.commit();
      }
      const instances = focusedWindowInstancesRef.current;
      const focusedWindowId = activeWindowIdRef.current ?? (focusedSpawnedId !== null ? (instances[0]?.id ?? null) : (session.viewState.windowId ?? session.viewState.activeWindowKindId ?? null));
      const mounted: readonly WindowScopeInstanceV1[] = modeLayoutStacksV1(effectiveModeLayoutRef.current)
        .flatMap((stack) => [...stack.windowIds])
        .map((id) => ({ id, windowKindId: instances.find((instance) => instance.id === id)?.windowKindId ?? id }));
      const scopeKinds: readonly WindowScopeKindV1[] = keyApp.windowKinds.map((kind) => ({ id: kind.id, actionIds: resolveWindowActions(keyApp, kind).map((action) => action.id) }));
      const reservedChords = reservedShellChordsV1(SHELL_KEYBINDINGS, shellOverridesForAppV1(uiKeybindingOverrides, declaredAppFindV1(keyApp) !== null));
      const actionDefinition = (windowKindId: string, actionId: string) => {
        const kind = keyApp.windowKinds.find((entry) => entry.id === windowKindId);
        return kind ? resolveWindowActions(keyApp, kind).find((action) => action.id === actionId) : undefined;
      };
      const gestureWindowId = gestureWindowV1([hoveredWindowIdV1(scope.rootRef.current), focusedWindowId, ...mounted.map((instance) => instance.id)]);
      const surfaceWindowId = drawingSurfaceWindowV1(event.target);
      const entryWindowId = entryWindowV1(event.target);
      const gestureTargetId = entryWindowId ?? (event.key === "Tab" || event.key === "Escape" ? surfaceWindowId : null) ?? gestureWindowId ?? focusedWindowId;
      const editable = isEditableEventTarget(event.target) && !cleanInterpreterFieldYieldsHistory(event);
      const entry = editable && entryWindowId !== null;
      const running = entry ? gestureWindowV1([entryWindowId]) !== null : gestureWindowId !== null;
      const cycle = cycleWindowV1(entry ? entryWindowId : surfaceWindowId);
      if (entry && (!running || event.key === "Enter" || event.key === "Escape")) entrySteps.reset(entryWindowId);
      const gestureOverridesFocus = editable ? entry && (event.key === "Tab" ? (running || cycle) && !event.defaultPrevented : event.key === "Escape" && running) : gestureWindowId !== null && (event.key === "Escape" || event.key === "Backspace" || event.key === "Delete");
      const shortcutUtilityId = resolveUtilityShortcutIdV1(keyApp.keybindings.map((binding) => ({ ...binding, keys: uiKeybindingOverrides[keybindingControlIdV1(binding.action.action, binding.action.args)] ?? binding.keys })), event, toolShortcutBlockedByFocus(event));
      if (controlOwnsKeyboardEvent(event) && !gestureOverridesFocus && shortcutUtilityId === null) return;
      const targetKindId = mounted.find((instance) => instance.id === gestureTargetId)?.windowKindId;
      const declares = (actionId: string) => scopeKinds.some((kind) => kind.actionIds.includes(actionId)) ? scopeKinds.some((kind) => kind.id === targetKindId && kind.actionIds.includes(actionId)) : keyApp.keybindings.some((binding) => binding.action.action === actionId);
      const gestureBinding = keyApp.keybindings.find((binding) => binding.action.action.startsWith("gesture") && declares(binding.action.action) && effectiveChordsV1(binding.keys, keybindingControlIdV1(binding.action.action, binding.action.args), uiKeybindingOverrides).some((chord) => keyboardEventMatchesChord(event, chord)));
      const decision = resolveGestureKeyV1({
        key: event.key,
        modified: event.ctrlKey || event.metaKey || event.altKey || event.shiftKey,
        running,
        utility: gestureTargetId ? (activeUtilityByWindowIdRef.current[gestureTargetId] ?? "") : "",
        editable,
        entry,
        bound: gestureBinding?.action.action ?? null,
        declaresEscape: declares("canvasEscape"),
        declaresBack: declares("gestureBack"),
        surface: surfaceWindowId !== null,
        cycle,
        previous: entrySteps.previous(entryWindowId) && declares("gesturePrevious"),
      });
      if (decision.kind === "native") return;
      if (decision.kind !== "continue") {
        event.preventDefault();
        if (decision.kind === "swallow") return;
        const bound = keyApp.keybindings.find((binding) => binding.action.action === decision.actionId)?.action ?? { controllerId: keyApp.controllerId, action: decision.actionId, args: undefined };
        const dispatchGestureKey = () => void afterGestureLanes(() => onAction({ ...bound, args: { ...(typeof bound.args === "object" && bound.args !== null ? (bound.args as Record<string, unknown>) : {}), windowId: gestureTargetId } }));
        if (decision.kind === "tap") {
          if (!event.repeat) spaceTapRef.current = dispatchGestureKey;
          return;
        }
        dispatchGestureKey();
        if (entry && event.key === "Tab" && entryWindowId !== null) {
          entrySteps.step(entryWindowId, event.shiftKey ? -1 : 1);
          event.target?.dispatchEvent(new CustomEvent(SEARCH_LINE_RELEASE_EVENT_V1, { bubbles: true }));
        }
        if (decision.kind === "dispatch") return;
      }
      if (handleGripFocusKeyV1(event)) {
        event.preventDefault();
        return;
      }
      if (isFocusRowControlKeyV1(event)) {
        const rowKey = focusedRowKeyV1(event.target);
        if (rowKey !== null) {
          event.preventDefault();
          void onAction({ controllerId: keyApp.controllerId, action: FOCUS_ROW_CONTROL_ACTION_ID, args: { [FOCUS_ROW_CONTROL_ARG_ROW]: rowKey } });
          return;
        }
      }
      if (event.key === "Escape") {
        const windowId = activeWindowIdRef.current;
        if (windowId && activeUtilityByWindowIdRef.current[windowId]) {
          event.preventDefault();
          void onAction({ controllerId: keyApp.controllerId, action: SET_ACTIVE_UTILITY_ACTION_ID, args: { windowId, utilityId: "", expectedGeneration: utilityGenerationFor(windowId) } });
          return;
        }
        if (activeToolIdRef.current) {
          event.preventDefault();
          void onAction({ controllerId: keyApp.controllerId, action: SET_ACTIVE_TOOL_ACTION_ID, args: { toolId: "", expectedGeneration: toolGeneration() } });
          return;
        }
      }
      const shortcutToolId = resolveToolShortcutIdV1(resolveModeTools(keyApp, session.viewState.activeModeId ?? keyApp.defaultModeId).map((tool) => ({ ...tool, keys: uiKeybindingOverrides[`${SET_ACTIVE_TOOL_ACTION_ID}:toolId=${tool.id}`] ?? tool.keys })), event, toolShortcutBlockedByFocus(event));
      if (shortcutToolId !== null) {
        event.preventDefault();
        void onAction({ controllerId: keyApp.controllerId, action: SET_ACTIVE_TOOL_ACTION_ID, args: { toolId: shortcutToolId, expectedGeneration: toolGeneration() } });
        return;
      }
      if (shortcutUtilityId !== null) {
        const offers = (windowId: string | null) => mounted.some((instance) => instance.id === windowId && keyApp.windowKinds.some((kind) => kind.id === instance.windowKindId && (kind.utilities ?? []).includes(shortcutUtilityId)));
        const windowId = [hoveredWindowIdV1(scope.rootRef.current), focusedWindowId, activeWindowIdRef.current, ...mounted.map((instance) => instance.id)].find((id) => offers(id ?? null));
        if (windowId) {
          event.preventDefault();
          toolChoiceV1.chose(windowId, shortcutUtilityId);
          if (activeUtilityByWindowIdRef.current[windowId] !== shortcutUtilityId) void chainKeyDispatch(() => runAfterGestureLanesV1(() => onAction({ controllerId: keyApp.controllerId, action: SET_ACTIVE_UTILITY_ACTION_ID, args: { windowId, utilityId: shortcutUtilityId, [KEY_SELECTS_V1]: true } })));
          return;
        }
      }
      for (const binding of keyApp.keybindings) {
        if (binding.action.action === SET_ACTIVE_TOOL_ACTION_ID || binding.action.action === SET_ACTIVE_UTILITY_ACTION_ID) continue;
        for (const chord of effectiveChordsV1(binding.keys, keybindingControlIdV1(binding.action.action, binding.action.args), uiKeybindingOverrides)) {
          if (!keyboardEventMatchesChord(event, chord)) continue;
          if (reservedChords.has(chord)) continue;
          if (event.repeat && actsOncePerPressV1(binding.action.action, [...(keyApp.commands ?? []), ...(keyApp.modes.find((mode) => mode.id === (session.viewState.activeModeId ?? keyApp.defaultModeId))?.commands ?? [])])) {
            event.preventDefault();
            return;
          }
          if (appFindV1(binding.action.action, binding.action.args)) {
            event.preventDefault();
            void onAction(binding.action);
            return;
          }
          const commandAddress = resolveProgramCommandAddressV1({ pluginId: session.pluginId, app: keyApp, activeModeId: session.viewState.activeModeId ?? keyApp.defaultModeId }, binding.action.action);
          const route = routeAppKeybindingV1({ kinds: scopeKinds, mounted, focusedWindowId, hoveredWindowId: hoveredWindowIdV1(scope.rootRef.current), actionId: binding.action.action, editableFocused: controlOwnsKeyboardEvent(event), isCommand: commandAddress !== null });
          if (route.kind === "suppressed") return;
          if (route.kind === "command") {
            if (!commandAddress || commandAddress.owner === "os" || !("app" in commandAddress.owner) || commandAddress.owner.app.pluginId !== session.pluginId || commandAddress.owner.app.appId !== keyApp.id || !["copy", "cut", "paste"].includes(commandAddress.commandId)) { event.preventDefault(); void chainKeyDispatch(() => runAfterGestureLanesV1(() => onAction({ ...binding.action }))); return; }
            const windowId = focusedWindowId ?? activeWindowIdRef.current;
            const args = { ...(typeof binding.action.args === "object" && binding.action.args !== null ? binding.action.args : {}), ...(windowId ? { windowId } : {}) };
            if (binding.action.action === "paste") {
              const readPaste = captureSystemMediaPaste(document);
              void chainKeyDispatch(() => runAfterGestureLanesV1(async () => {
                const pasted = systemPasteArgsV1(mediaClipboardPortsV1(keyApp), await readPaste());
                return onAction({ ...binding.action, args: { ...args, ...pasted } });
              }));
            } else {
              event.preventDefault();
              void chainKeyDispatch(() => runAfterGestureLanesV1(() => onAction({ ...binding.action, args })));
            }
            return;
          }
          const target = route.target;
          if (binding.action.action !== "paste") event.preventDefault();
          if (target.windowId === null) {
            const anyDefinition = keyApp.windowKinds.flatMap((kind) => resolveWindowActions(keyApp, kind)).find((action) => action.id === binding.action.action);
            const label = anyDefinition ? resolveAppLabel(appLabelsOverlay, "action", anyDefinition.id, resolveManifestLabel(anyDefinition.label as LocalizedLabel | string, uiTerminology, uiLocale)) : binding.action.action;
            showTransientNotice(keybindingUnownedTextV1(uiLocale, formatKeybindingShortcut(chord), label), "info", KEYBINDING_UNOWNED_CODE);
            return;
          }
          const targetWindowId = target.windowId;
          const targetKindId = mounted.find((instance) => instance.id === targetWindowId)?.windowKindId ?? targetWindowId;
          const definition = actionDefinition(targetKindId, binding.action.action);
          if (!definition) return;
          if (target.kind === "owner") dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: targetWindowId });
          const start = toolRunStartArgsV1({ actionId: binding.action.action, args: binding.action.args, tools: resolveModeTools(keyApp, session.viewState.activeModeId ?? keyApp.defaultModeId), activeToolId: activeToolIdRef.current });
          if (start) {
            void chainKeyDispatch(() => runAfterGestureLanesV1(() => onAction({ ...binding.action, args: { ...start, windowId: targetWindowId } })));
            return;
          }
          if (definition.repeatMerges) {
            const args = { ...(typeof binding.action.args === "object" && binding.action.args !== null ? (binding.action.args as Record<string, unknown>) : {}), windowId: targetWindowId };
            heldCommandsV1.press(event.code, definition.id, (step) => afterGestureLanes(() => onAction({ ...binding.action, args: { ...args, ...step } })));
            return;
          }
          if (actionRequiresStagedForm(definition) && !keybindingInvokesWithArgs(definition, binding.action.args)) {
            const paste = workspacePasteKeybinding(definition.id, targetWindowId);
            if (paste) {
              const readPaste = captureSystemMediaPaste(document);
              void chainKeyDispatch(() => runAfterGestureLanesV1(async () => {
                const pasted = systemPasteArgsV1(mediaClipboardPortsV1(keyApp), await readPaste());
                return onAction({ controllerId: keyApp.controllerId, ...paste, args: { ...paste.args, ...pasted } });
              }));
              return;
            }
            const expanded = actionPaneExpandedByWindowIdRef.current[targetWindowId] ?? null;
            const staged = actionPaneStagedArgsByKeyRef.current[actionStageKey(targetWindowId, definition.id)] ?? {};
            const intent = resolveKeybindingIntent(definition, expanded, staged);
            if (intent.kind === "execute") {
              onAction({ controllerId: keyApp.controllerId, action: intent.actionId, args: { ...(typeof intent.args === "object" && intent.args !== null ? intent.args : {}), windowId: targetWindowId } });
            } else if (intent.kind === "open") {
              dispatch({ type: "SET_ACTION_PANE_FOLDED", windowId: targetWindowId, value: false });
              dispatch({ type: "SET_ACTION_PANE_EXPANDED", windowId: targetWindowId, value: intent.actionId });
            }
            return;
          }
          const dispatchKey = () => afterGestureLanes(() => onAction({ ...binding.action, args: { ...(typeof binding.action.args === "object" && binding.action.args !== null ? (binding.action.args as Record<string, unknown>) : {}), windowId: targetWindowId } }));
          if (binding.action.action === "canvasEscape") void dispatchKey(); else chainKeyDispatch(dispatchKey);
          return;
        }
      }
      const historyVerb = keyApp.role === "viewer" ? null : historyVerbForChordV1(event, uiKeybindingOverrides, keyboardEventMatchesChord);
      if (historyVerb !== null) {
        event.preventDefault();
        void chainKeyDispatch(() => runAfterGestureLanesV1(() => onAction({ controllerId: keyApp.controllerId, action: historyVerb })));
      }
    },
    [onAction, session, focusedApp, focusedSpawnedId, appLabelsOverlay, showTransientNotice, uiKeybindingOverrides, uiLocale, uiTerminology, utilityGenerationFor, toolGeneration],
  );
  useShellKeydown(scope.rootRef, handleAppKeydown);
  useEffect(() => {
    if (!session) return;
    const keyApp = focusedApp ?? session.app;
    return registerGestureCommandSourceV1((windowId) => {
      const windowKindId = focusedWindowInstancesRef.current.find((instance) => instance.id === windowId)?.windowKindId ?? windowId;
      const kind = keyApp.windowKinds.find((entry) => entry.id === windowKindId);
      if (!kind) return [];
      const actions = resolveWindowActions(keyApp, kind).map((action) => ({ id: action.id, label: resolveAppLabel(appLabelsOverlay, "action", action.id, resolveManifestLabel(action.label as LocalizedLabel | string, uiTerminology, uiLocale)) }));
      return gestureCommandsOfActionsV1({ keybindings: keyApp.keybindings, actions }).map((command) => {
        const bound = keyApp.keybindings.find((binding) => binding.action.action === command.actionId)?.action ?? { controllerId: keyApp.controllerId, action: command.actionId };
        return { ...command, run: () => void afterGestureLanes(() => onAction({ ...bound, args: { ...(typeof bound.args === "object" && bound.args !== null ? (bound.args as Record<string, unknown>) : {}), windowId } })) };
      });
    });
  }, [session, focusedApp, appLabelsOverlay, uiTerminology, uiLocale, onAction]);
  useEffect(() => {
    const forget = () => { spaceTapRef.current = null; };
    const onKeyUp = (event: globalThis.KeyboardEvent) => {
      const tap = spaceTapRef.current;
      if (event.key !== " " || !tap) return;
      event.preventDefault();
      forget();
      tap();
    };
    const release = (event: globalThis.KeyboardEvent) => heldCommandsV1.release(event.code);
    const settle = () => void heldCommandsV1.commit();
    document.addEventListener("keyup", onKeyUp);
    document.addEventListener("keyup", release);
    document.addEventListener("visibilitychange", settle);
    window.addEventListener("pointerdown", forget, true);
    window.addEventListener("pointerdown", settle, true);
    window.addEventListener("blur", forget);
    window.addEventListener("blur", settle);
    return () => {
      settle();
      document.removeEventListener("keyup", release);
      document.removeEventListener("visibilitychange", settle);
      window.removeEventListener("pointerdown", settle, true);
      window.removeEventListener("blur", settle);
      document.removeEventListener("keyup", onKeyUp);
      window.removeEventListener("pointerdown", forget, true);
      window.removeEventListener("blur", forget);
    };
  }, []);

  /** 📌️ Reverse-lookup: `openDocumentSessionsRef` is keyed by exact runtime identity, never
   * the other way around (no `ActiveSession.documentId` field exists — see `📓️w3-a-report.md`'s
   * "Design decisions"). This tiny scan intentionally runs on every render because `openDocument`
   * fills the ref while retaining the same visible session identity. */
  const focusedProgram = core.focusedProgram;
  const currentDocumentRuntimeKey = focusedProgram ? resolveRuntimeKeyV1(openDocumentSessionsRef.current, focusedProgram) : null;
  const currentDocumentEntry = currentDocumentRuntimeKey === null ? undefined : openDocumentSessionsRef.current.get(currentDocumentRuntimeKey);
  useEffect(() => {
    const program = core.loadedPluginsRef.current.find((entry) => entry.handle.pluginId === focusedProgram?.pluginId)?.handle;
    if (program && focusedProgram) keptWindowConfigsV1.named(program, focusedProgram.instanceId, () => resolveRuntimeKeyV1(openDocumentSessionsRef.current, focusedProgram));
  }, [currentDocumentRuntimeKey]);
  const currentLocalDocumentOwnerIdentity = !focusedProgram
    ? null
    : localDocumentOwnerIdentityForSessionV1(
      { pluginId: focusedProgram.pluginId, appId: focusedProgram.appId, sessionInstanceId: focusedProgram.instanceId },
      currentDocumentRuntimeKey !== null && currentDocumentEntry !== undefined ? { runtimeKey: currentDocumentRuntimeKey, clientInstanceId: currentDocumentEntry.clientInstanceId }
        : focusedSpawnedId !== null ? { runtimeKey: `spawned:${focusedSpawnedId}`, clientInstanceId: focusedSpawnedId } : undefined,
    );
  const currentLocalDocumentOwner = currentLocalDocumentOwnerIdentity === null ? null : localDocumentOwnerRegistry.acquire(currentLocalDocumentOwnerIdentity);
  core.localSourceOwnerRef.current = currentLocalDocumentOwner;
  const sourcePlugin = focusedProgram === null ? null : core.loadedPluginsRef.current.find(entry => entry.handle.pluginId === focusedProgram.pluginId)?.handle ?? null;
  useEffect(() => {
    const owner = currentLocalDocumentOwnerIdentity === null ? null : localDocumentOwnerRegistry.acquire(currentLocalDocumentOwnerIdentity);
    core.localSourceOwnerRef.current = owner;
    if (owner && sourcePlugin) core.localSourceRefreshRef.current(sourcePlugin, owner.identity.sessionInstanceId);
    return () => {
      if (core.localSourceOwnerRef.current === owner) core.localSourceOwnerRef.current = null;
    };
  }, [currentLocalDocumentOwner, sourcePlugin, core.localSourceOwnerRef, core.localSourceRefreshRef, localDocumentOwnerRegistry]);
  useEffect(() => {
    localDocumentOwnerRegistry.retain([
      ...[...openDocumentSessionsRef.current.entries()].map(([runtimeKey, entry]) => ({ pluginId: entry.session.pluginId, appId: entry.session.app.id, sessionInstanceId: entry.session.instanceId, runtimeKey, clientInstanceId: entry.clientInstanceId })),
      ...(panel?.spawnedApps ?? []).map(spawned => ({ pluginId: spawned.pluginId, appId: spawned.appId, sessionInstanceId: spawned.instanceId, runtimeKey: `spawned:${spawned.id}`, clientInstanceId: spawned.id })),
      ...(currentDocumentEntry === undefined && currentLocalDocumentOwnerIdentity !== null ? [currentLocalDocumentOwnerIdentity] : []),
    ]);
  });
  useEffect(() => {
    foldSpaceDirectoryRef.current();
  }, [currentDocumentRuntimeKey, session?.pluginId, session?.instanceId]);
  const currentBrowserActorUi = useMemo(
    () => {
      const actor = currentDocumentRuntimeKey === null ? undefined : browserActorUiByRuntimeKeyRef.current.get(currentDocumentRuntimeKey);
      return actor?.clientInstanceId === currentDocumentEntry?.clientInstanceId && actor?.sessionInstanceId === focusedProgram?.instanceId ? actor : undefined;
    },
    [browserActorUiVersion, currentDocumentRuntimeKey, currentDocumentEntry, focusedProgram?.instanceId],
  );
  /** 🎭️ The panel route of an actor-bound document ({@link BrowserActorPanelHostV1}): its intents go to the verified
   * actor under the panel's own surface; `browserActorUiVersion` moves when a panel store first arrives. */
  const browserActorPanelIntent = useMemo(
    () => currentDocumentRuntimeKey === null || currentBrowserActorUi === undefined ? null : (tabId: string, intent: Parameters<typeof uiIntentToActionDescriptor>[0]) => onBrowserActorIntent(currentDocumentRuntimeKey, currentBrowserActorUi, tabId, intent),
    [currentBrowserActorUi, currentDocumentRuntimeKey, onBrowserActorIntent],
  );
  const focusedBrowserActorPanels = useMemo(
    (): BrowserActorPanelHostV1 | null => browserActorPanelIntent === null || currentBrowserActorUi === undefined ? null : { stores: new Map(currentBrowserActorUi.panels), onIntent: browserActorPanelIntent, onAction: onActionStable },
    [browserActorPanelIntent, browserActorUiVersion, currentBrowserActorUi, onActionStable],
  );

  const activeRightPanelTab = focusedApp?.panelTabs.find((tab) => panelAnchorForGroup(tab.group) === "top-right");
  const activePanelTabId = panel?.activePanelTab ?? (activeRightPanelTab ? panelTabKindId(activeRightPanelTab.kind) : undefined) ?? (focusedApp?.panelTabs[0] ? panelTabKindId(focusedApp.panelTabs[0].kind) : undefined);
  const currentDocumentId = currentDocumentRuntimeKey === null ? null : openDocumentSessionsRef.current.get(currentDocumentRuntimeKey)?.documentId ?? null;
  const untitledName = core.localDataDir && offersNewDocumentV1(focusedApp) ? localizedLabelTextV1(NEW_DOCUMENT_COMMAND_V1.untitled, uiLocale) : null;
  const currentDocument = { id: currentDocumentId, name: currentDocumentNameV1(core.localCatalog.documents, currentDocumentId, untitledName) };
  return { documentsView, setDocumentsView, currentDocument, focusedBrowserActorPanels, revealAgentApproval, currentDocumentRuntimeKey, currentLocalDocumentOwner, currentBrowserActorUi };
}
