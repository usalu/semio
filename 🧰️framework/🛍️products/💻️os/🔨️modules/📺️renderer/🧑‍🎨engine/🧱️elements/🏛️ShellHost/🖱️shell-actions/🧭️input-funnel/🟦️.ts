import { quiesceSessionWorkV1 } from "../../🔀️surface-switch/🟦️.ts";
import { announceV1, historyAnnouncementV1 } from "../../../📢️announce/🟦️.ts";
import { prepareWorkflowPluginV1 } from "../../⚡️host-effects/🎯️replay-shell-command-effect/🔁️workflow/🟦️.ts";
import { agentReplacementExpiredTextV1, agentReplacementHeldTextV1, loadsOutsideEffectsV1, refusesAgentDirectLoadV1 } from "../../🚧️agent-replacement-guard/🟦️.ts";
import { askSurfaceAnewV1, FRAMEWORK_SURFACE_CONTROLLER_ID } from "../../../🔌️PluginRuntime/🧺️handle-ui-intake/render-fault.ts";
import { logUnlessRetiredV1 } from "../../🧱️built-node-stores/🟦️.ts";
import { withMountedScenePagingV1 } from "../../../🔌️PluginRuntime/🚚️scene-paging/🟦️.ts";
import { appOwnsCommand, invocationPluginIdV1 } from "../../📨️window-invocation/🟦️.ts";
import { browserActorActionRefusalReasonV1 } from "@semio-tech/framework/browser-bundle/action-handoff/requests";
import { ownedCallerViewContextV1 } from "../../📨️program-invocation/🟦️.ts";
/** 🧭️ The staged body of the shell input funnel: recovery, shell-intercepted actions, dispatch target resolution and program dispatch.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | useShellActions}: the body of the shell input funnel (`onAction`) after its ledger entry is issued, moved verbatim. */
import { shellDialogSessionIsCurrentV1, type ShellDialogOriginV1 } from "../../🗨️dialog-origin/🟦️.ts";
import { type ActionDispatchLifecycleV1, SURFACE_FAULT_CODES, RECORD_TUTORIAL_ACTION_ID, resolveWindowActions, SET_ACTIVE_TOOL_ACTION_ID, SET_ACTIVE_UTILITY_ACTION_ID, EXPORT_ARTIFACT_DOCUMENT_ACTION_ID, EXPORT_MEDIA_FILE_ACTION_ID, EXPORT_SNAPSHOT_FILE_ACTION_ID, FOCUS_ROW_CONTROL_ACTION_ID, NODE_GRAPH_FIT_ACTION_ID, FOCUS_WINDOW_ACTION_ID, IMPORT_ARTIFACT_DOCUMENT_ACTION_ID, START_INTRODUCTION_ACTION_ID, START_TUTORIAL_ACTION_ID, hostArmedViewContext } from "@semio-tech/framework";
import { FRAMEWORK_SYNC_CONTROLLER_ID } from "@semio-tech/framework/backbone";
import { TOOL_RUN_START_ACTION_ID } from "@semio-tech/framework/tool-run";
import { spawnedProgramViewStateV1, guestWindowIdV1, spawnedIdOfWindowInstanceV1, windowProgramGoneV1, programHistoryKeyV1, programHistoryProjectionV1 } from "../../🪟️spawned-program/🟦️.ts";
import { EMPTY_SHELL_HISTORY_PROJECTION_V1, historyStepBlockV1 } from "../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import { keptWindowConfigsV1 } from "../../../💾️kept-view/🪟️window-configs/🟦️.ts";
import { resolveRuntimeKeyV1 } from "../../🗄️shell-uri-documents/🔑️runtime-key/🟦️.ts";
import { attachmentHoldingV1 } from "../../🫸️first-save/🟦️.ts";
import { INPUT_IDENTITY_SETTLE_BOUND_MS_V1, inputAwaitsHubIdentityV1, inputIdentitySettleNoticeTextV1, type InputCommitReceiptV1, type InputDiagnosticV1, type InputDraftDispositionV1, type InputOutcomeV1, type InputRefusalReasonV1, type ShellInputActionV1 } from "../../🎯️input-ledger/🟦️.ts";
import { type ActiveSession } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { NOTE_SHELL_COMMAND_ACTION_ID, NOTE_WORLD_NAVIGATION_ACTION_ID, TUTORIAL_RECORDING_EXCLUDED_ACTION_IDS, undeclaredActionDiagnostic } from "../../../🛠️ShellHelpers/🔩️plumbing/🆔️action-ids/🟦️.ts";
import { exampleSelectionAfterInputV1, offeredVisibleExampleIdV1, SET_ACTIVE_EXAMPLE_ACTION_ID, frameworkOwnsExampleSwitch } from "../../../🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts";
import { resolveBootExampleId } from "../../../🐚️Shell/🔒️boot-and-locks/🟦️.ts";
import { TIME_TRAVEL_VERBS } from "../../../🛠️ShellHelpers/⏪️time-travel/🟦️.tsx";
import { parsePanelState } from "../../../🛠️ShellHelpers/📌️panel/🟦️.ts";
import { appFaultNoticeV1 } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { checkinSubmitMessageV1 } from "../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { documentTooLargeLabelV1, isViewOnlyV1 } from "../../../🛠️ShellHelpers/💾️saved-state/📏️document-size/🟦️.ts";
import { FRAMEWORK_CHECKIN_CONTROLLER_ID, viewerReadOnlyNoticeText } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { requestFileOpen } from "../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { externalTextFragment, fragmentTextLane, isWorkspaceClipboardAction, pasteActionWithRetainedFragment, readOwnedSystemClipboardText, settledSystemClipboardPublication } from "../../../🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts";
import { DROPPED_FILE_ARG, acceptsDroppedFileV1, droppedFileImportEffectV1, fileDropPortV1, holdDroppedPickV1, picksDroppedFileV1 } from "../../../🛠️ShellHelpers/🛬️file-drop-port/🟦️.ts";
import { MEDIA_SIZE_REFUSED_CODE_V1, mediaClipboardNoticeCodeV1, mediaClipboardNoticeTextV1, mediaClipboardPortsV1, pastedMediaImportEffectV1, readClipboardMediaV1, routeMediaFilesV1, SYSTEM_MEDIA_ARG, SYSTEM_MEDIA_PLACE_ARG, takePastedMediaV1, type MediaClipboardNoticeV1 } from "../../../🛠️ShellHelpers/🖼️media-clipboard/🟦️.ts";
import { isSvgMarkupV1, mediaPasteTakesTextV1, SVG_MEDIA_TYPE_V1 } from "../../../🛠️ShellHelpers/🖼️media-clipboard/🧭️route/🟦️.ts";
import { pasteSurfacePointV1 } from "../../../🛠️ShellHelpers/📍️surface-point/🟦️.ts";
import { documentTransferNoticeCodeV1, documentTransferNoticeTextV1 } from "../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { naturalFileActionV1 } from "../../⚡️host-effects/📥️document-load-effects/📚️natural-file-action/🟦️.ts";
import { commandWireMarkupBytesV1, exceedsCommandWireV1 } from "../../../🛠️ShellHelpers/🎞️media-import/🟦️.ts";
import { droppedSizeV1, planDroppedFilesV1, type DroppedPointV1 } from "../../🛬️natural-file-drop/🧩️placement/🟦️.ts";
import { abortExtensionRequestsForActor, isDeclaredSurfaceCancelAction } from "../../../🛠️ShellHelpers/🛑️extension-io/🟦️.ts";
import { OPERATION_ALREADY_FINISHED_CODE_V1, operationDocumentCancellationTargetV1, typedOperationCancellationOwnerIsCurrentV1 } from "../../🏁️operation-settle/🟦️.ts";
import type { ShellCoreAfterShellUriAndDocuments } from "../../🗄️shell-uri-documents/🟦️.ts";
import { handleFocusRowControlAction } from "./🎯️focus-row-control/🟦️.ts";
import { handleFocusWindowAction } from "./🎯️focus-window/🟦️.ts";
import { handleFitGraphAction } from "./🔲️fit-graph/🟦️.ts";
import { toolRunStartWindowV1, toolRunWindowsOfV1 } from "../../../🛠️ShellHelpers/⏯️tool-run-window/🟦️.ts";
import { handleSetActiveToolAction, handleSetActiveUtilityAction } from "./🧰️utility-and-tool-activation/🟦️.ts";
import { handleRecoveryAction, handleSetActivePanelTabAction, handleSyncCardAction, handleWorldNavigationAction } from "./🔄️recovery-navigation-sync-and-panel-actions/🟦️.ts";
import { buildDispatchViewState, presentWindowIdV1, resolveDispatchTarget, routeRemoteUndo, windowlessInputV1 } from "./🎯️dispatch-target-and-view-state/🟦️.ts";
import { typedOperationCancellationActionV1 } from "../../🏁️operation-settle/🟦️.ts";
import { dispatchDirectBrowserActorAction, dispatchProgramAction } from "./🚀️program-dispatch/🟦️.ts";
import { declaredProgramCommandV1, performShellOwnedTransferV1, programVerbV1, shellPerformsDocumentTransferV1, shellPerformsNaturalFileTransferV1, withDeclaredCommandAddressV1 } from "../../📨️program-invocation/🟦️.ts";
import { DOCUMENT_LOADING_CODE_V1, documentLoadWaitPolicyV1 } from "../../⏳️document-load-gate/🟦️.ts";

