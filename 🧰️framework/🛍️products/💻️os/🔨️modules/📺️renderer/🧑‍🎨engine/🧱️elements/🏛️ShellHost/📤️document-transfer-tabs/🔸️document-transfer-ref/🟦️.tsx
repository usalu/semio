import { trackFileIntakeV1 } from "../../🏁️operation-settle/📥️handoff/intake.ts";
/** 🔸️ The document transfer ref phase of useDocumentTransferAndTabs. */
import { onByteFilesUnlistedV1 } from "../📦️archive-byte-references/🟦️.ts";
import { documentLibraryModeV1, documentViewRoutesV1 } from "../../🗂️local-documents/🚧️library-mode/🟦️.ts";
import { lostGesturesV1 } from "../../../📐️Canvas2dHost/🫥️lost-gesture/🟦️.ts";
import { noteAuthorUtilityIntentV1, UTILITY_CHOICE_MARK_V1 } from "../../🎯️requested-utility/🙋️author-choice/🟦️.ts";
import { editorTargetWindowId } from "../../../⌨️editor-input/🟦️.ts";
import type { ShellInputActionV1 } from "../../🎯️input-ledger/🟦️.ts";
import { withDeclaredCommandAddressV1 } from "../../📨️program-invocation/🟦️.ts";
import { keptWindowConfigsV1 } from "../../../💾️kept-view/🪟️window-configs/🟦️.ts";
import { localizedLabelTextV1 } from "../../📣️replay-refusal/🟦️.ts";
import { whenTransfersEndV1 } from "../../🗃️browser-documents/🟦️.ts";
import { resolveRuntimeKeyV1 } from "../../🗄️shell-uri-documents/🔑️runtime-key/🟦️.ts";
import { useCallback, useEffect, useMemo, useRef, useState } from "../../../⚛️react-port/🟦️.ts";
import { FOCUS_ROW_CONTROL_ACTION_ID, FOCUS_ROW_CONTROL_ARG_ROW, type LocalizedLabel, panelTabKindId, resolveModeTools, resolveWindowActions, SET_ACTIVE_TOOL_ACTION_ID, SET_ACTIVE_UTILITY_ACTION_ID } from "@semio-tech/framework";
import { focusedRowKeyV1, isFocusRowControlKeyV1, rowControlOriginWindowV1 } from "../../🎯️focus-row-control/🟦️.ts";
import { canvasKeepsEscapeV1, escapeLeavesUtilityV1, createEntryStepsV1, createGestureTapV1, cycleWindowV1, drawingSurfaceWindowV1, entryWindowV1, gestureInputWindowV1, windowGestureRunningV1, resolveGestureKeyV1 } from "../../⌨️gesture-keys/🟦️.ts";
import { handleGripFocusKeyV1 } from "../../🎯️grip-focus/🟦️.ts";
import { KEYBINDING_UNOWNED_CODE, effectiveChordsV1, resolveUtilityChordV1, historyVerbForChordV1, keybindingUnownedTextV1, modeLayoutStacksV1, reservedShellChordsV1, toolRunStartArgsV1, routeAppKeybindingV1, type WindowScopeInstanceV1, type WindowScopeKindV1 } from "../../⌨️window-scope/🟦️.ts";
import { appFindV1, declaredAppFindV1, keybindingControlIdV1, shellOverridesForAppV1 } from "../../../../../../../../../🔨️modules/🛂️manifest/⌨️shortcuts/🟦️.ts";
import { windowFindOwnsTargetV1 } from "../../🔎️app-find/🟦️.ts";
import { DOCUMENT_SWITCH_CONTRACT_V1, documentSwitchTextV1, heldForOpeningV1 } from "../../🔀️document-switch/🟦️.ts";
import { claimKeyboardEvent, SEARCH_LINE_RELEASE_EVENT_V1, SHELL_KEYBINDINGS, formatKeybindingShortcut, registerEscapeKeeperV1, shellOwnsInputV1, useShellKeydown } from "@semio-tech/ui-react";
import { localDocumentOwnerIdentityForSessionV1 } from "../../../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { actionStageKey } from "../../../🐚️Shell/🗃️state-shapes/🟦️.ts";
import { actionRequiresStagedForm } from "../../../🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🟦️.tsx";
import { cleanInterpreterFieldYieldsHistory, appShortcutBlockedByFocusV1, isEditableEventTarget, keyboardEventMatchesChord, resolveKeybindingIntent, keybindingInvokesWithArgs, resolveToolShortcutIdV1, matchAppShortcutV1, toolShortcutBlockedByFocus } from "../../../🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import { resolveAppLabel, resolveManifestLabel } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { panelAnchorForGroup } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import type { BrowserActorPanelHostV1 } from "../../../🛠️ShellHelpers/🌳️tree-windows/🟦️.tsx";
import { uiIntentToActionDescriptor } from "../../../🗣️Interpreter/🎬️intent-descriptor/🟦️.ts";
import { captureSystemMediaPaste, workspacePasteKeybinding } from "../../../🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts";
import { MEDIA_SIZE_REFUSED_CODE_V1, mediaClipboardNoticeCodeV1, mediaClipboardNoticeTextV1, mediaClipboardPortsV1, offerPastedMediaV1, routeMediaFilesV1, SYSTEM_MEDIA_ARG, SYSTEM_MEDIA_PLACE_ARG, systemPasteArgsV1, takePastedMediaV1 } from "../../../🛠️ShellHelpers/🖼️media-clipboard/🟦️.ts";
import { droppedSetNoticeTextV1, importDroppedFilesV1, takesDroppedSetV1 } from "../../../🛠️ShellHelpers/🛬️file-drop-port/🟦️.ts";
import { parsePanelState } from "../../../🛠️ShellHelpers/📌️panel/🟦️.ts";
import { liveChromeTargetV1 } from "../../🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🟦️.ts";
import { surfacePointV1 } from "../../../🛠️ShellHelpers/📍️surface-point/🟦️.ts";
import { externalTextFragment } from "../../../🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts";
import { droppedSizeV1, planDroppedFilesV1 } from "../../🛬️natural-file-drop/🧩️placement/🟦️.ts";
import { naturalFileActionV1 } from "../../⚡️host-effects/📥️document-load-effects/📚️natural-file-action/🟦️.ts";
import { commandWireMarkupBytesV1 } from "../../../🛠️ShellHelpers/🎞️media-import/command-wire.ts";
import { answerFileKeyV1, EVERYTHING_SAVED_LABEL_V1, naturalFileFormatV1, documentTransferNoticeTextV1 } from "../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { SVG_MEDIA_TYPE_V1 } from "../../../🛠️ShellHelpers/🖼️media-clipboard/🧭️route/🟦️.ts";
import { FRAMEWORK_CHAT_PANEL_ID } from "../../../📌️ChromePanels/🆔️panel-ids/🟦️.ts";
import { focusAgentApprovalV1 } from "../../../🤖️AgentApprovals/🟦️.tsx";
import type { ShellCoreAfterThemeDriverSettings } from "../../🎨️theme-driver-settings/🟦️.tsx";
import type { buildScopeState } from "../🔶️scope/🟦️.tsx";
import { gestureCommandBindingV1, gestureCommandsOfActionsV1, registerGestureCommandSourceV1 } from "../../../🎛️gesture-bar/🟦️.tsx";
import { captureShortcutDispatchV1, runAfterGestureLanesV1, runAfterReleaseV1 } from "../../🎯️input-ledger/🟦️.ts";
import { actsOncePerPressV1 } from "../../⏸️held-command/🟦️.ts";
import { droppedWindowV1, installNaturalFileDropV1, type NaturalFileHoldV1, type NaturalFilePlacementV1, type NaturalFileTreeV1 } from "../../🛬️natural-file-drop/🟦️.ts";
import { DROP_OPENING_POLL_MS_V1, droppedFilesHeldV1, droppedOpeningOwnerV1, droppedOpeningCodeV1, droppedOpeningTextV1, holdDroppedFilesV1, retainedDropOwnerV1, type DroppedDocumentSignalsV1 } from "../../🛬️natural-file-drop/⏳️opening/🟦️.ts";
import { documentOpeningV1 } from "../../🛟️browser-recovery/🟦️.ts";
import { NEW_DOCUMENT_COMMAND_V1, offersNewDocumentV1 } from "../../🆕️new-document/🟦️.ts";
import { currentDocumentNameV1 } from "../../🗂️local-documents/🟦️.ts";



