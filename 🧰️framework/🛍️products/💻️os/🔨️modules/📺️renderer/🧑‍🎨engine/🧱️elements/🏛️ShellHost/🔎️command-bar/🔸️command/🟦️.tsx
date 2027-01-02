/** 🔸️ The command phase of useCommandBar. */
import { useCommandOwnerV1 } from "./🪪️owner/🟦️.ts";
import { useCallback, useEffect, useMemo } from "../../../⚛️react-port/🟦️.ts";
import { SAVE_ARTIFACT_FILE_ACTION_ID, SURFACE_FAULT_CODES, type CommandAddress, type LocalizedLabel, resolveModeTools } from "@semio-tech/framework";
import { storageLimitV1, STORAGE_LIMIT_CONTRACT_V1 } from "../../../📚️DocumentLibrary/🧱️storage-limit/🟦️.ts";
import { SHELL_HUB_ROUTE } from "../../🔀️surface-switch/🟦️.ts";
import { isShellTransferVerbV1 } from "../../📨️program-invocation/🟦️.ts";
import { focusedProgramKeyV1, programTimeTravelActiveV1 } from "../../🪟️spawned-program/🟦️.ts";
import { toggleDocumentFullscreen, useShellKeydown } from "@semio-tech/ui-react";
import { FRAMEWORK_CATEGORY_COMMAND_ID } from "../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import { buildCommandCategoryTabs, buildToolTabs, commandAddressKey, commandOwnerPluginId, detectCommandPlatform, dispatchOsCommand, isOsCommandAddress, SHOW_SOURCE_COMMAND_ID, type ResolvedCommand } from "../../../🛠️ShellHelpers/🎛️command-registry/🟦️.tsx";
import { DOCUMENT_SWITCH_CONTRACT_V1, documentSwitchTextV1 } from "../../🔀️document-switch/🟦️.ts";
import { isDeclaredSurfaceCancelAction } from "../../../🛠️ShellHelpers/🛑️extension-io/🟦️.ts";
import { commandChordsV1 } from "../../⌨️window-scope/🟦️.ts";
import sourceOffer from "../../../🛠️ShellHelpers/📇️source-offer/🔣️.json" with { type: "json" };
import { OPEN_HUB_COMMAND_ID, OPEN_TASK_MANAGER_COMMAND_ID, resolveManifestLabel, viewerReadOnlyNoticeText } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { controlOwnsKeyboardEvent, keyboardEventMatchesChord, resolveKeybindingIntent } from "../../../🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import { naturalFileFormatV1, saveCommandUnavailableReasonV1 } from "../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { NEW_DOCUMENT_COMMAND_V1 } from "../../🆕️new-document/🟦️.ts";
import { commitFocusedFieldV1, LOCAL_DOCUMENT_COMMANDS_V1 } from "../../🗂️local-documents/🟦️.ts";
import { SET_ACTIVE_EXAMPLE_ACTION_ID } from "../../../🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts";
import { beginDirectCommandReceiptV1 } from "./🧾️receipt/🟦️.ts";
import type { ShellInputActionV1 } from "../../🎯️input-ledger/🟦️.ts";
import { manifestLabelTextV1 } from "../../../🛠️ShellHelpers/🔩️plumbing/🆔️action-ids/🟦️.ts";
import { FRAMEWORK_TASK_MANAGER_PANEL_ID } from "../../../📌️ChromePanels/🆔️panel-ids/🟦️.ts";
import { localizedLabelTextV1 } from "../../📣️replay-refusal/🟦️.ts";
import { declaredNaturalMediaFileExportV1 } from "../../../../🎬️media/📤️file/🟦️.ts";
import type { useScopeState } from "../🔶️scope/🟦️.tsx";
import { actsOncePerPressV1 } from "../../⏸️held-command/🟦️.ts";

