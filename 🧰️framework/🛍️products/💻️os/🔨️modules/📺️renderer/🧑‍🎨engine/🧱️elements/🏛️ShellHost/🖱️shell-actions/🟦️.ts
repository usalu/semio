/** 🖱️ `onAction`, shell command notes, the stable action and intent callbacks and the browser actor intent.
 *
 * 🧱️ Child hook module of {@link ../🟦️.tsx | ShellHost}: `useShellActions` runs the original statements in order and returns the bindings later hooks and the render read; the parent merges them into the shared core object.
 */

import { readViteSEnv } from "../🔐️identity-binding/🟦️.ts";
import { toolClickInTurnV1 } from "../🎯️requested-utility/🙋️author-choice/🟦️.ts";
import { issueShellInputV1 } from "../🚧️agent-replacement-guard/🟦️";
import { type ShellDialogOriginV1 } from "../🗨️dialog-origin/🟦️.ts";
import { beginActiveInput } from "../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { dispatchProgramKey, resolveDispatchTarget } from "./🧭️input-funnel/🎯️dispatch-target-and-view-state/🟦️.ts";
import { declaredProgramCommandV1, withDeclaredCommandAddressV1 } from "../📨️program-invocation/🟦️.ts";
import { useCallback, useEffect, useRef, useState, useMemo } from "../../⚛️react-port/🟦️.ts";
// #region 🔌️Adapters
import {
  type ActionDispatchLifecycleV1,
  type ActionDescriptor,
  SemioFaultError,
  SURFACE_FAULT_CODES,
  CLEAR_SELECTION_ACTION_ID,
  panelTabKindId,
  RECORD_TUTORIAL_ACTION_ID,
  resolveUiDirtyScope,
  resolveWindowActions,
  SET_ACTIVE_TOOL_ACTION_ID,
  SET_ACTIVE_UTILITY_ACTION_ID,
  EXPORT_ARTIFACT_DOCUMENT_ACTION_ID,
  IMPORT_ARTIFACT_DOCUMENT_ACTION_ID,
  OPEN_ARTIFACT_FILE_ACTION_ID,
  SAVE_ARTIFACT_FILE_ACTION_ID,
  START_INTRODUCTION_ACTION_ID,
  START_TUTORIAL_ACTION_ID,
  windowElementId,
  hostArmedViewContext,
  panelViewContext,
  windowViewContext
} from "@semio-tech/framework";
import {
  programHistoryKeyV1,
  programHistoryProjectionV1,
  spawnedProgramViewStateV1,
  guestActiveUtilityByWindowIdV1,
  guestWindowIdV1,
  spawnedIdOfWindowInstanceV1
} from "../🪟️spawned-program/🟦️.ts";
import {
  causalOrderKeyV1,
  expectedGenerationFromArgsV1,
  INPUT_IDENTITY_SETTLE_BOUND_MS_V1,
  inputActionWindowV1,
  inputActionWithWindowV1,
  inputAppliedV1,
  inputAwaitsHubIdentityV1,
  inputCommitReceiptV1,
  inputDiagnosticV1,
  inputIdentitySettleNoticeTextV1,
  inputRefusalNoticeTextV1,
  inputRefusalNotifiesV1,
  inputRefusalTextV1,
  inputRefusedV1,
  resolveUtilityActivationV1,
  type InputCommitReceiptV1,
  type InputDiagnosticV1,
  type InputDraftDispositionV1,
  type InputOutcomeV1,
  type InputRefusalReasonV1,
  type ShellInputActionV1
} from "../🎯️input-ledger/🟦️.ts";
import { choiceAfterOpeningV1, createHeldReportsV1, documentStateReportV1, documentWaitingReportV1, calmBeforeCameraV1, toldWhenDroppedV1, QUIET_AFTER_LOAD_MS_V1, createOpeningInputGateV1, heldForOpeningV1, documentSwitchAdmissionV1, documentSwitchTextV1, withDocumentSwitchCancellationV1 } from "../🔀️document-switch/🟦️.ts";
import { shellBrowserDocumentsV1 } from "../../📚️DocumentLibrary/🪝️shell/🟦️.tsx";
import { documentLibraryTextV1 } from "../../📚️DocumentLibrary/🟦️.tsx";
import { START_WATCH_V1, checkInHeldBackV1 } from "../../📚️DocumentLibrary/🧭️session/🟦️.ts";
import { SET_ACTIVE_EXAMPLE_ACTION_ID } from "../../🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts";
import { TIME_TRAVEL_VERBS } from "../../🛠️ShellHelpers/⏪️time-travel/🟦️.tsx";
import { isDeclaredSurfaceCancelAction } from "../../🛠️ShellHelpers/🛑️extension-io/🟦️.ts";
import {
  NOTE_SHELL_COMMAND_ACTION_ID,
  NOTE_WORLD_NAVIGATION_ACTION_ID,
  TUTORIAL_RECORDING_EXCLUDED_ACTION_IDS,
  buildNoteShellCommandAction,
  type ShellLabelTextV1,
  undeclaredActionDiagnostic
} from "../../🛠️ShellHelpers/🔩️plumbing/🆔️action-ids/🟦️.ts";
import {
  flattenPanelTabLeaves,
  panelAnchorForGroup,
  appFaultNoticeV1,
  historyFaultNoticeV1,
  historyInputDraftDispositionV1,
  historyOutputNoticeV1,
  historySilentRefusalOfFaultV1,
  historySilentRefusalOfOutputV1,
  frameworkLayoutDeclaredInstances
} from "../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { isWorkspaceClipboardAction } from "../../🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts";
import { captureWindowMountV1 } from "../⌨️window-scope/mount.ts";
import { shellLabel } from "../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { uiIntentToActionDescriptor } from "../../🗣️Interpreter/🎬️intent-descriptor/🟦️.ts";
// #endregion 🔌️Adapters
import { browserActorActionRefusalReasonV1 } from "@semio-tech/framework/browser-bundle/action-handoff/requests";
import { BrowserActorPublicationUnconfirmedV1, publishAcknowledgedInputV1 } from "../🛫️spawned-session/🟢️request-service-operation/publication.ts";
import { BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION } from "@semio-tech/framework/browser-bundle/action-handoff";
import type { ShellCoreAfterShellUriAndDocuments } from "../🗄️shell-uri-documents/🟦️.ts";
import type { RetainedBrowserActorUiV1 } from "../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";
import { runShellInput } from "./🧭️input-funnel/🟦️.ts";
import { liveChromeTargetV1 } from "./🧭️input-funnel/🎯️dispatch-target-and-view-state/🟦️.ts";
import { parsePanelState } from "../../🛠️ShellHelpers/📌️panel/🟦️.ts";
import { createSendLaneV1, LINE_TURNS } from "../../🚦️input-order/🟦️.ts";
import { isReadOnlyTransferExportV1, waitForExportOpeningV1 } from "./export-opening.ts";
import { resolveRuntimeKeyV1 } from "../🗄️shell-uri-documents/🔑️runtime-key/🟦️.ts";

