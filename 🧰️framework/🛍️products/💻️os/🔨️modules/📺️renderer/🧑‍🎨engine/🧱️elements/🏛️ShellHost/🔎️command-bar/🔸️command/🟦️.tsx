/** 🔸️ The command phase of useCommandBar. */
import { useCallback, useEffect, useMemo } from "../../../⚛️react-port/🟦️.ts";
import { withMountedScenePagingV1 } from "../../../🔌️PluginRuntime/🚚️scene-paging/🟦️.ts";
import { SemioFaultError, SURFACE_FAULT_CODES, type CommandAddress, type CommandInvocation, type LocalizedLabel, resolveModeTools, resolveUiDirtyScope } from "@semio-tech/framework";
import { SHELL_HUB_ROUTE } from "../../🔀️surface-switch/🟦️.ts";
import { isShellMediaExportV1, performShellOwnedTransferV1 } from "../../📨️program-invocation/🟦️.ts";
import { programHistoryKeyV1, programHistoryProjectionV1, programTimeTravelActiveV1 } from "../../🪟️spawned-program/🟦️.ts";
import { toggleDocumentFullscreen, useShellKeydown } from "@semio-tech/ui-react";
import { FRAMEWORK_CATEGORY_COMMAND_ID, EMPTY_SHELL_HISTORY_PROJECTION_V1 } from "../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import { buildCommandCategoryTabs, buildToolTabs, commandAddressKey, commandKeybindingChords, commandOwnerPluginId, detectCommandPlatform, dispatchOsCommand, isOsCommandAddress, SHOW_SOURCE_COMMAND_ID } from "../../../🛠️ShellHelpers/🎛️command-registry/🟦️.tsx";
import sourceOffer from "../../../🛠️ShellHelpers/📇️source-offer/🔣️.json" with { type: "json" };
import { OPEN_HUB_COMMAND_ID, OPEN_TASK_MANAGER_COMMAND_ID, resolveManifestLabel, shellLabel, viewerReadOnlyNoticeText } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { controlOwnsKeyboardEvent, keyboardEventMatchesChord, resolveKeybindingIntent } from "../../../🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import { saveCommandUnavailableReasonV1 } from "../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { NEW_DOCUMENT_COMMAND_V1 } from "../../🆕️new-document/🟦️.ts";
import { commitFocusedFieldV1, LOCAL_DOCUMENT_COMMANDS_V1 } from "../../🗂️local-documents/🟦️.ts";
import { commandRoutesThroughInputFunnelV1, SET_ACTIVE_EXAMPLE_ACTION_ID } from "../../../🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts";
import { beginDirectCommandReceiptV1 } from "./🧾️receipt/🟦️.ts";
import type { ShellInputActionV1 } from "../../🎯️input-ledger/🟦️.ts";
import { manifestLabelTextV1 } from "../../../🛠️ShellHelpers/🔩️plumbing/🆔️action-ids/🟦️.ts";
import { appFaultNoticeV1, historyFaultNoticeV1, historySilentRefusalOfFaultV1 } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { FRAMEWORK_TASK_MANAGER_PANEL_ID } from "../../../📌️ChromePanels/🆔️panel-ids/🟦️.ts";
import type { useScopeState } from "../🔶️scope/🟦️.tsx";