/** 🔹 Builds onCommand, handleCommandKeydown, commandCategoryTabs, resolvedModeTools of useCommandBar. */
export function useCommandState(state: ReturnType<typeof useScopeState>) {
  const {
    hostPorts, documentOpening, uiKeybindingOverrides, resolvedCommands, expandedCommandIdRef, dispatch, commandStagedArgsByCommandIdRef,
    startTutorialRef, toggleTutorialRecordingRef, scope, navigateHistory, commitUiPreference,
    dockLayoutStore, dockUiStateStore, locks, noteShellCommand, uiTerminology,
    session, tutorialRecordingRef, tutorialDrivenRef, tutorialRecorderRef, showTransientNotice,
    uiLocale, directBrowserActorForSession, historyStore, resolveSyncTargetSession, documentTransferRef,
    replayShellOwnedCommandRef, mobile, commandCategoryList, focusedApp, focusedProgram,
    focusedModeId, toolMeasuresByToolIdRef, onActionStable,
  } = state;
  const programKey = focusedProgramKeyV1(focusedProgram);
  const ownsProgram = useCommandOwnerV1(focusedProgram);
  const ownsMode = useCommandOwnerV1(focusedProgram, focusedModeId ?? undefined);
  useEffect(() => {
    const valid = new Set(resolvedCommands.map((entry) => commandAddressKey(entry.address)));
    if (expandedCommandIdRef.current && !valid.has(expandedCommandIdRef.current)) dispatch({ type: "SET_COMMAND_EXPANDED", value: null });
    for (const commandKey of Object.keys(commandStagedArgsByCommandIdRef.current)) {
      if (!valid.has(commandKey)) dispatch({ type: "RESET_COMMAND_ARGS", commandId: commandKey });
    }
  }, [resolvedCommands]);

  /** 🎛️ OS commands stay in the shell. Program commands enter the same input queue as editor actions. */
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
      if (address.owner === "os") {
        dispatchOsCommand(commandId, args, commitUiPreference, dispatch, dockLayoutStore, dockUiStateStore, locks, scope.storage);
        const rawCommandLabel = resolvedCommands.find((entry) => commandAddressKey(entry.address) === commandAddressKey(address))?.definition.label as LocalizedLabel | string | undefined;
        noteShellCommand(commandId, manifestLabelTextV1(rawCommandLabel ?? commandId, uiTerminology), args);
        return;
      }
      const target = resolveSyncTargetSession();
      if (session === null || session === undefined || target === null) return;
      const owns = "mode" in address.owner ? ownsMode : ownsProgram;
      if (!focusedProgram || !owns(target) || commandOwnerPluginId(address.owner) !== target.pluginId) return;
      const definition = resolvedCommands.find((entry) => commandAddressKey(entry.address) === commandAddressKey(address))?.definition;
      if (!definition) return;
      if (target.app.role === "viewer" && definition.kind === "mutation") {
        showTransientNotice(viewerReadOnlyNoticeText(uiLocale), "info", SURFACE_FAULT_CODES.ViewerReadOnly);
        return;
      }
      if (isShellTransferVerbV1(commandId)) void noteShellCommand(commandId, manifestLabelTextV1((definition?.label as LocalizedLabel | string | undefined) ?? commandId, uiTerminology), args);
      let direct = false;
      try {
        direct = directBrowserActorForSession(target) !== null;
      } catch {
        return;
      }
      if (tutorialRecordingRef.current && !tutorialDrivenRef.current.active) {
        tutorialRecorderRef.current?.recordEvent({ kind: "command", command: commandId, args });
      }
      const root = scope.rootRef.current;
      const receipt = direct && root ? beginDirectCommandReceiptV1(root, commandAddressKey(address), target.instanceId) : undefined;
      const current = () => scope.rootRef.current === root && owns(target);
      void onActionStable(
        { controllerId: target.app.controllerId, action: commandId, targetProgram: focusedProgram, commandAddress: address as NonNullable<ShellInputActionV1["commandAddress"]>, args: args ?? {} },
        commandId === SET_ACTIVE_EXAMPLE_ACTION_ID
          ? { taskTitle: resolveManifestLabel(definition.label ?? commandId, uiTerminology, uiLocale), started: () => {} }
          : undefined,
      ).then(
        (outcome) => receipt?.settle(outcome.kind === "applied" ? "guest-applied" : "rejected", current, outcome.kind === "applied" ? outcome.commit : undefined),
        () => receipt?.settle("failed", current),
      );
    },
    [focusedProgram, ownsProgram, ownsMode, resolveSyncTargetSession, documentTransferRef, directBrowserActorForSession, commitUiPreference, dockLayoutStore, dockUiStateStore, session, locks, resolvedCommands, noteShellCommand, showTransientNotice, uiLocale, uiTerminology, onActionStable],
  );

  useEffect(() => storageLimitV1.bindExport((format) => {
    const entry = resolvedCommands.find((command) => command.address.commandId === STORAGE_LIMIT_CONTRACT_V1.exportCommand);
    if (entry !== undefined) onCommand(entry.address, { format });
  }), [onCommand, resolvedCommands]);

  replayShellOwnedCommandRef.current = (commandId, args) => dispatchOsCommand(commandId, args, commitUiPreference, dispatch, dockLayoutStore, dockUiStateStore, locks, scope.storage);

  const handleCommandKeydown = useCallback(
    (event: globalThis.KeyboardEvent) => {
      if (event.defaultPrevented || controlOwnsKeyboardEvent(event)) return;
      for (const entry of [...resolvedCommands].reverse()) {
        if (!entry.definition.inPalette) continue;
        const entryKey = commandAddressKey(entry.address);
        const platform = detectCommandPlatform(typeof navigator !== "undefined" ? `${navigator.platform} ${navigator.userAgent}` : "");
        if (!commandChordsV1(entry.definition, platform, uiKeybindingOverrides).some((chord) => keyboardEventMatchesChord(event, chord))) continue;
        event.preventDefault();
        if (event.repeat && actsOncePerPressV1(entry.definition.id, [entry.definition])) return;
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
    [mobile, onCommand, resolvedCommands, uiKeybindingOverrides],
  );
  useShellKeydown(scope.rootRef, handleCommandKeydown, "command");

  const handleDocumentKeydown = useCallback(
    (event: globalThis.KeyboardEvent) => {
      const platform = detectCommandPlatform(typeof navigator !== "undefined" ? `${navigator.platform} ${navigator.userAgent}` : "");
      const entry = resolvedCommands.find((candidate) => Object.values(LOCAL_DOCUMENT_COMMANDS_V1).some((command) => command.id === candidate.definition.id) && commandChordsV1(candidate.definition, platform, uiKeybindingOverrides).some((chord) => keyboardEventMatchesChord(event, chord)));
      if (entry === undefined) return;
      event.preventDefault();
      event.stopPropagation();
      if (event.repeat) return;
      commitFocusedFieldV1(typeof document !== "undefined" ? document.activeElement : null);
      onCommand(entry.address);
    },
    [onCommand, resolvedCommands, uiKeybindingOverrides],
  );
  useShellKeydown(scope.rootRef, handleDocumentKeydown, "reserved");

  const unavailableReason = useCallback(
    (entry: ResolvedCommand): string | undefined => {
      const id = entry.definition.id;
      if (documentOpening && !isOsCommandAddress(entry.address) && !Object.hasOwn(DOCUMENT_SWITCH_CONTRACT_V1.keptChoices, id) && !isDeclaredSurfaceCancelAction(id) && id !== SET_ACTIVE_EXAMPLE_ACTION_ID && id !== "cancelReplay") return documentSwitchTextV1(uiLocale, "soon");
      return saveCommandUnavailableReasonV1(id, programTimeTravelActiveV1(historyStore.get(), resolveSyncTargetSession()), uiLocale);
    },
    [documentOpening, resolveSyncTargetSession, historyStore, uiLocale],
  );
  const dispatchDraft = useCallback<typeof dispatch>((action) => {
    const key = action.type === "SET_COMMAND_EXPANDED" ? action.value : action.type === "STAGE_COMMAND_ARG" || action.type === "RESET_COMMAND_ARGS" ? action.commandId : null;
    if (key?.startsWith("os:") || (key === null && ownsProgram())) return dispatch(action);
    const owns = key?.startsWith("mode:") ? ownsMode : ownsProgram;
    if (owns(resolveSyncTargetSession())) dispatch(action);
  }, [dispatch, ownsProgram, ownsMode, resolveSyncTargetSession]);
  const alternativeExecutions = useCallback((entry: ResolvedCommand) => {
    if (entry.definition.id !== SAVE_ARTIFACT_FILE_ACTION_ID || focusedApp == null
        || typeof entry.address.owner !== "object" || !("app" in entry.address.owner) || entry.address.owner.app.appId !== focusedApp.id) return [];
    const format = naturalFileFormatV1(focusedApp);
    if (format === null || declaredNaturalMediaFileExportV1(focusedApp, format, `document${format.extension}`) === null) return [];
    return (hostPorts?.formatCatalog?.naturalExportTransportsOf?.(format) ?? []).map(({ id, label }) => ({ id, label: localizedLabelTextV1(label, uiLocale), args: { transportId: id } }));
  }, [focusedApp, hostPorts, uiLocale]);
  const commandCategoryTabs = useMemo(() => buildCommandCategoryTabs(resolvedCommands, commandCategoryList, expandedCommandIdRef, commandStagedArgsByCommandIdRef, onCommand, dispatchDraft, unavailableReason, programKey, alternativeExecutions), [resolvedCommands, commandCategoryList, onCommand, dispatchDraft, unavailableReason, programKey, alternativeExecutions]);

  const resolvedModeTools = useMemo(
    () => resolveModeTools(focusedApp ?? undefined, focusedModeId).map((tool) => ({ ...tool, label: resolveManifestLabel(tool.label as LocalizedLabel | string, uiTerminology, uiLocale) })),
    [focusedApp, focusedModeId, uiTerminology, uiLocale],
  );

  const hasToolSession = session !== null && session !== undefined;
  const toolTabs = useMemo(() => (hasToolSession ? buildToolTabs(resolvedModeTools, toolMeasuresByToolIdRef, action => {
    if (ownsMode(resolveSyncTargetSession())) return onActionStable(action);
  }) : []), [hasToolSession, resolvedModeTools, onActionStable, ownsMode, resolveSyncTargetSession]);
  return { onCommand, commandCategoryTabs, toolTabs };
}