/** 📥️ The kind a file dropped while a drawing opens is kept under until the opening is over. */
const DROPPED_FILES_CHOICE_V1 = "openDroppedFiles";

/** 🔹 Builds documentTransferRef, revealAgentApproval, revealedApprovalIdsRef, handleAppKeydown of useDocumentTransferAndTabs. */
export function useDocumentTransferRefState({ openKeptFile, returnToProgram, exportDocumentArchive, importDocumentArchive, exportMediaFile, saveNaturalFile, openNaturalFile, newDocument, saveDocument, renameDocument, trackDocumentTransfer, notifyDocumentTransfer, core, dispatch, agentBridge, session, focusedApp, focusedWindowInstancesRef, activeWindowIdRef, focusedSpawnedId, effectiveModeLayoutRef, uiKeybindingOverrides, activeUtilityByWindowIdRef, onAction, utilityGenerationFor, activeToolIdRef, toolGeneration, appLabelsOverlay, uiTerminology, uiLocale, showTransientNotice, clipboardFragmentRef, clipboardQueue, actionPaneExpandedByWindowIdRef, actionPaneStagedArgsByKeyRef, scope, openDocumentSessionsRef, localDocumentOwnerRegistry, panel, foldSpaceDirectoryRef, browserActorUiByRuntimeKeyRef, browserActorUiVersion, onBrowserActorIntent, onActionStable }: Pick<ReturnType<typeof buildScopeState>, "openKeptFile" | "returnToProgram" | "exportDocumentArchive" | "importDocumentArchive" | "exportMediaFile" | "saveNaturalFile" | "openNaturalFile" | "newDocument" | "saveDocument" | "renameDocument" | "trackDocumentTransfer" | "notifyDocumentTransfer" | "dispatch" | "agentBridge" | "session" | "focusedApp" | "focusedWindowInstancesRef" | "activeWindowIdRef" | "focusedSpawnedId" | "effectiveModeLayoutRef" | "uiKeybindingOverrides" | "activeUtilityByWindowIdRef" | "onAction" | "utilityGenerationFor" | "activeToolIdRef" | "toolGeneration" | "appLabelsOverlay" | "uiTerminology" | "uiLocale" | "showTransientNotice" | "clipboardFragmentRef" | "clipboardQueue" | "actionPaneExpandedByWindowIdRef" | "actionPaneStagedArgsByKeyRef" | "scope" | "openDocumentSessionsRef" | "localDocumentOwnerRegistry" | "panel" | "foldSpaceDirectoryRef" | "browserActorUiByRuntimeKeyRef" | "browserActorUiVersion" | "onBrowserActorIntent" | "onActionStable"> & { readonly core: ShellCoreAfterThemeDriverSettings }) {
  useEffect(() => onByteFilesUnlistedV1((sentence) => core.showTransientNoticeRef.current(localizedLabelTextV1(sentence, core.uiLocaleRef.current), "warning", "shell.files-unlisted")), [core]);
  const [documentsView, setDocumentsView] = useState<Readonly<{ renaming: string | null }> | null>(null);
  const documentViews = documentViewRoutesV1({
    library: documentLibraryModeV1(core.localDataDir),
    folderList: () => setDocumentsView({ renaming: null }),
    folderRename: async () => {
      const documentId = await saveDocument();
      if (documentId !== null) setDocumentsView({ renaming: documentId });
    },
    libraryList: () => core.documents.documentLibraryViewV1.show(),
    libraryRename: () => {
      const shown = core.documents.documentLibraryViewV1.snapshot().activeId;
      if (shown === null) core.documents.documentLibraryViewV1.show();
      else core.documents.documentLibraryViewV1.rename(shown);
    },
  });
  const showDocuments = (): void => documentViews.show();
  const renameCurrentDocument = async (): Promise<void> => documentViews.rename();
  const whenTransfersEnd = (ended: () => void) => whenTransfersEndV1(core.documentTransfersRef, core.taskManagerListenersRef, ended);
  const transfer = { openKeptFile, returnToProgram, exportDocumentArchive, importDocumentArchive, exportMediaFile, saveNaturalFile, openNaturalFile, newDocument, saveDocument, showDocuments, renameCurrentDocument, trackDocumentTransfer, notifyDocumentTransfer, whenTransfersEnd };
  const documentTransferRef = useRef(transfer);
  documentTransferRef.current = transfer;
  core.documentTransferRef = documentTransferRef;
  const placeDroppedFilesRef = useRef<NaturalFilePlacementV1>(() => undefined);
  const directoryScans = useRef(new Map<string, AbortController>());
  useEffect(() => lostGesturesV1.subscribe((notice) => notifyDocumentTransfer(notice, "", notice === "stroke-interrupted" ? "info" : notice === "stroke-lost" ? "error" : "warning")), [notifyDocumentTransfer]);
  placeDroppedFilesRef.current = (files, target, client, tree) => {
    const found = droppedWindowV1(core.scope.rootRef.current, target, activeWindowIdRef.current);
    const surface = found?.under === false ? found.element.querySelector("[data-drawing-surface]") : (target as Partial<Element> | null)?.closest?.("[data-drawing-surface]");
    if (!found || !found.element.id) return undefined;
    const windowId = found.element.id;
    const resolveOwner = () => {
      const primary = core.sessionRef.current;
      if (!primary || !core.scope.rootRef.current?.contains(found.element) || found.element.id !== windowId) return null;
      return liveChromeTargetV1({
        hostMode: core.hostMode, session: primary, panel: parsePanelState(primary.viewState), loadedPlugins: core.loadedPluginsRef.current,
        activeWindowIdRef, spawnedIdsRef: core.spawnedIdsRef, contributorInstancesRef: core.contributorInstancesRef, sealed: core.sealedInstancesRef.current,
        action: { controllerId: primary.app.controllerId, action: "paste", args: { windowId } },
      });
    };
    const tellTargetUnavailable = () => showTransientNotice(droppedOpeningTextV1("target-unavailable", "", uiLocale), "warning", droppedOpeningCodeV1("target-unavailable"));
    const owner = resolveOwner();
    if (!owner) {
      tellTargetUnavailable();
      return Promise.resolve();
    }
    const { app } = owner;
    const scanOwner = JSON.stringify([owner.pluginId, app.id, owner.instanceId]);
    const scans = directoryScans.current;
    scans.get(scanOwner)?.abort();
    const current = retainedDropOwnerV1(() => {
      const live = resolveOwner();
      return live?.pluginId === owner.pluginId && live.instanceId === owner.instanceId && live.app.id === app.id;
    }, tellTargetUnavailable);
    const importDroppedFiles = (files: readonly File[], tree?: NaturalFileTreeV1) => {
      const ports: Parameters<typeof importDroppedFilesV1>[3] = { open: async (file) => { if (current()) await documentTransferRef.current.openNaturalFile(file); }, dispatch: async (action) => { if (current()) await onAction(action); }, refuse: (name, maximumBytes) => documentTransferRef.current.notifyDocumentTransfer("import-size-limit", name, "error", { maximumBytes }), report: (report) => {
        const text = droppedSetNoticeTextV1(report, uiLocale);
        if (text !== undefined) showTransientNotice(text, "warning", "file-drop.skipped");
      } };
      if (tree === undefined || !takesDroppedSetV1(app)) return importDroppedFilesV1(app, windowId, files, ports);
      const label = files[0]?.name ?? localizedLabelTextV1({ en: "Dropped folder", de: "Abgelegter Ordner" }, uiLocale);
      const transfers = documentTransferRef.current;
      const retired = new AbortController();
      scans.set(scanOwner, retired);
      const task = transfers.trackDocumentTransfer(label, owner.pluginId);
      const signal = AbortSignal.any([task.signal, retired.signal]);
      const failed = () => transfers.notifyDocumentTransfer("import-failed", label, "error");
      const discover = async () => {
        try {
          return await trackFileIntakeV1(documentTransferRef, { title: label, signal, cancel: task.cancel, phase: "discovering" }, report => tree({
            signal, progress: count => {
              if (!current()) { retired.abort(); return; }
              task.progress(count, null);
              report(count, null);
            },
          }));
        } catch (error) {
          if (!current() || retired.signal.aborted || (error instanceof Error && error.name === "AbortError" && !task.signal.aborted)) return;
          if (task.signal.aborted) transfers.notifyDocumentTransfer("import-cancelled", label, "info");
          else {
            failed();
            console.warn("[os-shell] dropped folder reading failed", error);
          }
        } finally {
          if (scans.get(scanOwner) === retired) scans.delete(scanOwner);
          task.finish();
        }
      };
      return discover().then(inside => {
        if (inside && current() && !signal.aborted) return importDroppedFilesV1(app, windowId, inside, ports) ?? failed();
      });
    };
    const ports = mediaClipboardPortsV1(app);
    if (!surface || ports.length === 0 || files.length === 0) return importDroppedFiles(files, tree);
    const point = found?.under === false ? undefined : surfacePointV1(surface, client.x, client.y);
    return (async () => {
      const routed = await routeMediaFilesV1(ports, files);
      if (!current()) return;
      for (const { file, maximumBytes } of routed.refused) showTransientNotice(documentTransferNoticeTextV1("import-size-limit", file.name, uiLocale, maximumBytes), "warning", MEDIA_SIZE_REFUSED_CODE_V1);
      for (const group of routed.groups.filter((entry) => entry.port.maximumCount !== undefined)) {
        if (!current()) return;
        await onAction({ controllerId: app.controllerId, action: "paste", args: { windowId, [SYSTEM_MEDIA_ARG]: offerPastedMediaV1(group.files), ...(point === undefined ? {} : { [SYSTEM_MEDIA_PLACE_ARG]: point }) } });
      }
      const single = routed.groups.filter((entry) => entry.port.maximumCount === undefined).flatMap((entry) => entry.files);
      const steps = await planDroppedFilesV1(single, point, droppedSizeV1, ports.some((port) => port.mimeTypes.includes(SVG_MEDIA_TYPE_V1)) && !ports.some((port) => naturalFileActionV1(app, port.action) !== null), commandWireMarkupBytesV1(session?.pluginId ?? ""));
      if ((steps.length > 0 || routed.unrouted.length > 0) && !current()) return;
      if (steps.length > 1) showTransientNotice(mediaClipboardNoticeTextV1("drop-steps", uiLocale), "warning", mediaClipboardNoticeCodeV1("drop-steps"));
      for (const step of steps) {
        if (!current()) return;
        if (step.kind === "paste") {
          const [first, ...more] = step.texts;
          await onAction({ controllerId: app.controllerId, action: "paste", args: { windowId, fragment: externalTextFragment(first!, more), ...(step.position === undefined ? {} : { position: step.position, anchor: step.anchor }) } });
        } else await onAction({ controllerId: app.controllerId, action: "paste", args: { windowId, [SYSTEM_MEDIA_ARG]: offerPastedMediaV1([step.file]), ...(step.args === undefined ? {} : { [SYSTEM_MEDIA_PLACE_ARG]: step.args }) } });
      }
      for (const file of routed.unrouted) {
        if (!current()) return;
        await (importDroppedFiles([file]) ?? documentTransferRef.current.openNaturalFile(file));
      }
    })();
  };
  const droppedDocumentSignals = (): DroppedDocumentSignalsV1 => {
    const focused = core.sessionRef.current;
    const opening = documentOpeningV1.get();
    const switches = core.documents.documentSwitchesV1;
    const choice = switches.choiceMark();
    const activeSwitch = switches.current();
    return {
      opening: opening?.kind ?? null,
      openingId: opening?.documentId ?? null,
      ...(activeSwitch ? {openingSignal: activeSwitch.signal} : {}),
      ...core.browserOpeningRef.current,
      loading: focused !== null && core.documentLoadGateRef.current.loading(focused.pluginId, focused.instanceId),
      choice: choice.made + Number(choice.running),
    };
  };
  const holdDroppedRef = useRef<NaturalFileHoldV1>(() => undefined);
  holdDroppedRef.current = (files, client, signal) => {
    const initial = droppedDocumentSignals();
    const owned = droppedOpeningOwnerV1(initial);
    const names = files.map(file => file.name).join(", ");
    const tell = (notice: "waiting" | "not-opened") => showTransientNotice(droppedOpeningTextV1(notice, names, uiLocale), notice === "waiting" ? "info" : "warning", droppedOpeningCodeV1(notice));
    const current = () => {
      if (signal.aborted) return false;
      if (owned(droppedDocumentSignals())) return true;
      tell("not-opened");
      return false;
    };
    if (!droppedFilesHeldV1(initial)) return {current};
    const wait = holdDroppedFilesV1(droppedDocumentSignals, () => tell("waiting"), () => new Promise(resolve => setTimeout(resolve, DROP_OPENING_POLL_MS_V1)),
      next => !signal.aborted && owned(next),
    ).then(outcome => {
      if (signal.aborted) return null;
      if (outcome !== "not-opened") return document.elementFromPoint?.(client.x, client.y) ?? document.body;
      tell("not-opened");
      return null;
    });
    return {current, wait};
  };
  useEffect(() => installNaturalFileDropV1(window, (file) => documentTransferRef.current.openNaturalFile(file),
    (files, target, client, tree) => placeDroppedFilesRef.current(files, target, client, tree),
    (files, client, signal) => holdDroppedRef.current(files, client, signal),
    (deliver) => core.documents.openingStateV1.keep(DROPPED_FILES_CHOICE_V1, deliver),
    (target) => shellOwnsInputV1(core.scope.rootRef.current, target)), [core.scope.rootRef, core.documents.openingStateV1]);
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

  const { focusedModeId, focusedProgram } = core;
  const { held, enqueue: chainKeyDispatch } = core.keyboard;
  const afterGestureLanes = useCallback(<T,>(run: () => Promise<T>): Promise<T> => core.inputBarrier.until(runAfterGestureLanesV1(core.scope.rootRef, run)), [core.inputBarrier, core.scope.rootRef]);
  const entrySteps = useMemo(createEntryStepsV1, [focusedProgram?.pluginId, focusedProgram?.instanceId, focusedApp?.id]);
  const spaceTap = useMemo(createGestureTapV1, [scope.rootRef, session?.instanceId, focusedProgram?.instanceId, focusedApp?.id, focusedModeId]);
  useEffect(() => registerEscapeKeeperV1((event) => {
    if (!shellOwnsInputV1(core.scope.rootRef.current, event.target)) return false;
    const surfaceWindowId = drawingSurfaceWindowV1(event.target);
    const entryId = entryWindowV1(event.target);
    const mounted = modeLayoutStacksV1(effectiveModeLayoutRef.current).flatMap((stack) => [...stack.windowIds]);
    const owner = gestureInputWindowV1(mounted, editorTargetWindowId(event.target) ?? activeWindowIdRef.current, entryId, surfaceWindowId);
    return canvasKeepsEscapeV1({
      running: (!isEditableEventTarget(event.target) || entryId !== null) && windowGestureRunningV1(owner, core.scope.rootRef),
      surface: owner !== null && owner === surfaceWindowId,
      utility: owner !== null && owner === surfaceWindowId ? (activeUtilityByWindowIdRef.current[owner] ?? "") : "",
    });
  }), [core.scope.rootRef]);
  const bindingApp = focusedApp ?? session?.app;
  const bindings = useMemo(() => bindingApp?.keybindings.map(binding => ({ ...binding, keys: uiKeybindingOverrides[keybindingControlIdV1(binding.action.action, binding.action.args)] ?? binding.keys })) ?? [], [bindingApp, uiKeybindingOverrides]);
  const mountedWindows = useCallback((): readonly WindowScopeInstanceV1[] => {
    const instances = focusedWindowInstancesRef.current;
    return modeLayoutStacksV1(effectiveModeLayoutRef.current)
      .flatMap(stack => [...stack.windowIds])
      .map(id => ({ id, windowKindId: instances.find(instance => instance.id === id)?.windowKindId ?? id }));
  }, [effectiveModeLayoutRef, focusedWindowInstancesRef]);
  const matchShortcut = useMemo(() => {
    if (!session) return null;
    const keyApp = focusedApp ?? session.app;
    const pluginId = focusedProgram?.pluginId ?? session.pluginId;
    const activeModeId = focusedModeId || (!focusedApp && session.viewState.activeModeId) || keyApp.defaultModeId;
    const scopeKinds: readonly WindowScopeKindV1[] = keyApp.windowKinds.map(kind => ({ id: kind.id, actionIds: resolveWindowActions(keyApp, kind).map(action => action.id) }));
    const reserved = reservedShellChordsV1(SHELL_KEYBINDINGS, shellOverridesForAppV1(uiKeybindingOverrides, declaredAppFindV1(keyApp) !== null));
    const actionDefinition = (kindId: string, id: string) => {
      const kind = keyApp.windowKinds.find(entry => entry.id === kindId);
      return kind && resolveWindowActions(keyApp, kind).find(action => action.id === id);
    };
    return (event: globalThis.KeyboardEvent, focusedWindowId: string | null) => {
      const mounted = mountedWindows();
      const targetKindId = mounted.find(instance => instance.id === focusedWindowId)?.windowKindId;
      const utilities = keyApp.windowKinds.find(kind => kind.id === targetKindId)?.utilities ?? [];
      const shortcut = matchAppShortcutV1(bindings, event, reserved, toolShortcutBlockedByFocus(event) ? [] : utilities,
        ({ action }) => !!appFindV1(action.action, action.args) || !!actionDefinition(targetKindId ?? "", action.action)
          || !!withDeclaredCommandAddressV1<ShellInputActionV1>(action, { pluginId, app: keyApp, activeModeId }).commandAddress);
      return { mounted, scopeKinds, targetKindId, shortcut, actionDefinition };
    };
  }, [session, focusedApp, focusedProgram, focusedModeId, uiKeybindingOverrides, bindings, mountedWindows]);
  const captureShortcut = useMemo(() => {
    if (!session) return null;
    const program = focusedProgram ?? { pluginId: session.pluginId, appId: session.app.id, instanceId: session.instanceId, spawnedId: null };
    return (windowId: string | null) => captureShortcutDispatchV1(onActionStable, program, windowId, core.mountedWindowOwnersRef.current);
  }, [session, focusedProgram, onActionStable, core.mountedWindowOwnersRef]);
  const handleAppKeydown = useCallback(
    (event: globalThis.KeyboardEvent) => {
      if (event.defaultPrevented || event.isComposing || !session || !matchShortcut || !captureShortcut) return;
      const keyApp = focusedApp ?? session.app;
      const surfaceWindowId = drawingSurfaceWindowV1(event.target);
      const entryWindowId = entryWindowV1(event.target);
      const focusedWindowId = entryWindowId ?? surfaceWindowId ?? editorTargetWindowId(event.target) ?? activeWindowIdRef.current ?? null;
      const pluginId = focusedProgram?.pluginId ?? session.pluginId;
      const submit = captureShortcut(focusedWindowId);
      const activeModeId = focusedModeId || (!focusedApp && session.viewState.activeModeId) || keyApp.defaultModeId;
      if (answerFileKeyV1(event, naturalFileFormatV1(keyApp) !== null, {
        save: () => documentTransferRef.current.saveNaturalFile(),
        open: () => documentTransferRef.current.openNaturalFile(),
        saidSaved: () => showTransientNotice(localizedLabelTextV1(EVERYTHING_SAVED_LABEL_V1, uiLocale), "info", "file.already-saved"),
      })) return;
      const owner = { shell: scope.rootRef, pluginId, appId: keyApp.id, instanceId: focusedProgram?.instanceId ?? session.instanceId, windowId: focusedWindowId };
      const { mounted, scopeKinds, targetKindId, shortcut, actionDefinition } = matchShortcut(event, focusedWindowId);
      held.commitIfMoved(owner);
      if (held.open()) {
        if (event.key === "Escape") {
          event.preventDefault();
          held.cancel();
          return;
        }
        const merges = shortcut && shortcut.utilityId === null && targetKindId && actionDefinition(targetKindId, shortcut.binding.action.action)?.repeatMerges;
        if (!["Shift", "Control", "Alt", "Meta"].includes(event.key) && !merges) held.commit();
      }
      const gestureTargetId = gestureInputWindowV1(mounted.map((instance) => instance.id), focusedWindowId, entryWindowId, surfaceWindowId);
      const editable = isEditableEventTarget(event.target) && !cleanInterpreterFieldYieldsHistory(event);
      const entry = editable && gestureTargetId !== null && entryWindowId === gestureTargetId;
      const running = windowGestureRunningV1(gestureTargetId, scope.rootRef);
      const cycle = cycleWindowV1(entry || gestureTargetId === surfaceWindowId ? gestureTargetId : null, scope.rootRef);
      if (entry && entryWindowId !== null && (!running || event.key === "Enter" || event.key === "Escape")) entrySteps.reset(entryWindowId);
      const gestureOverridesFocus = editable ? entry && (event.key === "Tab" ? (running || cycle) && !event.defaultPrevented : event.key === "Escape" && running) : running && (event.key === "Escape" || event.key === "Backspace" || event.key === "Delete");
      const shortcutUtilityId = shortcut?.utilityId ?? null;
      const addressedShortcut: ShellInputActionV1 | undefined = shortcut?.utilityId === null
        ? withDeclaredCommandAddressV1(shortcut.binding.action, { pluginId, app: keyApp, activeModeId }) : undefined;
      const find = addressedShortcut && !addressedShortcut.commandAddress ? appFindV1(addressedShortcut.action, addressedShortcut.args) : null;
      const root = scope.rootRef.current;
      const findOwnsFocus = find !== null && "toolId" in find && focusedWindowId !== null && targetKindId === find.windowKindId
        && root !== null && windowFindOwnsTargetV1(root, focusedWindowId, find.inputIdPrefix, event.target, isEditableEventTarget(event.target));
      if (appShortcutBlockedByFocusV1(event) && !gestureOverridesFocus && !findOwnsFocus && shortcutUtilityId === null) return;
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
        surface: gestureTargetId !== null && gestureTargetId === surfaceWindowId,
        cycle,
        previous: entrySteps.previous(entryWindowId) && declares("gesturePrevious"),
      });
      if (decision.kind === "native") return;
      if (decision.kind !== "continue") {
        event.preventDefault();
        if (decision.kind === "swallow") return;
        const bound = gestureBinding?.action.action === decision.actionId ? gestureBinding.action : keyApp.keybindings.find((binding) => binding.action.action === decision.actionId)?.action ?? { controllerId: keyApp.controllerId, action: decision.actionId, args: undefined };
        const dispatchGestureKey = () => void afterGestureLanes(() => submit({ ...bound, args: { ...(typeof bound.args === "object" && bound.args !== null ? (bound.args as Record<string, unknown>) : {}), windowId: gestureTargetId } }));
        if (decision.kind === "tap") {
          if (!event.repeat && gestureTargetId && targetKindId) spaceTap.hold(gestureTargetId, targetKindId, dispatchGestureKey);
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
          const rowWindow = rowControlOriginWindowV1(event.target);
          if (rowWindow === undefined || !(event.target instanceof HTMLElement)) return;
          event.preventDefault();
          void captureShortcut(rowWindow)({ controllerId: keyApp.controllerId, action: FOCUS_ROW_CONTROL_ACTION_ID, args: { [FOCUS_ROW_CONTROL_ARG_ROW]: rowKey }, shortcutRow: event.target });
          return;
        }
      }
      if (event.key === "Escape") {
        const windowId = focusedWindowId;
        if (windowId && escapeLeavesUtilityV1(activeUtilityByWindowIdRef.current[windowId])) {
          event.preventDefault();
          void submit({ controllerId: keyApp.controllerId, action: SET_ACTIVE_UTILITY_ACTION_ID, args: { windowId, utilityId: "", expectedGeneration: utilityGenerationFor(windowId) } });
          return;
        }
        if (activeToolIdRef.current) {
          event.preventDefault();
          void submit({ controllerId: keyApp.controllerId, action: SET_ACTIVE_TOOL_ACTION_ID, args: { toolId: "", expectedGeneration: toolGeneration() } });
          return;
        }
      }
      const shortcutToolId = resolveToolShortcutIdV1(resolveModeTools(keyApp, activeModeId).map((tool) => ({ ...tool, keys: uiKeybindingOverrides[`${SET_ACTIVE_TOOL_ACTION_ID}:toolId=${tool.id}`] ?? tool.keys })), event, toolShortcutBlockedByFocus(event));
      if (shortcutToolId !== null) {
        event.preventDefault();
        void submit({ controllerId: keyApp.controllerId, action: SET_ACTIVE_TOOL_ACTION_ID, args: { toolId: shortcutToolId, expectedGeneration: toolGeneration() } });
        return;
      }
      if (shortcutUtilityId !== null) {
        const choice = resolveUtilityChordV1(keyApp.windowKinds, mounted, focusedWindowId, shortcutUtilityId, id => activeUtilityByWindowIdRef.current[id] === shortcutUtilityId);
        if (choice.kind !== "unowned") {
          event.preventDefault();
          if (choice.kind === "keep") return;
          const { windowId } = choice;
          const expectedGeneration = utilityGenerationFor(windowId);
          const mark = noteAuthorUtilityIntentV1(activeWindowIdRef, windowId);
          void chainKeyDispatch(() => runAfterGestureLanesV1(core.scope.rootRef, () => submit({ controllerId: keyApp.controllerId, action: SET_ACTIVE_UTILITY_ACTION_ID, args: { windowId, utilityId: shortcutUtilityId, select: true, expectedGeneration, [UTILITY_CHOICE_MARK_V1]: mark } }), true));
          return;
        }
      }
      if (shortcut && addressedShortcut) {
        const { binding, chord } = shortcut;
        if (event.repeat && actsOncePerPressV1(binding.action.action, [...(keyApp.commands ?? []), ...(keyApp.modes.find((mode) => mode.id === activeModeId)?.commands ?? [])])) {
          event.preventDefault();
          return;
        }
        if (find) {
          event.preventDefault();
          void chainKeyDispatch(() => runAfterGestureLanesV1(core.scope.rootRef, () => submit(addressedShortcut)));
          return;
        }
        const addressed = addressedShortcut;
        const { commandAddress } = addressed;
        const route = routeAppKeybindingV1({ kinds: scopeKinds, mounted, focusedWindowId, actionId: binding.action.action, editableFocused: appShortcutBlockedByFocusV1(event), isCommand: commandAddress !== undefined });
        if (route.kind === "suppressed") return;
        if (route.kind === "command") {
          if (!commandAddress || !("app" in commandAddress.owner) || commandAddress.owner.app.pluginId !== pluginId || commandAddress.owner.app.appId !== keyApp.id || !["copy", "cut", "paste"].includes(commandAddress.commandId)) { event.preventDefault(); void chainKeyDispatch(() => runAfterGestureLanesV1(core.scope.rootRef, () => submit(addressed))); return; }
          const windowId = focusedWindowId;
          const args = { ...(typeof binding.action.args === "object" && binding.action.args !== null ? binding.action.args : {}), ...(windowId ? { windowId } : {}) };
          if (binding.action.action === "paste") {
            claimKeyboardEvent(event);
            const origin = core.captureDialogOrigin(session);
            const readPaste = captureSystemMediaPaste(document, true);
            void chainKeyDispatch(() => runAfterGestureLanesV1(core.scope.rootRef, async () => {
              const captured = await readPaste();
              if (captured.needsSourceChoice && !core.isCurrentDialogOrigin(origin)) return;
              const pasted = systemPasteArgsV1(mediaClipboardPortsV1(keyApp), captured);
              try {
                return await submit({ ...addressed, args: { ...args, ...pasted } });
              } finally {
                takePastedMediaV1(pasted[SYSTEM_MEDIA_ARG]);
              }
            }));
          } else {
            event.preventDefault();
            void chainKeyDispatch(() => runAfterGestureLanesV1(core.scope.rootRef, () => submit({ ...addressed, args })));
          }
          return;
        }
        const target = route.target;
        if (binding.action.action === "paste") claimKeyboardEvent(event);
        else event.preventDefault();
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
        const start = toolRunStartArgsV1({
          actionId: binding.action.action, args: binding.action.args,
          tools: resolveModeTools(keyApp, activeModeId), activeToolId: activeToolIdRef.current,
          utilities: keyApp.utilities ?? [], allowed: keyApp.windowKinds.find(kind => kind.id === targetKindId)?.utilities ?? [],
          activeUtilityId: activeUtilityByWindowIdRef.current[targetWindowId],
        });
        if (start) {
          void chainKeyDispatch(() => runAfterGestureLanesV1(core.scope.rootRef, () => submit({ ...binding.action, args: { ...start, windowId: targetWindowId } })));
          return;
        }
        if (definition.repeatMerges) {
          const args = { ...(typeof binding.action.args === "object" && binding.action.args !== null ? (binding.action.args as Record<string, unknown>) : {}), windowId: targetWindowId };
          held.press(event.code, definition.id, (step) => runAfterGestureLanesV1(core.scope.rootRef, () => submit({ ...binding.action, args: { ...args, ...step } })), owner);
          return;
        }
        if (actionRequiresStagedForm(definition) && !keybindingInvokesWithArgs(definition, binding.action.args)) {
          const paste = workspacePasteKeybinding(definition.id, targetWindowId);
          if (paste) {
            const readPaste = captureSystemMediaPaste(document);
            void chainKeyDispatch(() => runAfterGestureLanesV1(core.scope.rootRef, async () => {
              const pasted = systemPasteArgsV1(mediaClipboardPortsV1(keyApp), await readPaste());
              return submit({ controllerId: keyApp.controllerId, ...paste, args: { ...paste.args, ...pasted } });
            }));
            return;
          }
          const expanded = actionPaneExpandedByWindowIdRef.current[targetWindowId] ?? null;
          const staged = actionPaneStagedArgsByKeyRef.current[actionStageKey(targetWindowId, definition.id)] ?? {};
          const intent = resolveKeybindingIntent(definition, expanded, staged);
          if (intent.kind === "execute") {
            submit({ controllerId: keyApp.controllerId, action: intent.actionId, args: { ...(typeof intent.args === "object" && intent.args !== null ? intent.args : {}), windowId: targetWindowId } });
          } else if (intent.kind === "open") {
            dispatch({ type: "SET_ACTION_PANE_FOLDED", windowId: targetWindowId, value: false });
            dispatch({ type: "SET_ACTION_PANE_EXPANDED", windowId: targetWindowId, value: intent.actionId });
          }
          return;
        }
        const dispatchKey = () => afterGestureLanes(() => submit({ ...binding.action, args: { ...(typeof binding.action.args === "object" && binding.action.args !== null ? (binding.action.args as Record<string, unknown>) : {}), windowId: targetWindowId } }));
        if (binding.action.action === "canvasEscape") void dispatchKey(); else chainKeyDispatch(dispatchKey);
        return;
      }
      const historyVerb = keyApp.role === "viewer" ? null : historyVerbForChordV1(event, uiKeybindingOverrides, keyboardEventMatchesChord);
      if (historyVerb !== null) {
        event.preventDefault();
        void chainKeyDispatch(() => runAfterReleaseV1(core.scope.rootRef, () => submit({ controllerId: keyApp.controllerId, action: historyVerb })));
      }
    },
    [captureShortcut, session, focusedApp, focusedProgram, focusedModeId, matchShortcut, held, chainKeyDispatch, afterGestureLanes, entrySteps, spaceTap, scope.rootRef, appLabelsOverlay, showTransientNotice, uiKeybindingOverrides, uiLocale, uiTerminology, utilityGenerationFor, toolGeneration],
  );
  useShellKeydown(scope.rootRef, handleAppKeydown);
  useEffect(() => {
    if (!session) return;
    const keyApp = focusedApp ?? session.app;
    const activeModeId = focusedModeId || (!focusedApp && session.viewState.activeModeId) || keyApp.defaultModeId;
    return core.documents.openingStateV1.answers({
      claim: (event) => {
        if (DOCUMENT_SWITCH_CONTRACT_V1.chromeShortcuts.some((id) => effectiveChordsV1(SHELL_KEYBINDINGS[id]!, id, uiKeybindingOverrides).some((chord) => keyboardEventMatchesChord(event, chord)))) return "chrome";
        const focused = entryWindowV1(event.target) ?? drawingSurfaceWindowV1(event.target) ?? editorTargetWindowId(event.target) ?? activeWindowIdRef.current ?? null;
        const shortcut = matchShortcut?.(event, focused).shortcut;
        const tool = resolveToolShortcutIdV1(resolveModeTools(keyApp, activeModeId).map((entry) => ({ ...entry, keys: uiKeybindingOverrides[`${SET_ACTIVE_TOOL_ACTION_ID}:toolId=${entry.id}`] ?? entry.keys })), event, toolShortcutBlockedByFocus(event));
        if (shortcut?.utilityId || tool !== null || (shortcut && heldForOpeningV1(keyApp, shortcut.binding.action.action))) return "choice";
        return shortcut || historyVerbForChordV1(event, uiKeybindingOverrides, keyboardEventMatchesChord) !== null ? "command" : null;
      },
      tell: () => showTransientNotice(documentSwitchTextV1(uiLocale, "stillOpening"), "info", "document.still-opening"),
    });
  }, [core.documents, session, focusedApp, focusedModeId, matchShortcut, uiKeybindingOverrides, uiLocale, showTransientNotice]);
  useEffect(() => {
    if (!session) return;
    const keyApp = focusedApp ?? session.app;
    if (!captureShortcut) return;
    return registerGestureCommandSourceV1((windowId) => {
      const windowKindId = mountedWindows().find(instance => instance.id === windowId)?.windowKindId;
      const kind = keyApp.windowKinds.find((entry) => entry.id === windowKindId);
      if (!kind) return [];
      const submit = captureShortcut(windowId);
      const actions = resolveWindowActions(keyApp, kind).map((action) => ({ id: action.id, label: resolveAppLabel(appLabelsOverlay, "action", action.id, resolveManifestLabel(action.label as LocalizedLabel | string, uiTerminology, uiLocale)) }));
      return gestureCommandsOfActionsV1({ keybindings: bindings, actions }).map((command) => {
        const bound = gestureCommandBindingV1(bindings, command)?.action ?? { controllerId: keyApp.controllerId, action: command.actionId };
        return { ...command, run: () => {
          const dispatch = () => afterGestureLanes(() => submit({ ...bound, args: { ...(typeof bound.args === "object" && bound.args !== null ? (bound.args as Record<string, unknown>) : {}), windowId } }));
          if (command.actionId === "canvasEscape") void dispatch(); else void chainKeyDispatch(dispatch);
        } };
      });
    }, core.scope.rootRef);
  }, [session, focusedApp, appLabelsOverlay, uiTerminology, uiLocale, captureShortcut, afterGestureLanes, chainKeyDispatch, core.scope.rootRef, bindings, mountedWindows]);
  useEffect(() => {
    const forget = spaceTap.cancel;
    const onKeyUp = (event: globalThis.KeyboardEvent) => {
      if (event.key !== " ") return;
      const windowId = entryWindowV1(event.target) ?? drawingSurfaceWindowV1(event.target) ?? editorTargetWindowId(event.target) ?? activeWindowIdRef.current ?? null;
      const kind = mountedWindows().find(instance => instance.id === windowId)?.windowKindId;
      if (spaceTap.release(!event.defaultPrevented && shellOwnsInputV1(scope.rootRef.current, event.target), windowId, kind)) event.preventDefault();
    };
    const release = (event: globalThis.KeyboardEvent) => held.release(event.code);
    const settle = () => void held.commit();
    document.addEventListener("keyup", onKeyUp);
    document.addEventListener("keyup", release);
    document.addEventListener("visibilitychange", forget);
    document.addEventListener("visibilitychange", settle);
    window.addEventListener("pointerdown", forget, true);
    window.addEventListener("pointerdown", settle, true);
    window.addEventListener("blur", forget);
    window.addEventListener("blur", settle);
    return () => {
      forget();
      settle();
      document.removeEventListener("keyup", release);
      document.removeEventListener("visibilitychange", forget);
      document.removeEventListener("visibilitychange", settle);
      window.removeEventListener("pointerdown", settle, true);
      window.removeEventListener("blur", settle);
      document.removeEventListener("keyup", onKeyUp);
      window.removeEventListener("pointerdown", forget, true);
      window.removeEventListener("blur", forget);
    };
  }, [held, spaceTap, mountedWindows, scope.rootRef, activeWindowIdRef]);

  /** 📌️ Reverse-lookup: `openDocumentSessionsRef` is keyed by exact runtime identity, never
   * the other way around (no `ActiveSession.documentId` field exists — see `📓️w3-a-report.md`'s
   * "Design decisions"). This tiny scan intentionally runs on every render because `openDocument`
   * fills the ref while retaining the same visible session identity. */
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
  const untitledName = localizedLabelTextV1(NEW_DOCUMENT_COMMAND_V1.untitled, uiLocale);
  const canKeepUnlisted = Boolean(core.localDataDir) && offersNewDocumentV1(focusedApp);
  const currentDocument = { id: currentDocumentId, name: currentDocumentNameV1(core.localCatalog.documents, currentDocumentId, untitledName, canKeepUnlisted) };
  return { documentsView, setDocumentsView, currentDocument, focusedBrowserActorPanels, revealAgentApproval, currentDocumentRuntimeKey, currentLocalDocumentOwner, currentBrowserActorUi };
}