/** 🖱️ World gestures the host emits unconditionally; a program that declares no owner for one (a read-only viewer without a selection) refuses it as a quiet ledger entry, never a console fault. */
const UNOWNED_WORLD_GESTURE_ACTION_IDS_V1: ReadonlySet<string> = new Set(["worldPick"]);

/** ⏳️ How long an undo or redo waits for the edits before it to be recorded; a longer work, such as a run, does not hold it. */
const HISTORY_WAITS_FOR_EDITS_MS = 800;

/** 🚦️ Runs one shell input through the funnel stages and answers its ledger outcome; a throw is mapped by the caller. */
export async function runShellInput({ clipboardFragmentRef, primaryPluginId, dispatch, reloadPlugin, uninstallPlugin, session, hubIdentityGateRef, showTransientNoticeRef, uiLocaleRef, hubIdentitySettleRef, spawnedIdsRef, panel, loadedPlugins, extraWindowInstancesRef, captureDialogOrigin, isCurrentDialogOrigin, captureEffectOwner, startTutorialRef, toggleTutorialRecordingRef, tutorialPlayingRef, tutorialDrivenRef, tutorialRecordingRef, tutorialRecorderRef, completeIntroductionInteraction, activeWindowIdRef, activeUtilityByWindowIdRef, writeUtilityRegister, activeToolIdRef, writeToolRegister, uiTerminologyRef, applyHistoryPatch, applyLeftoverInteractionView, isCurrentEffectOwner, applyHostEffects, dispatchCheckpointRef, browseSyncBackbonePath, syncCardKind, syncDraftPath, attachSyncTarget, detachSyncBackbone, hostMode, hostControllerId, spacePrograms, spawnProgram, hostApp, updateSpacePanel, mobile, inferenceHistoryByRuntimeKeyRef, openDocumentSessionsRef, historyCanUndo, localHistoryOrderRef, verifiedSessionAuthorityRef, ensureBackboneWorker, directBrowserActorForSession, dropForSealedInstance, uiLocale, uiTerminology, identityRef, treeWindowSchedulerRef, dispatchDirectBrowserActorCommand, sessionWorkRef, historyStore, exampleOptionsRef, defaults, refreshHistorySnapshot, observeLocalInteraction, awaitOperationSettle, dropForRetiredInstance, requested, refuse, applied, entry, submittedOrigin, core, requiredOperationOwner, clipboardWindowIsCurrent, onAction, propagateFailure, refusalReasonForError, lifecycle }: Pick<ShellCoreAfterShellUriAndDocuments, "clipboardFragmentRef" | "primaryPluginId" | "dispatch" | "reloadPlugin" | "uninstallPlugin" | "session" | "hubIdentityGateRef" | "showTransientNoticeRef" | "uiLocaleRef" | "hubIdentitySettleRef" | "spawnedIdsRef" | "panel" | "loadedPlugins" | "extraWindowInstancesRef" | "captureDialogOrigin" | "isCurrentDialogOrigin" | "captureEffectOwner" | "startTutorialRef" | "toggleTutorialRecordingRef" | "tutorialPlayingRef" | "tutorialDrivenRef" | "tutorialRecordingRef" | "tutorialRecorderRef" | "completeIntroductionInteraction" | "activeWindowIdRef" | "activeUtilityByWindowIdRef" | "writeUtilityRegister" | "activeToolIdRef" | "writeToolRegister" | "uiTerminologyRef" | "applyHistoryPatch" | "applyLeftoverInteractionView" | "isCurrentEffectOwner" | "applyHostEffects" | "dispatchCheckpointRef" | "browseSyncBackbonePath" | "syncCardKind" | "syncDraftPath" | "attachSyncTarget" | "detachSyncBackbone" | "hostMode" | "hostControllerId" | "spacePrograms" | "spawnProgram" | "hostApp" | "updateSpacePanel" | "mobile" | "inferenceHistoryByRuntimeKeyRef" | "openDocumentSessionsRef" | "historyCanUndo" | "localHistoryOrderRef" | "verifiedSessionAuthorityRef" | "ensureBackboneWorker" | "directBrowserActorForSession" | "dropForSealedInstance" | "uiLocale" | "uiTerminology" | "identityRef" | "treeWindowSchedulerRef" | "dispatchDirectBrowserActorCommand" | "sessionWorkRef" | "historyStore" | "exampleOptionsRef" | "defaults" | "refreshHistorySnapshot" | "observeLocalInteraction" | "awaitOperationSettle" | "dropForRetiredInstance"> & {
  readonly requested: ShellInputActionV1;
  readonly refuse: (reason: InputRefusalReasonV1, detail?: string, alreadyNotified?: boolean, diagnostic?: InputDiagnosticV1, draftDisposition?: InputDraftDispositionV1, level?: "warning" | "debug") => InputOutcomeV1;
  readonly applied: (commit?: InputCommitReceiptV1) => InputOutcomeV1;
  readonly entry: ReturnType<ShellCoreAfterShellUriAndDocuments["inputLedgerRef"]["current"]["issue"]>;
  readonly submittedOrigin: ShellDialogOriginV1 | undefined;
  readonly core: ShellCoreAfterShellUriAndDocuments;
  readonly requiredOperationOwner: ReturnType<ShellCoreAfterShellUriAndDocuments["captureEffectOwner"]> | undefined;
  readonly clipboardWindowIsCurrent?: () => boolean;
  readonly onAction: (requested: ShellInputActionV1, submittedOrigin?: ShellDialogOriginV1, propagateFailure?: boolean, lifecycle?: ActionDispatchLifecycleV1, requiredOperationOwner?: ReturnType<ShellCoreAfterShellUriAndDocuments["captureEffectOwner"]>) => Promise<InputOutcomeV1>;
  readonly propagateFailure: boolean;
  readonly refusalReasonForError: (error: unknown) => { readonly reason: InputRefusalReasonV1; readonly detail?: string; readonly diagnostic?: InputDiagnosticV1; readonly draftDisposition?: InputDraftDispositionV1; };
  readonly lifecycle: ActionDispatchLifecycleV1 | undefined;
}) {
  const requestedAction = requested;
  const recoveryOutcome = requestedAction.commandAddress ? undefined : handleRecoveryAction({ primaryPluginId, dispatch, reloadPlugin, uninstallPlugin, action: requestedAction, refuse, applied });
  if (recoveryOutcome !== undefined) return recoveryOutcome;

  if (!session) return refuse("no-session");
  if (entry.provenance.origin === "user" && inputAwaitsHubIdentityV1(hubIdentityGateRef.current)) {
    showTransientNoticeRef.current(inputIdentitySettleNoticeTextV1(uiLocaleRef.current), "info");
    await hubIdentitySettleRef.current.wait(INPUT_IDENTITY_SETTLE_BOUND_MS_V1);
  }
  const programOfWindow = (windowId: string): { readonly spawnedId: string | null; readonly session: ActiveSession; readonly extraInstances: readonly { readonly id: string; readonly windowKindId: string }[]; readonly guestWindowId: string; readonly spawnedWindows: readonly { readonly id: string; readonly windowKindId: string; readonly bodyKey: string }[] | null } | undefined => {
    const spawnedId = spawnedIdOfWindowInstanceV1(windowId, spawnedIdsRef.current);
    if (spawnedId === null && windowProgramGoneV1(windowId, spawnedIdsRef.current)) return undefined;
    if (spawnedId === null) return { spawnedId: null, session, extraInstances: extraWindowInstancesRef.current, guestWindowId: windowId, spawnedWindows: null };
    const spawned = panel?.spawnedApps.find(candidate => candidate.id === spawnedId);
    const app = spawned ? loadedPlugins.find(candidate => candidate.handle.pluginId === spawned.pluginId)?.manifest.apps.find(candidate => candidate.id === spawned.appId) : undefined;
    const workspace = spawned ? core.spawnedWorkspacesRef.current.read(spawned) : undefined;
    if (!spawned || !app || !workspace) return undefined;
    const guestWindowId = guestWindowIdV1(windowId, spawnedIdsRef.current) ?? windowId;
    if (!workspace.windows.some(window => window.id === guestWindowId)) return undefined;
    return {
      spawnedId: spawned.id,
      session: { pluginId: spawned.pluginId, instanceId: spawned.instanceId, app, viewState: spawnedProgramViewStateV1(session.viewState, app, workspace.activeModeId) },
      extraInstances: workspace.windows.filter(window => window.id !== window.windowKindId),
      guestWindowId,
      spawnedWindows: workspace.windows,
    };
  };
  let actionOrigin = submittedOrigin ?? captureDialogOrigin(session);
  if (!isCurrentDialogOrigin(actionOrigin)) return refuse("owner-mismatch", "dialog origin is not current");
  let primaryActionOwner = captureEffectOwner(session, actionOrigin, entry.provenance.inputSeq);
  const dispatchFocus = clipboardWindowIsCurrent ? { current: entry.provenance.windowId } : activeWindowIdRef;
  const resolvedTarget = resolveDispatchTarget({ hostMode, panel, loadedPlugins, activeWindowIdRef: dispatchFocus, spawnedIdsRef, contributorInstancesRef: core.contributorInstancesRef, session, action: requestedAction });
  const modeBinding = resolvedTarget.targetSpawnedId === null ? undefined : panel?.spawnedApps.find(entry => entry.id === resolvedTarget.targetSpawnedId);
  const modeWorkspace = modeBinding ? core.spawnedWorkspacesRef.current.read(modeBinding) : undefined;
  if (resolvedTarget.targetSpawnedId !== null && !modeWorkspace) return refuse("view-state-unresolved", `spawned workspace=${resolvedTarget.targetSpawnedId}`);
  const dispatchTarget = modeWorkspace ? { ...resolvedTarget, targetSession: { ...resolvedTarget.targetSession, viewState: { ...resolvedTarget.targetSession.viewState, activeModeId: modeWorkspace.activeModeId } } } : resolvedTarget;
  const addressed = withDeclaredCommandAddressV1(requestedAction, { pluginId: dispatchTarget.targetSession.pluginId, app: dispatchTarget.targetSession.app, activeModeId: dispatchTarget.targetSession.viewState.activeModeId ?? dispatchTarget.targetSession.app.defaultModeId });
  const targetOwner = { pluginId: dispatchTarget.targetSession.pluginId, appId: dispatchTarget.targetSession.app.id };
  const clipboard = declaredProgramCommandV1(addressed, { pluginId: targetOwner.pluginId, app: dispatchTarget.targetSession.app }) !== null && isWorkspaceClipboardAction(addressed, targetOwner);
  if (clipboard && clipboardWindowIsCurrent?.() === false) return refuse("owner-mismatch", "clipboard command outlived its original window");
  const dropped = takePastedMediaV1((addressed.args as Readonly<Record<string, unknown>> | null | undefined)?.[DROPPED_FILE_ARG]) ?? [];
  const heldVerb = addressed.commandAddress?.commandId ?? addressed.action;
  const heldApp = dispatchTarget.targetSession.app;
  const heldKind = [...(heldApp.commands ?? []), ...(heldApp.actions ?? []), ...heldApp.windowKinds.flatMap((kind) => resolveWindowActions(heldApp, kind))].find((candidate) => candidate.id === heldVerb)?.kind;
  const attachment = attachmentHoldingV1(dispatchTarget.targetSession.pluginId, dispatchTarget.targetSession.instanceId, heldKind, dropped.length > 0);
  if (attachment !== undefined) {
    const presented = actionOrigin?.document === null && isCurrentDialogOrigin(actionOrigin);
    await attachment;
    if (presented) {
      actionOrigin = captureDialogOrigin(session);
      primaryActionOwner = captureEffectOwner(session, actionOrigin, entry.provenance.inputSeq);
    }
  }
  const dropPort = dropped.length === 0 ? undefined : fileDropPortV1(dispatchTarget.targetSession.app, dropped[0]!);
  if (dropped.length > 0 && (dropPort?.action !== addressed.action || (dropped.length > 1 && dropPort.maximumSetBytes === undefined) || !dropped.every((file) => acceptsDroppedFileV1(dropPort.accept, file)))) return refuse("undeclared-action", `${addressed.action}: takes no dropped ${dropped.map((file) => file.name).join(", ")}`);
  if (picksDroppedFileV1(dispatchTarget.targetSession.app, addressed.action)) holdDroppedPickV1(dispatchTarget.targetSession.instanceId, dropped[0]);
  if (dropPort !== undefined && dropPort.picked !== true) {
    const releaseImport = sessionWorkRef.current.begin(dispatchTarget.targetSession.pluginId, dispatchTarget.targetSession.instanceId, "typed-operation");
    try {
      await applyHostEffects([droppedFileImportEffectV1(dropPort, dropped)], dispatchTarget.targetSession, undefined, captureEffectOwner(dispatchTarget.targetSession, actionOrigin, entry.provenance.inputSeq));
    } finally {
      releaseImport();
    }
    return applied();
  }
  const retainedFragment = clipboard ? clipboardFragmentRef.current : undefined;
  let systemText: string | undefined;
  let pasted = dropped.length === 0 ? addressed : { ...addressed, args: Object.fromEntries(Object.entries((addressed.args ?? {}) as Readonly<Record<string, unknown>>).filter(([key]) => key !== DROPPED_FILE_ARG)) };
  if (clipboard && addressed.action === "paste") {
    const carried = (addressed.args !== null && typeof addressed.args === "object" ? addressed.args : {}) as Readonly<Record<string, unknown>>;
    const ports = mediaClipboardPortsV1(dispatchTarget.targetSession.app);
    const userPaste = entry.provenance.origin === "user" || entry.provenance.origin === "gesture";
    const owner = captureEffectOwner(dispatchTarget.targetSession, actionOrigin, entry.provenance.inputSeq);
    const window = dispatchTarget.hostWindowId;
    const originalWindow = window !== undefined && core.mountedWindowIdsRef.current.has(window) ? window : undefined;
    const current = () => isCurrentEffectOwner(owner) && clipboardWindowIsCurrent?.() !== false
      && (originalWindow === undefined || core.mountedWindowIdsRef.current.has(originalWindow));
    const notify = (notice: MediaClipboardNoticeV1) => showTransientNoticeRef.current(mediaClipboardNoticeTextV1(notice, uiLocaleRef.current), "warning", mediaClipboardNoticeCodeV1(notice));
    let files = takePastedMediaV1(carried[SYSTEM_MEDIA_ARG]);
    let text = typeof carried.systemText === "string" ? carried.systemText : undefined;
    if (files === undefined && text === undefined && carried.fragment === undefined) {
      if (ports.length === 0) {
        const read = await readOwnedSystemClipboardText(current);
        if (read.kind === "stale") return refuse("owner-mismatch", "clipboard read outlived its original document or window");
        systemText = read.text;
      } else if (userPaste && await settledSystemClipboardPublication()) {
        const read = await readClipboardMediaV1();
        if (!current()) return refuse("owner-mismatch", "clipboard read outlived its original document or window");
        if (read.kind === "refused") notify(read.reason);
        else {
          files = read.files;
          text = systemText = read.text;
        }
      }
    }
    if (text !== undefined && ports.some((port) => port.mimeTypes.includes(SVG_MEDIA_TYPE_V1)) && isSvgMarkupV1(text) && exceedsCommandWireV1(dispatchTarget.targetSession.pluginId, text)) {
      files = [new File([text], "pasted.svg", { type: SVG_MEDIA_TYPE_V1 })];
      text = systemText = undefined;
    }
    if (files !== undefined && !mediaPasteTakesTextV1(ports, fragmentTextLane(retainedFragment), text, files.length, retainedFragment !== undefined)) {
      const routed = await routeMediaFilesV1(ports, files);
      if (!current()) return refuse("owner-mismatch", "clipboard read outlived its original document or window");
      for (const { file, maximumBytes } of routed.refused) showTransientNoticeRef.current(documentTransferNoticeTextV1("import-size-limit", file.name, uiLocaleRef.current, maximumBytes), "warning", MEDIA_SIZE_REFUSED_CODE_V1);
      if (routed.groups.length === 0 && routed.refused.length === 0) {
        notify("paste-type");
        return applied();
      }
      for (const { name } of routed.unrouted) showTransientNoticeRef.current(documentTransferNoticeTextV1("action-file-failed", name, uiLocaleRef.current), "warning", "shell.documentTransfer.action-file-failed");
      if (routed.groups.length === 0) return applied();
      const place = carried[SYSTEM_MEDIA_PLACE_ARG] as DroppedPointV1 | undefined;
      const point = place ?? pasteSurfacePointV1(originalWindow);
      const single = routed.groups.filter((entry) => entry.port.maximumCount === undefined).flatMap((entry) => entry.files.map((file) => ({ file, port: entry.port })));
      const steps = place !== undefined
        ? single.map((entry) => ({ kind: "import" as const, file: entry.file, args: place }))
        : await planDroppedFilesV1(single.map((entry) => entry.file), point, droppedSizeV1, ports.some((port) => port.mimeTypes.includes(SVG_MEDIA_TYPE_V1)) && !ports.some((port) => naturalFileActionV1(dispatchTarget.targetSession.app, port.action) !== null), commandWireMarkupBytesV1(dispatchTarget.targetSession.pluginId));
      const imports = [
        ...routed.groups.filter((entry) => entry.port.maximumCount !== undefined).map((entry) => ({ port: entry.port, files: entry.files, args: point })),
        ...steps.flatMap((step) => step.kind === "import" ? [{ port: single.find((entry) => entry.file === step.file)!.port, files: [step.file], args: step.args }] : []),
      ];
      for (const { port, files: group, args } of imports) {
        if (!current()) return refuse("owner-mismatch", "clipboard read outlived its original document or window");
        await applyHostEffects([pastedMediaImportEffectV1(port, group, args)], dispatchTarget.targetSession, undefined, owner);
      }
      const markup = steps.find((step) => step.kind === "paste");
      if (markup === undefined) return applied();
      if (!current()) return refuse("owner-mismatch", "clipboard read outlived its original document or window");
      const { [SYSTEM_MEDIA_ARG]: _media, [SYSTEM_MEDIA_PLACE_ARG]: _place, systemText: _text, ...base } = carried;
      const [first, ...more] = markup.texts;
      pasted = { ...addressed, args: { ...base, fragment: externalTextFragment(first!, more), ...(markup.position === undefined ? {} : { position: markup.position, anchor: markup.anchor }) } };
    }
  }
  const action = clipboard ? pasteActionWithRetainedFragment(pasted, retainedFragment, systemText) : pasted;
  if (clipboard && action.action === "paste" && exceedsCommandWireV1(dispatchTarget.targetSession.pluginId, JSON.stringify(action.args ?? null))) {
    showTransientNoticeRef.current(documentTransferNoticeTextV1("paste-command-limit", "", uiLocaleRef.current), "warning", documentTransferNoticeCodeV1("paste-command-limit"));
    return applied();
  }
  if (hostMode && action.action === "spawnApp" && action.controllerId === hostControllerId) {
    const args = action.args as { pluginId?: unknown; appId?: unknown; x?: unknown; y?: unknown } | undefined;
    const target = dispatchTarget.targetSession;
    const actor = core.directBrowserActorForSession(target);
    if (actor !== null) {
      if (typeof args?.pluginId !== "string" || typeof args.appId !== "string" || !args.pluginId || !args.appId
        || typeof args.x !== "number" || !Number.isFinite(args.x) || typeof args.y !== "number" || !Number.isFinite(args.y)
        || !core.catalog.plugins.some(row => row.pluginId === args.pluginId) || !appOwnsCommand(target.app, "setAppRegistrations")) return refuse("undeclared-action", "spawnApp: invalid catalogue app");
      const pluginId = args.pluginId, appId = args.appId;
      const owner = captureEffectOwner(target, actionOrigin, entry.provenance.inputSeq);
      const spaceId = core.openSpaceIdRef.current, epoch = core.openSpaceEpochRef.current, userId = identityRef.current?.userId;
      const current = (): boolean => isCurrentEffectOwner(owner) && actor.current() && core.openSpaceIdRef.current === spaceId
        && core.openSpaceEpochRef.current === epoch && identityRef.current?.userId === userId;
      if (!spaceId || spaceId === "demo" || userId === undefined || !current()) return refuse("owner-mismatch", "spawnApp: Studio owner is not current");
      try {
        const ready = await prepareWorkflowPluginV1(pluginId, current,
          () => core.loadedPluginsRef.current.some(row => row.handle.pluginId === pluginId),
          id => core.activateOnDemand({ kind: "plugin", pluginId: id }),
          async () => {
            const app = core.loadedPluginsRef.current.find(row => row.handle.pluginId === pluginId)?.manifest.apps.find(row => row.id === appId);
            if (!app || !current()) return false;
            const result = await core.dispatchDirectBrowserActorCommand(actor, {
              address: { owner: { app: { pluginId: invocationPluginIdV1(target.pluginId), appId: target.app.id } }, commandId: "setAppRegistrations" },
              arguments: { json: JSON.stringify([{ pluginId, app }]) },
            }, core.resolvedTargetViewState(target), entry.provenance.inputSeq);
            return result.outcome === "guest-applied";
          });
        if (!ready) return refuse(current() ? "undeclared-action" : "owner-mismatch", "spawnApp: catalogue app is unavailable");
      } catch (error) { return refuse(current() ? "dispatch-failed" : "owner-mismatch", String(error)); }
    }
  }
  const verb = programVerbV1(action);
  if (loadsOutsideEffectsV1(action.controllerId, verb) && refusesAgentDirectLoadV1(dispatchTarget.targetSession.pluginId, dispatchTarget.targetSession.instanceId, entry.provenance.inputSeq, () => showTransientNoticeRef.current(agentReplacementExpiredTextV1(uiLocaleRef.current), "warning"))) {
    showTransientNoticeRef.current(agentReplacementHeldTextV1(uiLocaleRef.current), "warning");
    return refuse("not-applied", "approval.required", true);
  }
  if (shellPerformsDocumentTransferV1(action, { pluginId: dispatchTarget.targetSession.pluginId, app: dispatchTarget.targetSession.app })) {
    void (verb === EXPORT_ARTIFACT_DOCUMENT_ACTION_ID ? core.documentTransferRef.current.exportDocumentArchive() : core.documentTransferRef.current.importDocumentArchive());
    return applied();
  }
  if (shellPerformsNaturalFileTransferV1(action, { pluginId: dispatchTarget.targetSession.pluginId, app: dispatchTarget.targetSession.app })) {
    performShellOwnedTransferV1(verb, core.documentTransferRef.current, action.args);
    return applied();
  }
  if (!action.commandAddress) {
    if (isDeclaredSurfaceCancelAction(action.action)) {
      const aborted = abortExtensionRequestsForActor(`${session.pluginId}:${session.instanceId}`, `cancelled by ${action.action}`);
    }

    if (action.action === FOCUS_WINDOW_ACTION_ID) return handleFocusWindowAction({ action, session, core, refuse, applied });
    if (action.action === FOCUS_ROW_CONTROL_ACTION_ID) return handleFocusRowControlAction({ action, core, refuse, applied });
    if (action.action === NODE_GRAPH_FIT_ACTION_ID) return handleFitGraphAction({ action, core, refuse, applied });
    if (action.action === START_INTRODUCTION_ACTION_ID) {
      dispatch({ type: "SET_INTRODUCTION_STEP", value: 0 });
      return applied();
    }

    if (action.action === START_TUTORIAL_ACTION_ID) {
      const args = typeof action.args === "object" && action.args != null ? (action.args as { tutorialId?: unknown }) : {};
      if (typeof args.tutorialId === "string") startTutorialRef.current(args.tutorialId);
      return applied();
    }
    if (action.action === RECORD_TUTORIAL_ACTION_ID) {
      toggleTutorialRecordingRef.current();
      return applied();
    }

    if (tutorialPlayingRef.current && !tutorialDrivenRef.current.active) {
      dispatch({ type: "SET_TUTORIAL_PLAYING", value: false });
      dispatch({ type: "SET_TUTORIAL_DEVIATED", value: true });
    }

    if (tutorialRecordingRef.current && !tutorialDrivenRef.current.active) {
      if (!TUTORIAL_RECORDING_EXCLUDED_ACTION_IDS.has(action.action)) {
        tutorialRecorderRef.current?.recordEvent({ kind: "action", action: action.action, args: action.args as Record<string, unknown> | undefined });
      }
    }

    if (action.action === NOTE_WORLD_NAVIGATION_ACTION_ID) {
      return handleWorldNavigationAction({ extraWindowInstancesRef, completeIntroductionInteraction, session, action, applied });
    }

    if (action.action === SET_ACTIVE_UTILITY_ACTION_ID) {
      return await handleSetActiveUtilityAction({ activeWindowIdRef, activeUtilityByWindowIdRef, writeUtilityRegister, activeToolIdRef, completeIntroductionInteraction, loadedPlugins, uiLocaleRef, uiTerminologyRef, spawnedIdsRef, applyHistoryPatch, applyLeftoverInteractionView, isCurrentEffectOwner, applyHostEffects, action, refuse, programOfWindow, entry, primaryActionOwner, applied });
    }

    if (action.action === SET_ACTIVE_TOOL_ACTION_ID) {
      return await handleSetActiveToolAction({ activeToolIdRef, writeToolRegister, completeIntroductionInteraction, activeWindowIdRef, loadedPlugins, uiLocaleRef, uiTerminologyRef, activeUtilityByWindowIdRef, spawnedIdsRef, applyHistoryPatch, applyLeftoverInteractionView, isCurrentEffectOwner, applyHostEffects, action, refuse, programOfWindow, entry, primaryActionOwner, applied });
    }

    completeIntroductionInteraction((interaction) => interaction.on.kind === "action" && interaction.on.id === action.action);

    if (action.controllerId === FRAMEWORK_SURFACE_CONTROLLER_ID) {
      const body = (action.args as { readonly body?: unknown } | undefined)?.body;
      if (action.action === "reload") window.location.reload();
      else if (action.action === "retry" && typeof body === "string" && session) {
        askSurfaceAnewV1(body);
        core.uiRefreshCacheRef.current.delete(`window:${body}`);
        core.uiRefreshCacheRef.current.delete(`panel:${body}`);
        void core.refreshUiRef.current?.(session, { kind: "full" })?.catch(logUnlessRetiredV1("[os-shell] retrying the view failed"));
      } else return refuse("undeclared-action", `surface: ${action.action}`);
      return applied();
    }

    if (action.controllerId === FRAMEWORK_CHECKIN_CONTROLLER_ID) {
      if (action.action !== "submit") return refuse("undeclared-action", `check-in: ${action.action}`);
      dispatchCheckpointRef.current(checkinSubmitMessageV1(action.args));
      return applied();
    }

    if (action.controllerId === FRAMEWORK_SYNC_CONTROLLER_ID) {
      return handleSyncCardAction({ dispatch, browseSyncBackbonePath, syncCardKind, syncDraftPath, attachSyncTarget, detachSyncBackbone, action, applied, refuse });
    }

    if (hostMode && action.action === "spawnApp" && action.controllerId !== hostControllerId) {
      const pluginId = typeof action.args === "object" && action.args != null && "pluginId" in action.args ? String((action.args as { pluginId?: string }).pluginId ?? "") : "";
      const program = spacePrograms.find((entry) => entry.pluginId === pluginId);
      if (!program) return refuse("undeclared-action", `spawnApp: no program "${pluginId}"`);
      void spawnProgram(program);
      return applied();
    }

    if (action.action === "setActivePanelTab" && (action.controllerId === session.app.controllerId || (hostMode && action.controllerId === hostControllerId))) {
      return handleSetActivePanelTabAction({ hostApp, updateSpacePanel, mobile, dispatch, session, action, refuse, applied });
    }
  }

  const { targetSession, hostWindowId, targetSpawnedId, targetContributor } = dispatchTarget;
  if (action.controllerId.startsWith("contributor:") && !targetContributor) return refuse("owner-mismatch", "extension actor lease is no longer mounted");
  let directBrowserActor: ReturnType<typeof directBrowserActorForSession>;
  try {
    directBrowserActor = directBrowserActorForSession(targetSession);
  } catch (error) {
    const outcome = refuse(browserActorActionRefusalReasonV1(error) ?? "owner-mismatch", String(error instanceof Error ? error.message : error));
    if (propagateFailure) throw error;
    return outcome;
  }
  if (action.action === "undo" || action.action === "redo") await quiesceSessionWorkV1(() => core.sessionWorkRef.current.pending(targetSession.pluginId, targetSession.instanceId), { budgetMs: HISTORY_WAITS_FOR_EDITS_MS, pollMs: 15 });
  const spokenHistory = historyAnnouncementV1(action.action, uiLocale);
  if (spokenHistory && historyStepBlockV1(programHistoryProjectionV1(historyStore.get(), programHistoryKeyV1(targetSession), EMPTY_SHELL_HISTORY_PROJECTION_V1), action.action === "redo" ? "redo" : "undo") === null) announceV1(spokenHistory);
  const historyCommand = action.commandAddress && declaredProgramCommandV1(action, { pluginId: targetSession.pluginId, app: targetSession.app });
  const undoOutcome = !action.commandAddress || (historyCommand && programVerbV1(action) === "undo") ? routeRemoteUndo({ inferenceHistoryByRuntimeKeyRef, openDocumentSessionsRef, historyCanUndo: core.focusedHistoryV1().canUndo, localHistoryOrderRef, verifiedSessionAuthorityRef, ensureBackboneWorker, say: (text) => showTransientNoticeRef.current(text[uiLocaleRef.current.startsWith("de") ? "de" : "en"], "info"), action: { ...action, action: programVerbV1(action) }, targetSession, documentActorOwnsHistory: directBrowserActor !== null, refuse, applied }) : undefined;
  if (undoOutcome !== undefined) return undoOutcome;
  if (requiredOperationOwner !== undefined && !typedOperationCancellationOwnerIsCurrentV1(requiredOperationOwner.session, targetSession, isCurrentEffectOwner(requiredOperationOwner))) {
    return refuse("owner-mismatch", "typed operation owner is no longer current");
  }
  const plugin = loadedPlugins.find((entry) => entry.handle.pluginId === targetSession.pluginId)?.handle;
  if (!plugin) return refuse("dispatch-failed", `no loaded program for "${targetSession.pluginId}"`);
  if (dropForSealedInstance(plugin, targetSession, "action", action.action)) return refuse("instance-sealed", `${targetSession.pluginId}#${targetSession.instanceId}`);
  const actionOwner = captureEffectOwner(targetSession, actionOrigin, entry.provenance.inputSeq);
  if (!isCurrentEffectOwner(actionOwner)) {
    return refuse("owner-mismatch", `effect owner is not current: target ${targetSession.pluginId}#${targetSession.instanceId}, primary ${core.shellStateRef.current.pluginRuntime.session?.pluginId}#${core.shellStateRef.current.pluginRuntime.session?.instanceId}, spawned ${JSON.stringify((panel?.spawnedApps ?? []).map((entry) => `${entry.id}:${entry.instanceId}`))}`);
  }

  if (verb === EXPORT_MEDIA_FILE_ACTION_ID || verb === EXPORT_SNAPSHOT_FILE_ACTION_ID) {
    if (action.commandAddress && declaredProgramCommandV1(action, { pluginId: targetSession.pluginId, app: targetSession.app })?.kind !== "shell") return refuse("undeclared-action", "media export command is not owned by the active app");
    if (action.controllerId !== targetSession.app.controllerId) return refuse("owner-mismatch", "media export controller is not current");
    await core.documentTransferRef.current.exportMediaFile(targetSession, () => isCurrentEffectOwner(actionOwner), verb);
    return applied();
  }

  const targetSpawned = targetSpawnedId === null ? undefined : panel?.spawnedApps.find(entry => entry.id === targetSpawnedId);
  const targetWorkspace = targetSpawned ? core.spawnedWorkspacesRef.current.read(targetSpawned) : undefined;
  if (targetSpawnedId !== null && !targetWorkspace) return refuse("view-state-unresolved", `spawned workspace=${targetSpawnedId}`);
  const { baseDispatchViewState, dispatchWindowId: namedWindowId, dispatchExtraInstances } = targetContributor
    ? { baseDispatchViewState: targetSession.viewState, dispatchWindowId: "extension", dispatchExtraInstances: [{ id: "extension", windowKindId: targetSession.viewState.activeWindowKindId! }] }
    : buildDispatchViewState({ spawnedIdsRef, extraWindowInstancesRef, applyLeftoverInteractionView, uiLocale, uiTerminology, identityRef, activeUtilityByWindowIdRef, activeWindowIdRef: dispatchFocus, mountedWindowIds: core.mountedWindowIdsRef.current, hostWindowId, targetSpawnedId, targetSession, action, spawnedWindows: targetWorkspace?.windows ?? null });
  const windowless = windowlessInputV1({ action: action.action, commandAddressed: action.commandAddress !== undefined, contributor: targetContributor !== undefined, windowKinds: targetSession.app.windowKinds.length, openWindows: baseDispatchViewState.windowInstances?.length ?? 0 });
  if (windowless !== "send") return windowless === "drop" ? applied() : refuse("view-state-unresolved", "no window is open");
  const requestedWindowId = targetContributor ? namedWindowId : presentWindowIdV1(namedWindowId, baseDispatchViewState.windowInstances ?? [], baseDispatchViewState.focusedWindowId);
  const dispatchWindowId = action.action !== TOOL_RUN_START_ACTION_ID ? requestedWindowId : toolRunStartWindowV1({
    app: targetSession.app,
    toolId: (action.args as { readonly toolId?: unknown } | undefined)?.toolId,
    activeUtilityId: requestedWindowId === undefined ? undefined : baseDispatchViewState.activeUtilityByWindowId?.[requestedWindowId],
    activeToolId: activeToolIdRef.current,
    windows: baseDispatchViewState.windowInstances ?? [],
    requested: requestedWindowId,
    held: toolRunWindowsOfV1(plugin, targetSession.instanceId),
  });
  const retainedViewState = hostArmedViewContext(baseDispatchViewState, activeToolIdRef.current, dispatchWindowId);
  const resolvedDispatchViewState = action.callerViewState && retainedViewState
    ? ownedCallerViewContextV1(action.callerViewState, retainedViewState, targetSpawnedId, spawnedIdsRef.current)
    : retainedViewState;
  if (!resolvedDispatchViewState) {
    return refuse("view-state-unresolved", `window=${dispatchWindowId ?? ""}`);
  }
  let dispatchViewState: typeof resolvedDispatchViewState;
  try {
    dispatchViewState = withMountedScenePagingV1(resolvedDispatchViewState, targetSession.app.windowKinds);
  } catch (error) {
    return refuse("dispatch-failed", String(error));
  }
  const undeclared = undeclaredActionDiagnostic(targetSession.app.id, action.action, targetSession.app.windowKinds, (baseDispatchViewState.windowInstances ?? []).find((instance) => instance.id === dispatchWindowId)?.windowKindId ?? null, targetSession.app.actions ?? []);
  const command = action.commandAddress ? declaredProgramCommandV1(action, { pluginId: targetSession.pluginId, app: targetSession.app }) : null;
  if (action.commandAddress && (!command || !plugin.handleCommand)) return refuse("undeclared-action", "command owner or typed command port is unavailable");
  if (!action.commandAddress && undeclared && !frameworkOwnsExampleSwitch(targetSession.app.role, action.action)) {
    if (!UNOWNED_WORLD_GESTURE_ACTION_IDS_V1.has(action.action)) console.error(undeclared.message, undeclared);
    return refuse("undeclared-action", undeclared.message);
  }
  const viewOnly = isViewOnlyV1(plugin, targetSession.instanceId);
  if ((viewOnly || targetSession.app.role === "viewer") && (command?.kind === "mutation" || targetSession.app.windowKinds.some((kind) => resolveWindowActions(targetSession.app, kind).some((entry) => entry.id === action.action && entry.kind === "mutation")))) {
    core.showTransientNotice(viewOnly ? documentTooLargeLabelV1("refused", "", uiLocale) : viewerReadOnlyNoticeText(uiLocale), "info", SURFACE_FAULT_CODES.ViewerReadOnly);
    return refuse("viewer-read-only", undefined, true);
  }


  if (verb === "openImportSnapshot") {
    void requestFileOpen("application/json,.json", "text", false)
      .then(async (opened) => {
        if (!opened[0]) return;
        onAction({ controllerId: action.controllerId, action: "importSnapshot", args: { payload: opened[0].contents, name: opened[0].name }, provenance: { ...entry.provenance, origin: "user", causedBy: entry.provenance.inputSeq } });
      })
      .catch((error) => undefined);
    return applied();
  }
  const execute = async (action: ShellInputActionV1, expectedDocumentRevision?: string, stagedSignal?: AbortSignal) => {
    if (stagedSignal?.aborted) throw stagedSignal.reason??new Error("staging.cancelled");
    const stagedLifecycle=stagedSignal?{...(lifecycle?.taskTitle === undefined ? {} : {taskTitle:lifecycle.taskTitle}),started:(operation:import("@semio-tech/framework").ActionOperationControlV1)=>{lifecycle?.started(operation);if(stagedSignal.aborted)void operation.cancel();else stagedSignal.addEventListener("abort",()=>{void operation.cancel();},{once:true});}}:lifecycle;
    const loadOperation = operationDocumentCancellationTargetV1(action, targetSession.instanceId);
    if (loadOperation !== undefined) {
      const result = await core.operationDocumentLoads.cancel(targetSession.pluginId, loadOperation, () => isCurrentEffectOwner(actionOwner));
      if (result !== undefined) {
        if (!isCurrentEffectOwner(actionOwner)) return refuse("owner-mismatch", "typed operation owner is no longer current");
        if (result === "cancelled") return applied();
        const code = OPERATION_ALREADY_FINISHED_CODE_V1;
        const notice = appFaultNoticeV1({ code, severity: "info" }, targetSession.app, uiTerminologyRef.current);
        if (notice !== null) showTransientNoticeRef.current(notice.text, notice.kind, notice.code);
        return refuse("not-applied", code, notice !== null);
      }
    }
    const loadGate = core.documentLoadGateRef.current;
    if (loadGate.loading(targetSession.pluginId, targetSession.instanceId)) {
      if (verb === TIME_TRAVEL_VERBS.cancelReplay) loadGate.markCancelling(targetSession.pluginId, targetSession.instanceId);
      const declaredKind = command?.kind ?? targetSession.app.windowKinds.flatMap((kind) => resolveWindowActions(targetSession.app, kind)).find((candidate) => candidate.id === action.action)?.kind;
      const waits = documentLoadWaitPolicyV1(verb, declaredKind, NOTE_SHELL_COMMAND_ACTION_ID, entry.provenance.origin);
      if (waits === "drop") return applied();
      if (waits === "defer" && await loadGate.settled(targetSession.pluginId, targetSession.instanceId, stagedSignal) === "queue-full") return refuse("queue-full", DOCUMENT_LOADING_CODE_V1);
    }
    if (!isCurrentEffectOwner(actionOwner) || !isCurrentDialogOrigin(actionOrigin) || uiLocaleRef.current !== uiLocale) return refuse("owner-mismatch", "staged action scope retired");
    let actor = directBrowserActor;
    if (actor === null) {
      try {
        actor = directBrowserActorForSession(targetSession);
      } catch (error) {
        const outcome = refuse(browserActorActionRefusalReasonV1(error) ?? "owner-mismatch", String(error instanceof Error ? error.message : error));
        if (propagateFailure || expectedDocumentRevision !== undefined) throw error;
        return outcome;
      }
    }
    const directOutcome = await dispatchDirectBrowserActorAction({ dispatchDirectBrowserActorCommand, uiTerminologyRef, directBrowserActor: actor, targetSession, dispatchViewState, action, dispatchExtraInstances, dispatchWindowId, expectedDocumentRevision, inputSeq: entry.provenance.inputSeq, inputOrigin: entry.provenance.origin, applied, refusalReasonForError, core, refuse, operationLifecycle: { lifecycle: stagedLifecycle, current: () => actor !== null && actor.current() && isCurrentEffectOwner(actionOwner), cancel: operation => onAction(typedOperationCancellationActionV1(action, operation), actionOrigin!, false, undefined, actionOwner) }, propagateFailure: expectedDocumentRevision === undefined ? propagateFailure : true });
    const outcome = directOutcome ?? await dispatchProgramAction({ sessionWorkRef, isCurrentEffectOwner, applyHistoryPatch, applyLeftoverInteractionView, historyStore, refreshHistorySnapshot, applyHostEffects, observeLocalInteraction, awaitOperationSettle, uiTerminologyRef, uiLocale, dropForSealedInstance, dropForRetiredInstance, targetSession, plugin, dispatchViewState, action, dispatchExtraInstances, dispatchWindowId, expectedDocumentRevision, entry, actionOwner, lifecycle: stagedLifecycle, onAction, actionOrigin, hostWindowId, core, applied, refuse, refusalReasonForError, propagateFailure: expectedDocumentRevision === undefined ? propagateFailure : true });
    if (heldKind === "view" && outcome.kind === "applied") keptWindowConfigsV1.touch(plugin, targetSession.instanceId, () => resolveRuntimeKeyV1(core.openDocumentSessionsRef.current, targetSession));
    if (verb === SET_ACTIVE_EXAMPLE_ACTION_ID && outcome.kind === "applied") {
      const currentSession = core.shellStateRef.current.pluginRuntime.session;
      const currentPanel = hostMode && currentSession ? parsePanelState(currentSession.viewState) : null;
      const active = shellDialogSessionIsCurrentV1(targetSession, currentSession) || currentPanel?.spawnedApps.some((entry) =>
        entry.pluginId === targetSession.pluginId && entry.instanceId === targetSession.instanceId && entry.appId === targetSession.app.id);
      if (!active || core.loadedPluginsRef.current.find((entry) => entry.handle.pluginId === targetSession.pluginId)?.handle !== plugin) return outcome;
      const key = programHistoryKeyV1(targetSession);
      const liveFocus = currentPanel?.spawnedApps.find((entry) => entry.id === currentPanel.activeSpawnedId) ?? currentSession;
      const focused = key === core.focusedExampleProgramRef.current && key === programHistoryKeyV1(liveFocus);
      const memory = core.committedExamplesByProgramRef.current;
      const selection = exampleSelectionAfterInputV1({ ...action, action: verb }, outcome, memory.get(key), resolveBootExampleId("", exampleOptionsRef.current, defaults.exampleId), focused);
      if (selection) {
        core.exampleBeforePickByProgramRef.current.set(key, memory.get(key)?.exampleId ?? resolveBootExampleId("", exampleOptionsRef.current, defaults.exampleId));
        memory.set(key, selection.memory);
        if (selection.visibleExampleId !== undefined) dispatch({ type: "SET_ACTIVE_EXAMPLE_ID", value: offeredVisibleExampleIdV1(selection.visibleExampleId, exampleOptionsRef.current) });
      }
    }
    return outcome;
  };
  const windowKindId=dispatchViewState.windowInstances?.find(instance=>instance.id===dispatchWindowId)?.windowKindId;
  const windowKind=targetSession.app.windowKinds.find(kind=>kind.id===windowKindId);
  const staged=windowKind?resolveWindowActions(targetSession.app,windowKind).find(declaration=>declaration.id===action.action)?.staging:undefined;
  if (!staged) return execute(action);
  if (!dispatchWindowId || uiLocale!=="en"&&uiLocale!=="de") return refuse("view-state-unresolved","staging requires an explicit window and language");
  const sourceOwner=core.localSourceOwnerRef.current;
  if (!sourceOwner?.active || sourceOwner.identity.pluginId!==targetSession.pluginId || sourceOwner.identity.appId!==targetSession.app.id || sourceOwner.identity.sessionInstanceId!==targetSession.instanceId) return refuse("owner-mismatch","staged source document is not owned");
  const revisionSource=core.localSourceRevisions.acquire(sourceOwner,plugin);
  if (!revisionSource) return refuse("owner-mismatch","staged source revision is not owned");
  if (!revisionSource.read(sourceOwner,plugin)) await observeLocalInteraction({plugin,instanceId:targetSession.instanceId});
  const originalRevision=revisionSource.read(sourceOwner,plugin);
  if (!originalRevision) return refuse("catching-up","staged document revision is pending");
  const key="framework.staging."+dispatchWindowId,surface=String(targetSession.instanceId)+":"+key;
  let committed: InputOutcomeV1|undefined;
  const result=await core.stagedActions.open({
    owner:{token:{action:action.action,window:dispatchWindowId,generation:"0",revision:originalRevision.documentRevision},locale:uiLocale,controllerId:action.controllerId},
    surface,
    current:()=>sourceOwner.active&&isCurrentEffectOwner(actionOwner)&&isCurrentDialogOrigin(actionOrigin)&&uiLocaleRef.current===uiLocale,
    revision:()=>revisionSource.read(sourceOwner,plugin)?.documentRevision??null,
    subscribe:listener=>revisionSource.subscribe(listener),
    query:async(request,signal)=>{
      const response=await plugin.refreshUi(targetSession.instanceId,{viewState:dispatchViewState,forms:[{key,bodyKey:staged.bodyKey,contextWindowId:dispatchWindowId,stagedRequest:request}]},{signal});
      const target=response.forms?.find(target=>target.key===key);
      if (!target) throw new Error("staging.surface-unpublished");
      const lease=plugin.acquireOwnedUiSurface(targetSession.instanceId,target);
      if (!lease) throw new Error("staging.surface-unowned");
      if (signal.aborted) { await lease.close(); throw new Error("staging.cancelled"); }
      return lease;
    },
    execute:async(args,revision,signal)=>{
      const outcome=await execute({...action,args},revision,signal);
      if (outcome.kind==="superseded") throw new Error("staging.superseded");
      if (outcome.kind!=="applied") throw new Error(outcome.detail??outcome.reason);
      committed=outcome;
    },
  },typeof action.args==="object"&&action.args!==null&&!Array.isArray(action.args)?action.args as import("@semio-tech/framework/manifest/staging").StagedArgs:{});
  return result==="executed"&&committed?committed:refuse("not-applied","staged action cancelled",true,undefined,"discard");
}
