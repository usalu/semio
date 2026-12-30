/** 🔸️ The document transfer ref phase of useDocumentTransferAndTabs. */
import { browserOpeningV1, subscribeOpeningV1 } from "../../💽️browser-documents/🟦️.tsx";
import { isBrowserFolderPathV1 } from "../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";
import { resolveRuntimeKeyV1 } from "../../🗄️shell-uri-documents/🔑️runtime-key/🟦️.ts";
import { useCallback, useEffect, useMemo, useRef, useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { FOCUS_ROW_CONTROL_ACTION_ID, FOCUS_ROW_CONTROL_ARG_ROW, type LocalizedLabel, panelTabKindId, resolveModeTools, resolveProgramCommandAddressV1, resolveWindowActions, SET_ACTIVE_TOOL_ACTION_ID, SET_ACTIVE_UTILITY_ACTION_ID } from "@semio-tech/framework";
import { focusedRowKeyV1, isFocusRowControlKeyV1 } from "../../🎯️focus-row-control/🟦️.ts";
import { handleGripFocusKeyV1 } from "../../🎯️grip-focus/🟦️.ts";
import { KEYBINDING_UNOWNED_CODE, appClaimedShellChordsV1, effectiveChordsV1, focusClaimedFieldV1, hoveredWindowIdV1, historyVerbForChordV1, keybindingUnownedTextV1, modeLayoutStacksV1, reservedShellChordsV1, routeAppKeybindingV1, type WindowScopeInstanceV1, type WindowScopeKindV1 } from "../../⌨️window-scope/🟦️.ts";
import { SHELL_KEYBINDINGS, formatKeybindingShortcut, useShellKeydown } from "@semio-tech/ui-react";
import { localDocumentOwnerIdentityForSessionV1 } from "../../../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { actionStageKey } from "../../../🐚️Shell/🗃️state-shapes/🟦️.ts";
import { actionRequiresStagedForm } from "../../../🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🟦️.tsx";
import { controlOwnsKeyboardEvent, keyboardEventMatchesChord, resolveKeybindingIntent, keybindingInvokesWithArgs, resolveToolShortcutIdV1, toolShortcutBlockedByFocus } from "../../../🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import { resolveAppLabel, resolveManifestLabel } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { panelAnchorForGroup } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import type { BrowserActorPanelHostV1 } from "../../../🛠️ShellHelpers/🌳️tree-windows/🟦️.tsx";
import { uiIntentToActionDescriptor } from "../../../🗣️Interpreter/🎬️intent-descriptor/🟦️.ts";
import { captureSystemPaste, pasteCaptureV1, resolvePasteV1, workspacePasteKeybinding } from "../../../🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts";
import { FRAMEWORK_CHAT_PANEL_ID } from "../../../📌️ChromePanels/🆔️panel-ids/🟦️.ts";
import { focusAgentApprovalV1 } from "../../../🤖️AgentApprovals/🟦️.tsx";
import type { ShellCoreAfterThemeDriverSettings } from "../../🎨️theme-driver-settings/🟦️.tsx";
import type { buildScopeState } from "../🔶️scope/🟦️.tsx";
import { runAfterGestureLanesV1 } from "../../🎯️input-ledger/🟦️.ts";
import { createKeyChainV1 } from "../../⛓️key-chain/🟦️.ts";
import { EDIT_QUEUE_CONTRACT_V1, editQueueTextV1 } from "../../🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/📨️edit-queue/🟦️.ts";
import { installNaturalFileDropV1 } from "../../🛬️natural-file-drop/🟦️.ts";
import { unlessOpeningV1 } from "../../💽️browser-documents/🟦️.tsx";

const chainKeyDispatch = createKeyChainV1();


/** 🔹 Builds documentTransferRef, revealAgentApproval, revealedApprovalIdsRef, handleAppKeydown of useDocumentTransferAndTabs. */
export function useDocumentTransferRefState({ newDocument, exportDocumentArchive, importDocumentArchive, exportMediaFile, saveNaturalFile, openNaturalFile, trackDocumentTransfer, notifyDocumentTransfer, core, dispatch, agentBridge, session, focusedApp, focusedWindowInstancesRef, activeWindowIdRef, focusedSpawnedId, effectiveModeLayoutRef, uiKeybindingOverrides, activeUtilityByWindowIdRef, onAction, utilityGenerationFor, activeToolIdRef, toolGeneration, appLabelsOverlay, uiTerminology, uiLocale, showTransientNotice, clipboardFragmentRef, clipboardQueue, actionPaneExpandedByWindowIdRef, actionPaneStagedArgsByKeyRef, scope, openDocumentSessionsRef, localDocumentOwnerRegistry, panel, foldSpaceDirectoryRef, browserActorUiByRuntimeKeyRef, browserActorUiVersion, onBrowserActorIntent, onActionStable }: Pick<ReturnType<typeof buildScopeState>, "newDocument" | "exportDocumentArchive" | "importDocumentArchive" | "exportMediaFile" | "saveNaturalFile" | "openNaturalFile" | "trackDocumentTransfer" | "notifyDocumentTransfer" | "dispatch" | "agentBridge" | "session" | "focusedApp" | "focusedWindowInstancesRef" | "activeWindowIdRef" | "focusedSpawnedId" | "effectiveModeLayoutRef" | "uiKeybindingOverrides" | "activeUtilityByWindowIdRef" | "onAction" | "utilityGenerationFor" | "activeToolIdRef" | "toolGeneration" | "appLabelsOverlay" | "uiTerminology" | "uiLocale" | "showTransientNotice" | "clipboardFragmentRef" | "clipboardQueue" | "actionPaneExpandedByWindowIdRef" | "actionPaneStagedArgsByKeyRef" | "scope" | "openDocumentSessionsRef" | "localDocumentOwnerRegistry" | "panel" | "foldSpaceDirectoryRef" | "browserActorUiByRuntimeKeyRef" | "browserActorUiVersion" | "onBrowserActorIntent" | "onActionStable"> & { readonly core: ShellCoreAfterThemeDriverSettings }) {
  const documentTransferRef = useRef({ newDocument, exportDocumentArchive, importDocumentArchive, exportMediaFile, saveNaturalFile, openNaturalFile, trackDocumentTransfer, notifyDocumentTransfer });
  core.documentTransferRef = documentTransferRef;
  documentTransferRef.current = { newDocument, exportDocumentArchive: unlessOpeningV1(core, exportDocumentArchive), importDocumentArchive, exportMediaFile: unlessOpeningV1(core, exportMediaFile), saveNaturalFile: unlessOpeningV1(core, saveNaturalFile), openNaturalFile, trackDocumentTransfer, notifyDocumentTransfer };
  useEffect(() => installNaturalFileDropV1(window, (file) => documentTransferRef.current.openNaturalFile(file)), []);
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

  const handleAppKeydown = useCallback(
    (event: globalThis.KeyboardEvent) => {
      if (event.defaultPrevented || !session) return;
      const keyApp = focusedApp ?? session.app;
      const claimedChords = appClaimedShellChordsV1(keyApp.keybindings, SHELL_KEYBINDINGS, uiKeybindingOverrides);
      const claimedChord = [...claimedChords.keys()].find((chord) => keyboardEventMatchesChord(event, chord));
      if (claimedChord === undefined && controlOwnsKeyboardEvent(event)) return;
      const instances = focusedWindowInstancesRef.current;
      const focusedWindowId = activeWindowIdRef.current ?? (focusedSpawnedId !== null ? (instances[0]?.id ?? null) : (session.viewState.windowId ?? session.viewState.activeWindowKindId ?? null));
      const mounted: readonly WindowScopeInstanceV1[] = modeLayoutStacksV1(effectiveModeLayoutRef.current)
        .flatMap((stack) => [...stack.windowIds])
        .map((id) => ({ id, windowKindId: instances.find((instance) => instance.id === id)?.windowKindId ?? id }));
      const scopeKinds: readonly WindowScopeKindV1[] = keyApp.windowKinds.map((kind) => ({ id: kind.id, actionIds: resolveWindowActions(keyApp, kind).map((action) => action.id) }));
      const reservedChords = reservedShellChordsV1(SHELL_KEYBINDINGS, uiKeybindingOverrides, claimedChords);
      const actionDefinition = (windowKindId: string, actionId: string) => {
        const kind = keyApp.windowKinds.find((entry) => entry.id === windowKindId);
        return kind ? resolveWindowActions(keyApp, kind).find((action) => action.id === actionId) : undefined;
      };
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
      const shortcutToolId = resolveToolShortcutIdV1(resolveModeTools(keyApp, session.viewState.activeModeId ?? keyApp.defaultModeId), event, toolShortcutBlockedByFocus(event));
      if (shortcutToolId !== null) {
        event.preventDefault();
        void onAction({ controllerId: keyApp.controllerId, action: SET_ACTIVE_TOOL_ACTION_ID, args: { toolId: shortcutToolId, expectedGeneration: toolGeneration() } });
        return;
      }
      const tellCatchingUp = () => {
        const waiting = chainKeyDispatch.waiting();
        if (waiting === EDIT_QUEUE_CONTRACT_V1.catchingUpFrom) showTransientNotice(editQueueTextV1("catchingUp", waiting, uiLocale), "info", "input.catching-up");
      };
      const submitPaste = (windowId: string | null | undefined, dispatchPaste: (pasted: Readonly<{ systemText?: string; fragment?: unknown }>) => unknown) => {
        const capture = pasteCaptureV1();
        const readPaste = captureSystemPaste(document, capture);
        const textEditing = controlOwnsKeyboardEvent(event);
        void chainKeyDispatch(() => runAfterGestureLanesV1(async () => {
          const systemText = await readPaste();
          const { taken, ...pasted } = resolvePasteV1(windowId, capture, clipboardFragmentRef.current, systemText, textEditing);
          if (taken) return;
          return dispatchPaste(pasted);
        }));
      };
      for (const binding of keyApp.keybindings) {
        if (binding.action.action === SET_ACTIVE_TOOL_ACTION_ID) continue;
        for (const chord of effectiveChordsV1(binding.keys, binding.action.action, uiKeybindingOverrides)) {
          if (!keyboardEventMatchesChord(event, chord)) continue;
          if (reservedChords.has(chord)) continue;
          const commandAddress = resolveProgramCommandAddressV1({ pluginId: session.pluginId, app: keyApp, activeModeId: session.viewState.activeModeId ?? keyApp.defaultModeId }, binding.action.action);
          const route = routeAppKeybindingV1({ kinds: scopeKinds, mounted, focusedWindowId, hoveredWindowId: hoveredWindowIdV1(scope.rootRef.current), actionId: binding.action.action, editableFocused: claimedChord === undefined && controlOwnsKeyboardEvent(event), isCommand: commandAddress !== null });
          if (route.kind === "suppressed") return;
          if (route.kind === "command") {
            if (!commandAddress || commandAddress.owner === "os" || !("app" in commandAddress.owner) || commandAddress.owner.app.pluginId !== session.pluginId || commandAddress.owner.app.appId !== keyApp.id || !["copy", "cut", "paste"].includes(commandAddress.commandId)) { event.preventDefault(); void chainKeyDispatch(() => runAfterGestureLanesV1(() => onAction({ ...binding.action }))); return; }
            const windowId = focusedWindowId ?? activeWindowIdRef.current;
            const args = { ...(typeof binding.action.args === "object" && binding.action.args !== null ? binding.action.args : {}), ...(windowId ? { windowId } : {}) };
            if (binding.action.action === "paste") {
              submitPaste(windowId, (pasted) => onAction({ ...binding.action, args: { ...args, ...pasted } }));
            } else {
              event.preventDefault();
              void chainKeyDispatch(() => runAfterGestureLanesV1(() => onAction({ ...binding.action, args })), event.repeat ? `${binding.action.action}|${windowId ?? ""}` : undefined);
              tellCatchingUp();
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
          if (actionRequiresStagedForm(definition) && !keybindingInvokesWithArgs(definition, binding.action.args)) {
            const paste = workspacePasteKeybinding(definition.id, targetWindowId);
            if (paste) {
              submitPaste(targetWindowId, (pasted) => onAction({ controllerId: keyApp.controllerId, ...paste, args: { ...paste.args, ...pasted } }));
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
          if (binding.action.action === "paste") {
            submitPaste(targetWindowId, (pasted) => onAction({ ...binding.action, args: { ...(typeof binding.action.args === "object" && binding.action.args !== null ? (binding.action.args as Record<string, unknown>) : {}), windowId: targetWindowId, ...pasted } }));
            return;
          }
          const dispatchKey = () => runAfterGestureLanesV1(() => onAction({ ...binding.action, args: { ...(typeof binding.action.args === "object" && binding.action.args !== null ? (binding.action.args as Record<string, unknown>) : {}), windowId: targetWindowId } }));
          if (binding.action.action === "canvasEscape") void dispatchKey(); else void chainKeyDispatch(dispatchKey, event.repeat ? `${binding.action.action}|${targetWindowId}` : undefined);
          if (claimedChords.get(chord) === "ui.find.toggle") focusClaimedFieldV1(scope.rootRef.current, binding.action.action, (next) => void requestAnimationFrame(next));
          tellCatchingUp();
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
  useShellKeydown(scope.rootRef, handleAppKeydown, [handleAppKeydown]);

  /** 📌️ Reverse-lookup: `openDocumentSessionsRef` is keyed by exact runtime identity, never
   * the other way around (no `ActiveSession.documentId` field exists — see `📓️w3-a-report.md`'s
   * "Design decisions"). This tiny scan intentionally runs on every render because `openDocument`
   * fills the ref while retaining the same visible session identity. */
  const focusedProgram = core.focusedProgram;
  const currentDocumentRuntimeKey = focusedProgram ? resolveRuntimeKeyV1(openDocumentSessionsRef.current, focusedProgram) : null;
  const currentDocumentEntry = currentDocumentRuntimeKey === null ? undefined : openDocumentSessionsRef.current.get(currentDocumentRuntimeKey);
  const currentLocalDocumentOwnerIdentity = !focusedProgram
    ? null
    : localDocumentOwnerIdentityForSessionV1(
      { pluginId: focusedProgram.pluginId, appId: focusedProgram.appId, sessionInstanceId: focusedProgram.instanceId },
      currentDocumentRuntimeKey !== null && currentDocumentEntry !== undefined ? { runtimeKey: currentDocumentRuntimeKey, clientInstanceId: currentDocumentEntry.clientInstanceId }
        : focusedSpawnedId !== null ? { runtimeKey: `spawned:${focusedSpawnedId}`, clientInstanceId: focusedSpawnedId } : undefined,
    );
  const currentLocalDocumentOwner = currentLocalDocumentOwnerIdentity === null ? null : localDocumentOwnerRegistry.acquire(currentLocalDocumentOwnerIdentity);
  const browserOpening = useSyncExternalStore(subscribeOpeningV1, browserOpeningV1, () => null);
  useEffect(() => {
    const owner = currentLocalDocumentOwner;
    const entry = currentDocumentEntry;
    if (browserOpening !== null || !owner || !entry || !entry.persistenceBindings.some((binding) => binding.kind === "folder" && typeof binding.path === "string" && isBrowserFolderPathV1(binding.path))) return;
    let active = true;
    void entry.ready.then(() => { if (active) localDocumentOwnerRegistry.setRecoveryDocumentId(owner, entry.documentId); }).catch(() => {});
    return () => { active = false; localDocumentOwnerRegistry.setRecoveryDocumentId(owner, null); };
  }, [browserOpening, currentLocalDocumentOwner, currentDocumentEntry, localDocumentOwnerRegistry]);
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
  return { focusedBrowserActorPanels, revealAgentApproval, currentDocumentRuntimeKey, currentLocalDocumentOwner, currentBrowserActorUi };
}