/** 🔹 Builds onCommand, handleCommandKeydown, commandCategoryTabs, resolvedModeTools of useCommandBar. */
export function useCommandState({ resolvedCommands, expandedCommandIdRef, dispatch, commandStagedArgsByCommandIdRef, startTutorialRef, toggleTutorialRecordingRef, scope, navigateHistory, commitUiPreference, dockLayoutStore, dockUiStateStore, locks, noteShellCommand, uiTerminology, session, tutorialRecordingRef, tutorialDrivenRef, tutorialRecorderRef, loadedPlugins, showTransientNotice, uiLocale, injectActiveUtility, captureDialogOrigin, isCurrentDialogOrigin, directBrowserActorForSession, dispatchDirectBrowserActorCommand, captureEffectOwner, isCurrentEffectOwner, applyHistoryPatch, applyLeftoverInteractionView, applyHostEffects, isViewerReadOnlyFault, isMutationRejectedFault, showMutationRejectedNotice, historyStore, resolveSyncTargetSession, resolvedTargetViewState, documentTransferRef, uiTerminologyRef, replayShellOwnedCommandRef, mobile, commandCategoryList, focusedApp, focusedModeId, toolMeasuresByToolIdRef, onActionStable }: Pick<ReturnType<typeof useScopeState>, "resolvedCommands" | "expandedCommandIdRef" | "dispatch" | "commandStagedArgsByCommandIdRef" | "startTutorialRef" | "toggleTutorialRecordingRef" | "scope" | "navigateHistory" | "commitUiPreference" | "dockLayoutStore" | "dockUiStateStore" | "locks" | "noteShellCommand" | "uiTerminology" | "session" | "tutorialRecordingRef" | "tutorialDrivenRef" | "tutorialRecorderRef" | "loadedPlugins" | "showTransientNotice" | "uiLocale" | "injectActiveUtility" | "captureDialogOrigin" | "isCurrentDialogOrigin" | "directBrowserActorForSession" | "dispatchDirectBrowserActorCommand" | "captureEffectOwner" | "isCurrentEffectOwner" | "applyHistoryPatch" | "applyLeftoverInteractionView" | "applyHostEffects" | "isViewerReadOnlyFault" | "isMutationRejectedFault" | "showMutationRejectedNotice" | "historyStore" | "resolveSyncTargetSession" | "resolvedTargetViewState" | "documentTransferRef" | "uiTerminologyRef" | "replayShellOwnedCommandRef" | "mobile" | "commandCategoryList" | "focusedApp" | "focusedModeId" | "toolMeasuresByToolIdRef" | "onActionStable">) {
  useEffect(() => {
    const valid = new Set(resolvedCommands.map((entry) => commandAddressKey(entry.address)));
    if (expandedCommandIdRef.current && !valid.has(expandedCommandIdRef.current)) dispatch({ type: "SET_COMMAND_EXPANDED", value: null });
    for (const commandKey of Object.keys(commandStagedArgsByCommandIdRef.current)) {
      if (!valid.has(commandKey)) dispatch({ type: "RESET_COMMAND_ARGS", commandId: commandKey });
    }
  }, [resolvedCommands]);

  /**
   * 🎛️ Dispatches a resolved command: os-scope commands are handled locally (no program round trip);
   * plugin/app/mode-scope commands route through the active session's program `handleCommand`, mirroring
   * `onAction`'s tail. Plugin commands are only resolvable/dispatchable for the active session's program
   * instance (no headless-instance routing for non-focused plugins yet).
   */
  const onCommand = useCallback(
    (address: CommandAddress, args?: Record<string, unknown>) => {
      const commandId = address.commandId;
      if (isOsCommandAddress(address) && commandId === "os.playTutorial") {
        const tutorialId = typeof args?.tutorialId === "string" ? args.tutorialId : "";
        if (tutorialId) startTutorialRef.current(tutorialId);
        return;
      }
      if (isOsCommandAddress(address) && commandId === SHOW_SOURCE_COMMAND_ID) {
        window.open(sourceOffer.url, "_blank", "noopener,noreferrer");
        return;
      }
      if (isOsCommandAddress(address) && commandId === "os.recordTutorial") {
        toggleTutorialRecordingRef.current();
        return;
      }
      if (isOsCommandAddress(address) && commandId === "os.toggleFullscreen") {
        void toggleDocumentFullscreen(scope.rootRef.current ?? document.documentElement).catch((error) => console.error("Fullscreen request was rejected", error));
      }
      if (isOsCommandAddress(address) && commandId === OPEN_HUB_COMMAND_ID) {
        navigateHistory(SHELL_HUB_ROUTE);
      }
      if (isOsCommandAddress(address) && commandId === OPEN_TASK_MANAGER_COMMAND_ID) {
        dispatch({ type: "SET_PANEL_PATH", anchor: "bottom-right", value: [FRAMEWORK_TASK_MANAGER_PANEL_ID] });
        dispatch({ type: "SET_PANEL_VISIBLE", anchor: "bottom-right", value: true });
      }
      if (isOsCommandAddress(address) && commandId === NEW_DOCUMENT_COMMAND_V1.commandId) {
        void documentTransferRef.current.newDocument();
        return;
      }
      const documentCommand = isOsCommandAddress(address) ? Object.entries(LOCAL_DOCUMENT_COMMANDS_V1).find(([, command]) => command.id === commandId)?.[0] : undefined;
      if (documentCommand !== undefined) {
        if (documentCommand === "recent") documentTransferRef.current.showDocuments();
        else if (documentCommand === "rename") void documentTransferRef.current.renameCurrentDocument();
        else void documentTransferRef.current.saveDocument();
        return;
      }
      if (isOsCommandAddress(address)) {
        dispatchOsCommand(commandId, args, commitUiPreference, dispatch, dockLayoutStore, dockUiStateStore, locks, scope.storage);
        const rawCommandLabel = resolvedCommands.find((entry) => commandAddressKey(entry.address) === commandAddressKey(address))?.definition.label as LocalizedLabel | string | undefined;
        noteShellCommand(commandId, manifestLabelTextV1(rawCommandLabel ?? commandId, uiTerminology), args);
        return;
      }
      if (performShellOwnedTransferV1(commandId, documentTransferRef.current, args)) {
        const transferLabel = resolvedCommands.find((entry) => commandAddressKey(entry.address) === commandAddressKey(address))?.definition.label as LocalizedLabel | string | undefined;
        void noteShellCommand(commandId, manifestLabelTextV1(transferLabel ?? commandId, uiTerminology), args);
        return;
      }
      const target = resolveSyncTargetSession();
      if (session === null || session === undefined || target === null) return;
      if (tutorialRecordingRef.current && !tutorialDrivenRef.current.active) {
        tutorialRecorderRef.current?.recordEvent({ kind: "command", command: commandId, args });
      }
      const ownerPluginId = commandOwnerPluginId(address.owner);
      if (!ownerPluginId || ownerPluginId !== target.pluginId) return;
      const plugin = loadedPlugins.find((entry) => entry.handle.pluginId === ownerPluginId)?.handle;
      if (!plugin) return;
      const definition = resolvedCommands.find((entry) => commandAddressKey(entry.address) === commandAddressKey(address))?.definition;
      if (target.app.role === "viewer" && definition?.kind === "mutation") {
        showTransientNotice(viewerReadOnlyNoticeText(uiLocale), "info", SURFACE_FAULT_CODES.ViewerReadOnly);
        return;
      }
      if (commandRoutesThroughInputFunnelV1(commandId, definition?.kind) || isShellMediaExportV1(commandId)) {
        void onActionStable(
          { controllerId: target.app.controllerId, action: commandId, commandAddress: address as NonNullable<ShellInputActionV1["commandAddress"]>, args: args ?? {} },
          commandId === SET_ACTIVE_EXAMPLE_ACTION_ID
            ? { taskTitle: resolveManifestLabel(definition?.label ?? commandId, uiTerminology, uiLocale), started: () => {} }
            : undefined,
        );
        return;
      }
      let dispatchViewState: ReturnType<typeof injectActiveUtility>;
      try {
        dispatchViewState = withMountedScenePagingV1(injectActiveUtility(resolvedTargetViewState(target, true)), target.app.windowKinds);
      } catch {
        showTransientNotice(shellLabel("ui.common.renderError"), "error");
        return;
      }
      const invocation: CommandInvocation = { address, arguments: args ?? {} };
      const commandOrigin = captureDialogOrigin(session);
      if (!isCurrentDialogOrigin(commandOrigin)) return;
      let directBrowserActor: ReturnType<typeof directBrowserActorForSession>;
      try {
        directBrowserActor = directBrowserActorForSession(target);
      } catch (error) {
        return;
      }
      if (directBrowserActor !== null) {
        const root = scope.rootRef.current;
        const receipt = root ? beginDirectCommandReceiptV1(root, commandAddressKey(address), target.instanceId) : undefined;
        const current = () => scope.rootRef.current === root && directBrowserActor.current() && isCurrentDialogOrigin(commandOrigin);
        void dispatchDirectBrowserActorCommand(directBrowserActor, invocation, dispatchViewState).then(result => {
          receipt?.settle(result.outcome, current, result.commit);
        }).catch((error) => {
          receipt?.settle("failed", current);
          showTransientNotice(shellLabel("ui.common.renderError"), "error");
        });
        return;
      }
      if (!plugin.handleCommand) return;
      const commandOwner = captureEffectOwner(session, commandOrigin);
      if (!isCurrentEffectOwner(commandOwner)) return;
      void plugin
        .handleCommand(target.instanceId, JSON.stringify(invocation), dispatchViewState)
        .then((response) => {
          if (!isCurrentEffectOwner(commandOwner)) return;
          applyHistoryPatch(response.historyPatch);
            applyLeftoverInteractionView(response.output);
          return applyHostEffects(response.requestedEffects ?? [], { ...target, viewState: dispatchViewState }, resolveUiDirtyScope(response.uiScope), commandOwner);
        })
        .catch((error) => {
          if (isViewerReadOnlyFault(error)) {
            showTransientNotice(viewerReadOnlyNoticeText(uiLocale), "info", SURFACE_FAULT_CODES.ViewerReadOnly);
            return;
          }
          if (isMutationRejectedFault(error)) {
            showMutationRejectedNotice((error as SemioFaultError).fault);
            return;
          }
          const silentRefusal = error instanceof SemioFaultError ? historySilentRefusalOfFaultV1(error.fault) : null;
          if (silentRefusal !== null) {
            console.debug(`[os-shell] a command was ignored: ${silentRefusal}`);
            return;
          }
          const historyNotice = error instanceof SemioFaultError ? historyFaultNoticeV1(error.fault, programHistoryProjectionV1(historyStore.get(), programHistoryKeyV1(target), EMPTY_SHELL_HISTORY_PROJECTION_V1).editCount) : null;
          if (historyNotice !== null) {
            showTransientNotice(historyNotice.text, historyNotice.kind, historyNotice.code);
            return;
          }
          const appNotice = error instanceof SemioFaultError ? appFaultNoticeV1(error.fault, target.app, uiTerminologyRef.current) : null;
          if (appNotice !== null) {
            showTransientNotice(appNotice.text, appNotice.kind, appNotice.code);
            return;
          }
          console.error("Command execution failed", error);
        });
    },
    [resolveSyncTargetSession, resolvedTargetViewState, documentTransferRef, applyHostEffects, applyHistoryPatch, applyLeftoverInteractionView, captureDialogOrigin, isCurrentDialogOrigin, captureEffectOwner, directBrowserActorForSession, dispatchDirectBrowserActorCommand, isCurrentEffectOwner, commitUiPreference, dockLayoutStore, dockUiStateStore, injectActiveUtility, loadedPlugins, session, locks, resolvedCommands, noteShellCommand, showTransientNotice, isViewerReadOnlyFault, uiLocale, uiTerminology, onActionStable],
  );

  replayShellOwnedCommandRef.current = (commandId, args) => dispatchOsCommand(commandId, args, commitUiPreference, dispatch, dockLayoutStore, dockUiStateStore, locks, scope.storage);

  const handleCommandKeydown = useCallback(
    (event: globalThis.KeyboardEvent) => {
      if (event.defaultPrevented || controlOwnsKeyboardEvent(event)) return;
      for (const entry of [...resolvedCommands].reverse()) {
        if (!entry.definition.inPalette) continue;
        const entryKey = commandAddressKey(entry.address);
        const platform = detectCommandPlatform(typeof navigator !== "undefined" ? `${navigator.platform} ${navigator.userAgent}` : "");
        const keys = commandKeybindingChords(entry.definition, platform).join(",");
        if (!keys?.split(",").some((chord) => keyboardEventMatchesChord(event, chord.trim().toLowerCase()))) continue;
        event.preventDefault();
        const staged = commandStagedArgsByCommandIdRef.current[entryKey] ?? {};
        const intent = resolveKeybindingIntent(entry.definition, expandedCommandIdRef.current === entryKey ? entry.definition.id : null, staged);
        if (intent.kind === "fire") onCommand(entry.address);
        else if (intent.kind === "execute") onCommand(entry.address, intent.args);
        else {
          const commandPath = [FRAMEWORK_CATEGORY_COMMAND_ID, `command.category.${entry.definition.category}`];
          if (mobile) {
            dispatch({ type: "SET_MOBILE_PANEL_VISIBLE", value: true });
            dispatch({ type: "SET_MOBILE_PANEL_PATH", value: commandPath });
          } else {
            dispatch({ type: "SET_PANEL_VISIBLE", anchor: "bottom-middle", value: true });
            dispatch({ type: "SET_PANEL_PATH", anchor: "bottom-middle", value: commandPath });
          }
          dispatch({ type: "SET_COMMAND_EXPANDED", value: entryKey });
        }
        return;
      }
    },
    [mobile, onCommand, resolvedCommands],
  );
  useShellKeydown(scope.rootRef, handleCommandKeydown, [handleCommandKeydown]);

  const handleDocumentKeydown = useCallback(
    (event: globalThis.KeyboardEvent) => {
      const platform = detectCommandPlatform(typeof navigator !== "undefined" ? `${navigator.platform} ${navigator.userAgent}` : "");
      const entry = resolvedCommands.find((candidate) => Object.values(LOCAL_DOCUMENT_COMMANDS_V1).some((command) => command.id === candidate.definition.id) && commandKeybindingChords(candidate.definition, platform).some((chord) => keyboardEventMatchesChord(event, chord.trim().toLowerCase())));
      if (entry === undefined) return;
      event.preventDefault();
      event.stopPropagation();
      if (event.repeat) return;
      commitFocusedFieldV1(typeof document !== "undefined" ? document.activeElement : null);
      onCommand(entry.address);
    },
    [onCommand, resolvedCommands],
  );
  useShellKeydown(scope.rootRef, handleDocumentKeydown, [handleDocumentKeydown], "reserved");

  const unavailableReason = useCallback(
    (entry: { readonly definition: { readonly id: string } }): string | undefined => saveCommandUnavailableReasonV1(entry.definition.id, programTimeTravelActiveV1(historyStore.get(), resolveSyncTargetSession()), uiLocale),
    [resolveSyncTargetSession, historyStore, uiLocale],
  );
  const commandCategoryTabs = useMemo(() => buildCommandCategoryTabs(resolvedCommands, commandCategoryList, expandedCommandIdRef, commandStagedArgsByCommandIdRef, onCommand, dispatch, unavailableReason), [resolvedCommands, commandCategoryList, onCommand, unavailableReason]);

  const resolvedModeTools = useMemo(
    () => resolveModeTools(focusedApp ?? undefined, focusedModeId).map((tool) => ({ ...tool, label: resolveManifestLabel(tool.label as LocalizedLabel | string, uiTerminology, uiLocale) })),
    [focusedApp, focusedModeId, uiTerminology, uiLocale],
  );

  const hasToolSession = session !== null && session !== undefined;
  const toolTabs = useMemo(() => (hasToolSession ? buildToolTabs(resolvedModeTools, toolMeasuresByToolIdRef, onActionStable) : []), [hasToolSession, resolvedModeTools, onActionStable]);
  return { onCommand, commandCategoryTabs, toolTabs };
}