export type ShellCoreAfterShellActions = ShellCoreAfterShellUriAndDocuments & ReturnType<typeof useShellActions>;

//#region FrameworkOsShell
export function useShellActions(core: ShellCoreAfterShellUriAndDocuments) {
  const {
    hostMode, mobile, defaults, dispatch, historyStore, exampleOptionsRef,
    localHistoryOrderRef, loadedPlugins, pluginSupervisorById, session, uiLocale, uiTerminology, applyHistoryPatch,
    applyLeftoverInteractionView, refreshHistorySnapshot, hostApp, hostControllerId, hostCatalogueTabId, spacePrograms,
    syncCardKind, syncDraftPath, clipboardFragmentRef, clipboardQueue, extraWindowInstancesRef, awaitOperationSettle, sessionWorkRef,
    dropForSealedInstance, dropForRetiredInstance, treeWindowSchedulerRef, identityRef, verifiedSessionAuthorityRef,
    uiLocaleRef, uiTerminologyRef, showTransientNoticeRef, dispatchCheckpointRef, inferenceHistoryByRuntimeKeyRef,
    openDocumentSessionsRef, captureDialogOrigin, isCurrentDialogOrigin, captureEffectOwner, isCurrentEffectOwner,
    ensureBackboneWorker, primaryPluginId, reloadPlugin, uninstallPlugin, panel,
    spawnedIdsRef, historyCanUndo, activeUtilityByWindowIdRef, inputLedgerRef, refusalNoticeThrottleRef,
    hubIdentityGateRef, hubIdentitySettleRef, writeUtilityRegister, writeToolRegister,
    activeWindowIdRef, startTutorialRef, toggleTutorialRecordingRef, tutorialDrivenRef, tutorialPlayingRef,
    tutorialRecordingRef, tutorialRecorderRef, shellStateRef, observeLocalInteraction, completeIntroductionInteraction,
    updateSpacePanel, directBrowserActorForSession,
    dispatchDirectBrowserActorCommand, applyHostEffects, attachSyncTarget, detachSyncBackbone, browseSyncBackbonePath,
    spawnProgram
  } = core;
  const [openingGate] = useState(createOpeningInputGateV1);
  const [heldReports] = useState(createHeldReportsV1);
  /** 🎯️ The shell's ONE input funnel. Every call mints a `🎯️input-ledger` entry first and settles it with a
   * typed outcome — `applied` for every branch that ran (shell-intercepted or guest-dispatched and settled),
   * `refused(reason)` for every gate that used to be a silent `return`. A refusal prints one plain
   * `console.warn` line and, for a user-origin input whose reason the notice table admits, one throttled
   * notice (§G). `propagateFailure` keeps rethrowing AFTER the ledger is settled (the tutorial director). */
  const dispatchShellInput = useCallback(
    async (requested: ShellInputActionV1, submittedOrigin?: ShellDialogOriginV1, propagateFailure = false, lifecycle?: ActionDispatchLifecycleV1, requiredOperationOwner?: ReturnType<typeof captureEffectOwner>): Promise<InputOutcomeV1> => {
      const requestedWindowId = inputActionWindowV1(requested, activeWindowIdRef.current);
      const windowIsCurrent = captureWindowMountV1(() => core.mountedWindowOwnersRef.current, requestedWindowId, requested.shortcutWindow?.mount, lifecycle?.isCurrent);
      const tool = requested.action === SET_ACTIVE_TOOL_ACTION_ID && !requested.commandAddress;
      const target = session && (tool || requested.targetProgram)
        ? resolveDispatchTarget({ hostMode, panel, loadedPlugins, activeWindowIdRef, spawnedIdsRef, contributorInstancesRef: core.contributorInstancesRef, session, action: requested })
        : undefined;
      const utility = requested.action === SET_ACTIVE_UTILITY_ACTION_ID && !requested.commandAddress && !target?.targetMissing && windowIsCurrent();
      const inTurn = utility && requestedWindowId ? toolClickInTurnV1(core.scope.rootRef, activeWindowIdRef, requestedWindowId, requested, (choice) => dispatchShellInput(choice, submittedOrigin, propagateFailure, lifecycle, requiredOperationOwner)) : undefined;
      if (inTurn !== undefined) return inTurn;
      const endUtilityInput = utility && requestedWindowId ? beginActiveInput(core.utilityRegisterCell(requestedWindowId)) : undefined;
      const endToolInput = tool && target && !target.targetMissing ? beginActiveInput(core.toolRegisters.forApp(dispatchProgramKey(target))) : undefined;
      if (endUtilityInput || endToolInput) core.bumpRegisterRevision();
      const ledger = inputLedgerRef.current;
      const entry = issueShellInputV1(ledger, requested, { windowId: requestedWindowId, origin: requested.provenance?.origin ?? "user" });
      const refuse = (reason: InputRefusalReasonV1, detail?: string, alreadyNotified = false, diagnostic?: InputDiagnosticV1, draftDisposition?: InputDraftDispositionV1, level: "warning" | "debug" = "warning"): InputOutcomeV1 => {
        const outcome = inputRefusedV1(entry.provenance.inputSeq, reason, detail, diagnostic, draftDisposition);
        if (ledger.settle(outcome) && outcome.kind === "refused") {
          const text = inputRefusalTextV1(entry.action, outcome, entry.provenance);
          if (level === "debug") console.debug(text); else console.warn(text);
          if (!alreadyNotified && entry.action !== NOTE_SHELL_COMMAND_ACTION_ID && inputRefusalNotifiesV1(outcome, entry.provenance, entry.action) && refusalNoticeThrottleRef.current.admit(reason, performance.now())) {
            showTransientNoticeRef.current(inputRefusalNoticeTextV1(reason, uiLocaleRef.current), "info");
          }
        }
        return outcome;
      };
      const applied = (commit?: InputCommitReceiptV1): InputOutcomeV1 => {
        const outcome = inputAppliedV1(entry.provenance.inputSeq, commit);
        ledger.settle(outcome);
        return outcome;
      };
      /** 🚦️ The one place a thrown dispatch error becomes a reason — shared by the direct-actor route and
       * the `handleAction` route so both speak the ledger's vocabulary. */
      const refusalReasonForError = (error: unknown): { readonly reason: InputRefusalReasonV1; readonly detail?: string; readonly diagnostic?: InputDiagnosticV1; readonly draftDisposition?: InputDraftDispositionV1 } => {
        const diagnostic = error instanceof SemioFaultError ? inputDiagnosticV1(error.fault) : undefined;
        const draftDisposition = error instanceof SemioFaultError ? historyInputDraftDispositionV1(error.fault) : undefined;
        if (core.isViewerReadOnlyFault(error)) return { reason: "viewer-read-only", diagnostic, draftDisposition };
        if (core.isMutationRejectedFault(error)) return { reason: "mutation-rejected", diagnostic, draftDisposition };
        const text = String(error instanceof Error ? error.message : error);
        if (/queue is full|queue full|another action pending|action-busy/u.test(text)) return { reason: "queue-full", detail: text, diagnostic, draftDisposition };
        if (/action-catching-up/u.test(text)) return { reason: "catching-up", detail: text, diagnostic, draftDisposition };
        if (/action-owner-mismatch|owner retired|ambiguous document owner/u.test(text)) return { reason: "owner-mismatch", detail: text, diagnostic, draftDisposition };
        return { reason: "dispatch-failed", detail: text, diagnostic, draftDisposition };
      };
      try {
        if (target?.targetMissing) return refuse("owner-mismatch", "input belongs to a different program instance");
        const clipboardVerb = requested.commandAddress?.commandId ?? requested.action;
        const earlyTarget = session && (clipboardVerb === "copy" || clipboardVerb === "cut" || clipboardVerb === "paste") ? resolveDispatchTarget({ hostMode, panel, loadedPlugins, activeWindowIdRef, spawnedIdsRef, contributorInstancesRef: core.contributorInstancesRef, session, action: requested }).targetSession : undefined;
        const addressed = earlyTarget ? withDeclaredCommandAddressV1(requested, { pluginId: earlyTarget.pluginId, app: earlyTarget.app, activeModeId: earlyTarget.viewState.activeModeId ?? earlyTarget.app.defaultModeId }) : requested;
        const owner = earlyTarget && addressed.commandAddress && declaredProgramCommandV1(addressed, { pluginId: earlyTarget.pluginId, app: earlyTarget.app }) ? { pluginId: earlyTarget.pluginId, appId: earlyTarget.app.id } : undefined;
        const workspaceClipboard = isWorkspaceClipboardAction(addressed, owner);
        const actionOrigin: ShellDialogOriginV1 | undefined = submittedOrigin ?? (workspaceClipboard && session ? captureDialogOrigin(session) ?? undefined : undefined);
        const checkIn = checkInHeldBackV1(requested, shellBrowserDocumentsV1(readViteSEnv("VITE_S_BROWSER_STORE")));
        if (checkIn === "say") showTransientNoticeRef.current(documentLibraryTextV1(uiLocaleRef.current, "noCheckIn"), "info", "document.check-in-held-back");
        if (checkIn !== "pass") return applied();
        const shown = () => session !== null && session !== undefined && (core.documents.documentStartingV1() || core.documents.documentSwitchesV1.current() !== null || core.documentLoadGateRef.current.loading(session.pluginId, session.instanceId) || [...openDocumentSessionsRef.current.values()].some((open) => open.session.instanceId === session.instanceId && open.persistence.awaiting));
        if (documentWaitingReportV1(clipboardVerb) && !await heldReports.after(`${session?.instanceId}:${entry.provenance.windowId ?? ""}:${clipboardVerb}:${JSON.stringify(requested.args)}`, () => (lifecycle?.isCurrent === undefined || windowIsCurrent()) && (shown() || core.documents.openingStateV1.active()))) return applied();
        if (documentStateReportV1(clipboardVerb)) {
          const held = shown();
          if (held && !await heldReports.after(`${session?.instanceId}:${entry.provenance.windowId ?? ""}:${clipboardVerb}`, shown)) return applied();
          if (session !== null && session !== undefined && (held || entry.provenance.origin === "tick") && !core.documents.currentSignsV1().hasAnswered()) {
            await Promise.race([core.documents.currentSignsV1().presented, new Promise((resolve) => setTimeout(resolve, QUIET_AFTER_LOAD_MS_V1))]);
            await calmBeforeCameraV1(loadedPlugins.find((candidate) => candidate.handle.pluginId === session.pluginId)?.handle, session.instanceId, core.documents.currentSignsV1());
          }
        }
        let opening = core.documents.documentStartingV1() || [...openDocumentSessionsRef.current.values()].some((open) => open.session.instanceId === session?.instanceId && open.persistence.awaiting);
        const exportTarget = session && requested.commandAddress && /^export[A-Z]/u.test(clipboardVerb) ? resolveDispatchTarget({ hostMode, panel, loadedPlugins, activeWindowIdRef, spawnedIdsRef, contributorInstancesRef: core.contributorInstancesRef, session, action: requested }) : undefined;
        const openingNow = () => core.documents.documentStartingV1() || core.documents.openingStateV1.active() || [...openDocumentSessionsRef.current.values()].some(open => open.session.instanceId === (exportTarget?.targetSession.instanceId ?? session?.instanceId) && open.persistence.awaiting);
        const exportCommand = exportTarget && declaredProgramCommandV1(requested, { pluginId: exportTarget.targetSession.pluginId, app: exportTarget.targetSession.app });
        if (readViteSEnv("VITE_S_OPENING_GATE") !== "off" && exportTarget && isReadOnlyTransferExportV1(clipboardVerb, exportCommand) && openingNow()) {
          const program = dispatchProgramKey(exportTarget), target = exportTarget.targetSession;
          const owner = { pluginId: target.pluginId, appId: target.app.id, instanceId: target.instanceId };
          const runtimeKey = resolveRuntimeKeyV1(openDocumentSessionsRef.current, owner), view = core.documents.documentLibraryViewV1.snapshot();
          const local = session?.pluginId === owner.pluginId && session.app.id === owner.appId && session.instanceId === owner.instanceId;
          const documentId = local ? view.activeId ?? view.openingId : null;
          const choice = core.documents.documentSwitchesV1.choiceMark().made;
          if (!runtimeKey && !documentId) return refuse("owner-mismatch", "export document owner is unavailable");
          const current = () => {
            const shown = core.sessionRef.current, next = core.documents.documentLibraryViewV1.snapshot();
            if (!shown || !windowIsCurrent() || core.documents.documentSwitchesV1.choiceMark().made !== choice) return false;
            if (documentId && (next.activeId ?? next.openingId) !== documentId) return false;
            if (runtimeKey && resolveRuntimeKeyV1(openDocumentSessionsRef.current, owner) !== runtimeKey) return false;
            return dispatchProgramKey(resolveDispatchTarget({ hostMode: core.hostMode, panel: parsePanelState(shown.viewState), loadedPlugins: core.loadedPluginsRef.current, activeWindowIdRef: { current: entry.provenance.windowId }, spawnedIdsRef, contributorInstancesRef: core.contributorInstancesRef, session: shown, action: requested })) === program;
          };
          showTransientNoticeRef.current(documentSwitchTextV1(uiLocaleRef.current, "exportWaiting"), "info");
          const ready = await waitForExportOpeningV1({ current, opening: openingNow, now: () => performance.now(), deadline: performance.now() + 20_000, pause: () => new Promise(resolve => setTimeout(resolve, 50)) });
          if (ready !== "ready") return refuse(ready === "retired" ? "owner-mismatch" : "catching-up", `export opening ${ready}`);
          opening = openingNow();
        }
        if (clipboardVerb !== SET_ACTIVE_EXAMPLE_ACTION_ID && readViteSEnv("VITE_S_OPENING_GATE") !== "off" && openingGate({ action: clipboardVerb, origin: entry.provenance.origin, cancellation: requiredOperationOwner !== undefined || clipboardVerb === TIME_TRAVEL_VERBS.cancelReplay || isDeclaredSurfaceCancelAction(clipboardVerb) }, opening || (!documentStateReportV1(clipboardVerb) && core.documents.openingStateV1.active())) === "drop") {
          const windowId = entry.provenance.windowId;
          const action = windowId ? inputActionWithWindowV1(requested, windowId) : requested;
          const target = session && resolveDispatchTarget({ hostMode, panel, loadedPlugins, activeWindowIdRef: { current: windowId }, spawnedIdsRef, contributorInstancesRef: core.contributorInstancesRef, session, action });
          const currentProgram = () => {
            const current = core.sessionRef.current;
            if (!current) return null;
            return dispatchProgramKey(resolveDispatchTarget({
              hostMode: core.hostMode, panel: parsePanelState(current.viewState), loadedPlugins: core.loadedPluginsRef.current,
              activeWindowIdRef: { current: windowId }, spawnedIdsRef, contributorInstancesRef: core.contributorInstancesRef, session: current, action,
            }));
          };
          const owner = target ? { program: dispatchProgramKey(target), windowId, currentProgram, windowIsCurrent } : undefined;
          const tell = () => showTransientNoticeRef.current(documentSwitchTextV1(uiLocaleRef.current, "stillOpening"), "info", "document.still-opening");
          const held = target && heldForOpeningV1(target.targetSession.app, clipboardVerb) ? { live: () => navigator.userActivation?.isActive !== false, tell } : undefined;
          if (!core.documents.openingStateV1.keep(clipboardVerb, () => { if (lifecycle?.isCurrent === undefined || windowIsCurrent()) void core.onActionRef.current(action, undefined, false, lifecycle); }, owner, held) && toldWhenDroppedV1(clipboardVerb, entry.provenance.origin)) tell();
          return applied();
        }
        const switching = core.documents.documentSwitchesV1.current();
        if (switching !== null && clipboardVerb !== SET_ACTIVE_EXAMPLE_ACTION_ID) {
          const cancellation = requiredOperationOwner !== undefined || clipboardVerb === TIME_TRAVEL_VERBS.cancelReplay || isDeclaredSurfaceCancelAction(clipboardVerb);
          const admission = documentSwitchAdmissionV1({ action: clipboardVerb, origin: entry.provenance.origin, cancellation, args: requested.args });
          if (admission === "drop") return applied();
          if (admission === "refuse") return refuse("document-switching", switching.name);
        }
        const run = () => clipboardQueue.run(addressed, () => {
          if (lifecycle?.isCurrent !== undefined && !windowIsCurrent()) {
            return Promise.resolve(refuse("owner-mismatch", "input owner is no longer current"));
          }
          return runShellInput({ clipboardFragmentRef, primaryPluginId, dispatch, reloadPlugin, uninstallPlugin, session, hubIdentityGateRef, showTransientNoticeRef, uiLocaleRef, hubIdentitySettleRef, spawnedIdsRef, panel, loadedPlugins, extraWindowInstancesRef, captureDialogOrigin, isCurrentDialogOrigin, captureEffectOwner, startTutorialRef, toggleTutorialRecordingRef, tutorialPlayingRef, tutorialDrivenRef, tutorialRecordingRef, tutorialRecorderRef, completeIntroductionInteraction, activeWindowIdRef, activeUtilityByWindowIdRef, writeUtilityRegister, writeToolRegister, uiTerminologyRef, applyHistoryPatch, applyLeftoverInteractionView, isCurrentEffectOwner, applyHostEffects, dispatchCheckpointRef, browseSyncBackbonePath, syncCardKind, syncDraftPath, attachSyncTarget, detachSyncBackbone, hostMode, hostControllerId, spacePrograms, spawnProgram, hostApp, updateSpacePanel, mobile, inferenceHistoryByRuntimeKeyRef, openDocumentSessionsRef, historyCanUndo, localHistoryOrderRef, verifiedSessionAuthorityRef, ensureBackboneWorker, directBrowserActorForSession, dropForSealedInstance, uiLocale, uiTerminology, identityRef, treeWindowSchedulerRef, dispatchDirectBrowserActorCommand, sessionWorkRef, historyStore, exampleOptionsRef, defaults, refreshHistorySnapshot, observeLocalInteraction, awaitOperationSettle, dropForRetiredInstance, requested, refuse, applied, entry, submittedOrigin: actionOrigin, core, requiredOperationOwner, windowIsCurrent, onAction, propagateFailure, refusalReasonForError, lifecycle });
        }, owner);
        const report = async () => {
          const release = core.documents.documentSwitchesV1.occupy();
          try {
            return await run();
          } finally {
            release();
          }
        };
        if (documentWaitingReportV1(clipboardVerb)) return await report();
        if (documentStateReportV1(clipboardVerb)) {
          const sign = core.documents.currentSignsV1().report();
          const outcome = await report();
          if (outcome.kind === "applied") {
            sign.confirm();
            if (core.documents.currentSignsV1().hasAnswered()) core.documents.openingStateV1.end();
          } else if (outcome.kind === "refused" && (outcome.reason === "completion-unconfirmed" || outcome.reason === "dispatch-failed")) sign.fail();
          else sign.dismiss();
          return outcome;
        }
        if (clipboardVerb !== SET_ACTIVE_EXAMPLE_ACTION_ID) return await run();
        const exampleId = (requested.args as { readonly exampleId?: unknown } | null | undefined)?.exampleId;
        const name = exampleOptionsRef.current.find((option) => option.id === exampleId)?.label ?? "";
        const instanceId = session?.instanceId;
        if (!await choiceAfterOpeningV1(core.documents.documentSwitchesV1, () => core.documents.documentStartingV1() || [...openDocumentSessionsRef.current.values()].some((open) => open.session.instanceId === instanceId && open.persistence.awaiting))) {
          showTransientNoticeRef.current(documentSwitchTextV1(uiLocaleRef.current, "refused", name), "error", "document.choice-refused");
          return refuse("not-applied", "document-switch.cancelled", true);
        }
        const own = core.documents.documentSwitchesV1.choiceMark().running ? core.documents.documentSwitchesV1.current()! : core.documents.documentSwitchesV1.begin(name);
        try {
          return await withDocumentSwitchCancellationV1(() => core.documents.replaceBrowserDocumentV1(name, async () => {
            if (own.signal.aborted) return refuse("not-applied", "document-switch.cancelled", true);
            const outcome = await run();
            if (outcome.kind !== "applied" && !own.signal.aborted) showTransientNoticeRef.current(documentSwitchTextV1(uiLocaleRef.current, "refused", name), "error", "document.choice-refused");
            return outcome.kind !== "applied" || await own.settled() ? outcome : refuse("not-applied", "document-switch.unloaded", true);
          }, (outcome) => outcome.kind === "applied", { origin: typeof exampleId === "string" && exampleId !== "" ? exampleId : undefined, locale: uiLocaleRef.current }), () => refuse("not-applied", "document-switch.cancelled", true));
        } finally {
          if (own !== switching) own.end();
        }
      } catch (unexpected) {
        const outcome = refuse("dispatch-failed", `unexpected: ${String(unexpected instanceof Error ? unexpected.message : unexpected)}`, false, unexpected instanceof SemioFaultError ? inputDiagnosticV1(unexpected.fault) : undefined, unexpected instanceof SemioFaultError ? historyInputDraftDispositionV1(unexpected.fault) : undefined);
        if (propagateFailure) throw unexpected;
        return ledger.outcome(entry.provenance.inputSeq) ?? outcome;
      } finally {
        endUtilityInput?.();
        endToolInput?.();
        if (endUtilityInput || endToolInput) core.bumpRegisterRevision();
      }
    },
    [
      applyHostEffects,
      dropForRetiredInstance,
      dropForSealedInstance,
      refreshHistorySnapshot,
      awaitOperationSettle,
      captureDialogOrigin,
      isCurrentDialogOrigin,
      captureEffectOwner,
      directBrowserActorForSession,
      dispatchDirectBrowserActorCommand,
      isCurrentEffectOwner,
      applyHistoryPatch,
      applyLeftoverInteractionView,
      attachSyncTarget,
      browseSyncBackbonePath,
      clipboardQueue,
      detachSyncBackbone,
      loadedPlugins,
      observeLocalInteraction,
      panel,
      session,
      writeUtilityRegister,
      writeToolRegister,
      spawnProgram,
      hostMode,
      syncCardKind,
      syncDraftPath,
      updateSpacePanel,
      hostControllerId,
      hostApp,
      hostCatalogueTabId,
      historyCanUndo,
      ensureBackboneWorker,
      completeIntroductionInteraction,
      primaryPluginId,
      reloadPlugin,
      uninstallPlugin,
      pluginSupervisorById,
      spacePrograms,
      mobile,
      uiLocale,
    ],
  );

  /** 🚦️ Every dispatched input is registered on the input barrier before anything awaits, so a viewport holds later pointer input behind it. */
  const inLineOrder = useMemo(createSendLaneV1, []);
  const onAction = useCallback(
    (...call: Parameters<typeof dispatchShellInput>): ReturnType<typeof dispatchShellInput> => {
      const send = () => dispatchShellInput(...call);
      const outcome = LINE_TURNS.has(call[0].action) ? (inLineOrder(send) as ReturnType<typeof dispatchShellInput>) : send();
      const verb = call[0].commandAddress?.commandId ?? call[0].action;
      const target = session && call[0].commandAddress && /^export[A-Z]/u.test(verb) ? resolveDispatchTarget({ hostMode, panel, loadedPlugins, activeWindowIdRef, spawnedIdsRef, contributorInstancesRef: core.contributorInstancesRef, session, action: call[0] }) : undefined;
      const command = target && declaredProgramCommandV1(call[0], { pluginId: target.targetSession.pluginId, app: target.targetSession.app });
      const opening = core.documents.documentStartingV1() || core.documents.openingStateV1.active() || [...openDocumentSessionsRef.current.values()].some(open => open.session.instanceId === target?.targetSession.instanceId && open.persistence.awaiting);
      if (!(readViteSEnv("VITE_S_OPENING_GATE") !== "off" && isReadOnlyTransferExportV1(verb, command) && opening)) core.inputBarrier.track(call[0].action, call[0].provenance?.origin, outcome);
      return outcome;
    },
    [dispatchShellInput, inLineOrder],
  );

  /** 🧭️ Logs a shell-chrome command (theme change, dock drag, window resize, panel toggle, …) into the
   * plugin's session-only command-history panel — routed through the exact same `onAction` funnel as every
   * other action (see `NOTE_SHELL_COMMAND_ACTION_ID`) so it lands on `targetSession.instanceId` via the
   * standard `handleAction` call, just tagged with an id the plugin intercepts before the app sees it.
   * Answers the ledger outcome, so a caller that retires the target instance right after (closing a spawned
   * program's last window) can wait for the note to land first. The target is the session live at CALL time, never the one a
 * long-lived window callback captured: a note for a sealed or replaced instance is dropped, not dispatched. No-ops when there's no active app session. */
  const noteShellCommand = useCallback(
    (commandId: string, label: ShellLabelTextV1, detail?: Record<string, unknown>): Promise<InputOutcomeV1 | null> => {
      const current = core.sessionRef.current;
      if (current === null) return Promise.resolve(null);
      const action = buildNoteShellCommandAction(current.app.controllerId, commandId, label, detail);
      const live = liveChromeTargetV1({ hostMode: core.hostMode, panel: parsePanelState(current.viewState), loadedPlugins: core.loadedPluginsRef.current, activeWindowIdRef: core.activeWindowIdRef, spawnedIdsRef: core.spawnedIdsRef, contributorInstancesRef: core.contributorInstancesRef, session: current, action, sealed: core.sealedInstancesRef.current });
      return live === null ? Promise.resolve(null) : core.onActionRef.current(action);
    },
    [core],
  );

  const onActionRef = useRef(onAction);
  core.onActionRef = onActionRef;
  useEffect(() => {
    onActionRef.current = onAction;
  }, [onAction]);

  const onActionStable = useCallback((action: Parameters<typeof onAction>[0], lifecycle?: ActionDispatchLifecycleV1): Promise<InputOutcomeV1> => onActionRef.current(action, undefined, false, lifecycle), []);
  const onIntentStable = useCallback((intent: Parameters<typeof uiIntentToActionDescriptor>[0], windowId?: string): Promise<InputOutcomeV1> => {
    const action = uiIntentToActionDescriptor(intent);
    return onActionStable(windowId === undefined ? action : inputActionWithWindowV1(action, windowId));
  }, [onActionStable]);
  const onBrowserActorIntent = useCallback(async (runtimeKey: string, captured: RetainedBrowserActorUiV1, surfaceKey: string, intent: Parameters<typeof uiIntentToActionDescriptor>[0]): Promise<InputOutcomeV1> => {
    const action = uiIntentToActionDescriptor(intent);
    const ledger = inputLedgerRef.current;
    const issued = ledger.issue(action, { windowId: surfaceKey, origin: "user" });
    const applied = (commit?: InputCommitReceiptV1): InputOutcomeV1 => {
      const outcome = inputAppliedV1(issued.provenance.inputSeq, commit);
      ledger.settle(outcome);
      return outcome;
    };
    const refused = (reason: InputRefusalReasonV1, detail?: string, diagnostic?: InputDiagnosticV1): InputOutcomeV1 => {
      const outcome = inputRefusedV1(issued.provenance.inputSeq, reason, detail, diagnostic);
      if (ledger.settle(outcome)) console.warn(inputRefusalTextV1(issued.action, outcome as Extract<InputOutcomeV1, { kind: "refused" }>, issued.provenance));
      return outcome;
    };
    try {
      const entry = openDocumentSessionsRef.current.get(runtimeKey);
      const actor = entry === undefined ? null : directBrowserActorForSession(entry.session);
      const store = captured.windows.get(surfaceKey) ?? captured.panels.get(surfaceKey);
      if (!actor || actor.runtimeKey !== runtimeKey || actor.retained.actions !== captured.actions || actor.identity !== captured.identity || store === undefined
        || core.sealedInstancesRef.current.sealed(actor.entry.plugin, actor.entry.session.pluginId, actor.entry.session.instanceId)) {
        return refused("owner-mismatch", "browser actor owner retired");
      }
      const owner = core.captureBrowserActorEffectOwner(actor, issued.provenance.inputSeq);
      const release = core.sessionWorkRef.current.begin(actor.entry.session.pluginId, actor.entry.session.instanceId, "typed-operation");
      let result: Awaited<ReturnType<typeof captured.actions.dispatchIntent>>;
      try {
        result = await captured.actions.dispatchIntent({
          scope: captured.scope,
          verifiedSurfaceId: captured.verifiedSurfaceId,
          activationGeneration: captured.activationGeneration,
          appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION,
          instanceId: actor.identity.instanceId,
          surfaceRevision: store.getRevisionSnapshot(),
        }, surfaceKey, intent, true);
      } finally {
        release();
      }
      await publishAcknowledgedInputV1(captured.actions, result, () => core.publishBrowserActorResult(actor, result, owner, action.action));
      return applied(result.commit ?? undefined);
    } catch (error) {
      const reason = error instanceof BrowserActorPublicationUnconfirmedV1 ? "completion-unconfirmed" : browserActorActionRefusalReasonV1(error) ?? "dispatch-failed";
      const detail = String(error instanceof Error ? error.message : error);
      if (reason === "dispatch-failed") core.showTransientNotice(shellLabel("ui.common.renderError"), "error");
      return refused(reason, detail, error instanceof SemioFaultError ? inputDiagnosticV1(error.fault) : undefined);
    }
  }, [directBrowserActorForSession, core.captureBrowserActorEffectOwner, core.publishBrowserActorResult, core.showTransientNotice]);

  return { onAction, noteShellCommand, onActionStable, onIntentStable, onBrowserActorIntent };
}
//#endregion FrameworkOsShell
