import { publishedArgsRequirePack, publishedPackArgs } from "../../../../🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🛡️intents/published.ts";
import { GESTURE_WATCH_V1, type GestureWatchV1 } from "../../../../📐️Canvas2dHost/🫥️lost-gesture/🟦️.ts";
import { BrowserActorPublicationUnconfirmedV1 } from "../../../🛫️spawned-session/🟢️request-service-operation/publication.ts";
import { busySignV1 } from "../../../⏳️busy-sign/🟦️.ts";
/** 🚀️ The browser actor route and the plugin route that run a dispatched action and settle its ledger entry.
 *
 * 🧱️ Child module of {@link ../../🟦️.ts | useShellActions}: each function is one stage of the shell input funnel (`onAction`), moved verbatim. */
import { RELEASE_MARK_V1, toolChoiceForShellV1 } from "../../../🧰️tool-choice/🟦️.ts";
import { loadInterruptionTextV1 } from "../../../🔀️document-switch/🟦️.ts";
import { resolveManifestLabel } from "../../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { noteShellOperationCauseV1, settleShellOperationCauseV1 } from "../../../🚧️agent-replacement-guard/🟦️";
import { subscribeWorkspaceClipboardWrites } from "../../../../🔌️PluginRuntime/🧵️turn-dispatch/workspace-clipboard.ts";
import { COMMAND_INGRESS_CAPACITY_FAULT } from "../../../../🔌️PluginRuntime/📥️invocation-frames/🟦️.ts";
import { isTypedOperationFault, quietOperationFaultsV1, typedOperationFaultError } from "../../../../🔌️PluginRuntime/📬️typed-result/🟦️.ts";
import { type ShellDialogOriginV1 } from "../../../🗨️dialog-origin/🟦️.ts";
import { type ActionDispatchLifecycleV1, SemioFaultError, SURFACE_FAULT_CODES, resolveUiDirtyScope, hostArmedViewContext } from "@semio-tech/framework";
import { programHistoryKeyV1, programHistoryProjectionV1 } from "../../../🪟️spawned-program/🟦️.ts";
import { causalOrderKeyV1, faultRefusalDetailV1, inputCommitReceiptV1, inputDiagnosticV1, inputActionNotifiesV1, inputOriginNotifiesV1, type InputOriginV1, type InputCommitReceiptV1, type InputDiagnosticV1, type InputDraftDispositionV1, type InputOutcomeV1, type InputRefusalReasonV1, type ShellInputActionV1 } from "../../../🎯️input-ledger/🟦️.ts";
import { type ActiveSession } from "../../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { historyRefreshNeededV1 } from "../../../../🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts";
import { HISTORY_VERB_CHORDS_V1 } from "../../../⌨️window-scope/🟦️.ts";
import { dispatchFaultNoticeV1, guestRefusalFaultV1, settledFaultNoticeV1, undeclaredInteractionFaultV1, historyFaultNoticeV1, historyInputDraftDispositionV1, historyOutputNoticeV1, historySilentRefusalOfFaultV1, historySilentRefusalOfOutputV1 } from "../../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { EMPTY_SHELL_HISTORY_PROJECTION_V1, type ShellHistoryProjectionV1 } from "../../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import { localizedLabelTextV1 } from "../../../📣️replay-refusal/🟦️.ts";
import historyLabels from "./🔣️.json" with { type: "json" };
import { viewerReadOnlyNoticeText } from "../../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import type { BrowserActorOperationCompletionV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import { browserActorActionRefusalReasonV1, browserActorAuthenticatedRejectionV1 } from "@semio-tech/framework/browser-bundle/action-handoff/requests";
import { startedTypedOperationV1, typedOperationCancellationActionV1, operationDocumentCancellationTargetV1, watchOperationStallV1, operationProgressedV1, type StartedTypedOperationV1, OVERTAKEN_RETRY_LIMIT_V1 } from "../../../🏁️operation-settle/🟦️.ts";
import { beginDispatchedOperationTaskV1 } from "../../../🏁️operation-settle/🧵️tasks/🟦️.ts";
import { documentLoadRefusalDetailV1 } from "../../../⏳️document-load-gate/🟦️.ts";
import { windowActionInvocation } from "../../../📨️window-invocation/🟦️.ts";
import { commandHostIngressAvailableV1 } from "../../../📨️program-invocation/required-host-ingress.ts";
import { browserInvocationDefinitionV1, browserMediaInvocationV1 } from "../../../📨️program-invocation/download-negotiation.ts";
import { invokeProgramInputV1, programInputResultV1, settledProgramOutputV1 } from "../../../📨️program-invocation/🟦️.ts";
import { OBSERVED_INTERACTION_ACTION_IDS } from "../../../🎬️tutorial-recorder/🟦️.tsx";
import type { ShellCoreAfterShellUriAndDocuments } from "../../../🗄️shell-uri-documents/🟦️.ts";
import type { PluginWasmHandle } from "../../../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";
import { isWorkspaceClipboardAction, writeSystemClipboardText } from "../../../../🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts";
import { mediaClipboardNoticeCodeV1, mediaClipboardNoticeTextV1 } from "../../../../🛠️ShellHelpers/🖼️media-clipboard/🟦️.ts";
import { beginSourceRevisionWorkV1, type SourceRevisionWorkV1 } from "../../../../🛠️ShellHelpers/📝️source-revision/work.ts";

/** 🪪️ Retires the active admitted hash while this exact document has source work in flight. */
function holdSourceRevision(core: ShellCoreAfterShellUriAndDocuments, session: ActiveSession, plugin: PluginWasmHandle): SourceRevisionWorkV1 | null {
  const owner = core.localSourceOwnerRef.current;
  if (owner?.identity.pluginId !== session.pluginId || owner.identity.appId !== session.app.id || owner.identity.sessionInstanceId !== session.instanceId) return null;
  const source = core.localSourceRevisions.acquire(owner, plugin);
  if (source === null) return null;
  return beginSourceRevisionWorkV1({
    source, owner, plugin,
    subscribe: listener => plugin.subscribeOperationCompletions(session.instanceId, listener),
    refresh: () => core.observeLocalInteraction({ plugin, instanceId: session.instanceId }),
  });
}

/** 📮️ Runs an action through the hub-mounted browser actor and maps a rejection to a typed refusal. */
export async function dispatchDirectBrowserActorAction({ dispatchDirectBrowserActorCommand, uiTerminologyRef, directBrowserActor, targetSession, dispatchViewState, action, dispatchExtraInstances, dispatchWindowId, expectedDocumentRevision, inputWindowIsCurrent, inputSeq, inputOrigin, applied, refusalReasonForError, core, refuse, propagateFailure, operationLifecycle }: Pick<ShellCoreAfterShellUriAndDocuments, "dispatchDirectBrowserActorCommand" | "uiTerminologyRef"> & {
  readonly directBrowserActor: ReturnType<ShellCoreAfterShellUriAndDocuments["directBrowserActorForSession"]>;
  readonly targetSession: ActiveSession;
  readonly dispatchViewState: NonNullable<ReturnType<typeof hostArmedViewContext>>;
  readonly action: ShellInputActionV1;
  readonly dispatchExtraInstances: readonly { readonly id: string; readonly windowKindId: string; }[];
  readonly dispatchWindowId: string | undefined;
  readonly expectedDocumentRevision?: string;
  readonly inputWindowIsCurrent?: () => boolean;
  readonly inputSeq: number;
  readonly inputOrigin: InputOriginV1;
  readonly applied: (commit?: InputCommitReceiptV1) => InputOutcomeV1;
  readonly refusalReasonForError: (error: unknown) => { readonly reason: InputRefusalReasonV1; readonly detail?: string; readonly diagnostic?: InputDiagnosticV1; readonly draftDisposition?: InputDraftDispositionV1; };
  readonly core: ShellCoreAfterShellUriAndDocuments;
  readonly refuse: (reason: InputRefusalReasonV1, detail?: string, alreadyNotified?: boolean, diagnostic?: InputDiagnosticV1, draftDisposition?: InputDraftDispositionV1) => InputOutcomeV1;
  readonly propagateFailure: boolean;
  readonly operationLifecycle?: { readonly lifecycle: ActionDispatchLifecycleV1 | undefined; readonly current: () => boolean; readonly cancel: (operation: StartedTypedOperationV1) => Promise<InputOutcomeV1> };
}) {
  const undeclared = undeclaredInteractionFaultV1(targetSession.app, action.action, action.args);
  if (undeclared !== null) {
    const notice = settledFaultNoticeV1(undeclared, targetSession.app, uiTerminologyRef.current);
    core.showTransientNotice(notice.text, notice.kind === "fatal" ? "error" : notice.kind, notice.code);
    return refuse("dispatch-failed", faultRefusalDetailV1(notice.code, notice.text), true);
  }
  if (directBrowserActor !== null) {
    const gesture = (action.args as Readonly<{ [GESTURE_WATCH_V1]?: GestureWatchV1 }> | null | undefined)?.[GESTURE_WATCH_V1];
    const observeGesture = gesture !== undefined && operationLifecycle !== undefined;
    for (let attempt = 0; ; attempt += 1) try {
      if (inputWindowIsCurrent?.() === false) return refuse("owner-mismatch", "input window was replaced");
      const typedArgs = publishedPackArgs(action.args);
      const typedAction = typedArgs ? { ...action, args: typedArgs } : action;
      const result = await dispatchDirectBrowserActorCommand(
        directBrowserActor,
        action.commandAddress
          ? { address: action.commandAddress, arguments: typedArgs ?? (typeof action.args === "object" && action.args !== null ? action.args as Record<string, unknown> : {}) }
          : windowActionInvocation({ ...targetSession, viewState: dispatchViewState }, typedAction, dispatchExtraInstances, dispatchWindowId, expectedDocumentRevision),
        dispatchViewState,
        inputSeq,
        observeGesture || operationLifecycle?.lifecycle?.taskTitle !== undefined || operationLifecycle?.lifecycle?.awaitCompletion === true,
      );
      const guestRefusal = result.outcome === "rejected" ? guestRefusalFaultV1(result.reason) : null;
      if (guestRefusal !== null) {
        const notice = settledFaultNoticeV1(guestRefusal, targetSession.app, uiTerminologyRef.current);
        if (inputActionNotifiesV1(inputOrigin, action.action)) core.showTransientNotice(notice.text, notice.kind === "fatal" ? "error" : notice.kind, notice.code);
        return refuse("dispatch-failed", faultRefusalDetailV1(notice.code, guestRefusal.message), true);
      }
      const parsedStart = startedTypedOperationV1(result.started);
      const started = parsedStart?.operation === 0n ? undefined : parsedStart;
      if (started !== undefined && operationLifecycle !== undefined && !operationLifecycle.current()) {
        directBrowserActor.retained.actions.releaseOperationCompletion(result);
        return refuse("owner-mismatch", "typed operation owner is no longer current");
      }
      if (started !== undefined && operationLifecycle?.current()) {
        const cancel = () => operationLifecycle.cancel(started);
        const title = operationLifecycle.lifecycle?.taskTitle;
        let terminal: Promise<BrowserActorOperationCompletionV1> | undefined;
        let stopSilent: (() => void) | undefined;
        if (title !== undefined) {
          let resolveTerminal!: (completion: BrowserActorOperationCompletionV1) => void;
          terminal = new Promise(resolve => { resolveTerminal = resolve; });
          const task = beginDispatchedOperationTaskV1({
            scope: core.documentTransferRef, title, actionId: action.commandAddress?.commandId ?? action.action, owner: targetSession.pluginId, instanceId: targetSession.instanceId,
            current: operationLifecycle.current,
            subscribe: listener => directBrowserActor.retained.actions.watchOperationCompletion(result, completion => {
              listener({ instanceId: targetSession.instanceId, operation: started.operation });
              resolveTerminal(completion);
            }),
          });
          task.admit(started.operation, cancel, started.generationValue);
        } else if (operationLifecycle.lifecycle?.awaitCompletion === true) {
          terminal = new Promise(resolve => {
            stopSilent = directBrowserActor.retained.actions.watchOperationCompletion(result, resolve);
          });
        } else if (gesture !== undefined) {
          const lane = `actor:${targetSession.instanceId}`;
          let unsubscribe: (() => void) | undefined;
          const stop = watchOperationStallV1(lane, started.operation, () => unsubscribe?.());
          unsubscribe = directBrowserActor.retained.actions.watchOperationCompletion(result, completion => {
            stop();
            operationProgressedV1(lane, started.operation);
            if (!operationLifecycle.current()) return;
            if (completion.fault === undefined && completion.artifactPublished) gesture.kept();
            else gesture.lost();
          });
        }
        try {
          operationLifecycle.lifecycle?.started({ operationId: started.operationId, generation: started.generation, cancel });
          if (terminal !== undefined) {
            const completion = await new Promise<BrowserActorOperationCompletionV1 | null>(resolve => {
              let done = false;
              const lane = `actor:${targetSession.instanceId}`;
              const finish = (value: BrowserActorOperationCompletionV1 | null) => { if (done) return; done = true; stop(); if (value !== null) operationProgressedV1(lane, started.operation); clearInterval(ownerCheck); resolve(value); };
              const stop = watchOperationStallV1(lane, started.operation, () => finish(null));
              const ownerCheck = setInterval(() => { if (!operationLifecycle.current()) finish(null); }, 1000);
              void terminal!.then(finish);
            });
            if (!operationLifecycle.current()) return refuse("owner-mismatch", "typed operation owner is no longer current");
            if (completion === null) return refuse("completion-unconfirmed");
            if (completion.fault !== undefined) {
              gesture?.lost();
              const fault = typedOperationFaultError(completion.fault);
              const notice = settledFaultNoticeV1(fault.fault, targetSession.app, uiTerminologyRef.current);
              if (inputActionNotifiesV1(inputOrigin, action.action)) core.showTransientNotice(notice.text, notice.kind === "fatal" ? "error" : notice.kind, notice.code);
              return refuse("dispatch-failed", fault.fault.code, true, inputDiagnosticV1(fault.fault));
            }
            if (completion.artifactPublished) gesture?.kept();
            else gesture?.lost();
          }
        } finally { stopSilent?.(); }
      }
      return applied(result.commit ?? undefined);
    } catch (actionError) {
      if (actionError instanceof BrowserActorPublicationUnconfirmedV1) return refuse("completion-unconfirmed", actionError.message);
      if (actionError instanceof SemioFaultError && actionError.fault.code === STALE_FAULT_CODE) {
        if (attempt < OVERTAKEN_RETRY_LIMIT_V1) continue;
        if (inputActionNotifiesV1(inputOrigin, action.action)) core.showTransientNotice(localizedLabelTextV1(historyLabels.overtaken, core.uiLocaleRef.current), "warning", STALE_FAULT_CODE);
        return refuse("not-applied", STALE_FAULT_CODE, true);
      }
      const authenticated = browserActorAuthenticatedRejectionV1(actionError);
      const guestRefusal = authenticated === undefined ? null : guestRefusalFaultV1(authenticated);
      if (guestRefusal !== null) {
        const notice = settledFaultNoticeV1(guestRefusal, targetSession.app, uiTerminologyRef.current);
        if (inputActionNotifiesV1(inputOrigin, action.action)) core.showTransientNotice(notice.text, notice.kind === "fatal" ? "error" : notice.kind, notice.code);
        return refuse("dispatch-failed", faultRefusalDetailV1(notice.code, guestRefusal.message), true);
      }
      const mailboxReason = browserActorActionRefusalReasonV1(actionError);
      const mapped = refusalReasonForError(actionError);
      const { reason, detail, diagnostic, draftDisposition } = mailboxReason === null ? mapped : { ...mapped, reason: mailboxReason, detail: String(actionError instanceof Error ? actionError.message : actionError) };
      if (reason === "mutation-rejected") core.showMutationRejectedNotice((actionError as SemioFaultError).fault);
      const appNotice = reason === "dispatch-failed" && actionError instanceof SemioFaultError ? dispatchFaultNoticeV1(actionError.fault, targetSession.app, uiTerminologyRef.current, isTypedOperationFault(actionError)) : null;
      if (appNotice !== null && inputActionNotifiesV1(inputOrigin, action.action)) core.showTransientNotice(appNotice.text, appNotice.kind, appNotice.code);
      const outcome = refuse(reason, appNotice === null ? detail : faultRefusalDetailV1(appNotice.code, detail), reason === "mutation-rejected" || appNotice !== null, diagnostic, draftDisposition);
      if (propagateFailure) throw actionError;
      return outcome;
    }
  }
}

/** 🔁️ A command whose base root moved before it published was cancelled unapplied (`interactive-job.stale`): it runs again against the latest root, so back-to-back relative commands such as keyboard nudges chain instead of being lost. */
const STALE_FAULT_CODE = "interactive-job.stale";
const staleLanes = new Map<string, Promise<void>>();

type HistoryVerbV1 = keyof typeof HISTORY_VERB_CHORDS_V1;

/** ⏪️ The history verb a stale fault answers: undo and redo move the document root before their operation publishes, so the fault alone does not say whether the step happened, and a rerun could traverse a second one. */
function staleHistoryVerbV1(action: ShellInputActionV1, code: string | undefined): HistoryVerbV1 | null {
  const verb = action.commandAddress?.commandId ?? action.action;
  return code === STALE_FAULT_CODE && Object.hasOwn(HISTORY_VERB_CHORDS_V1, verb) ? (verb as HistoryVerbV1) : null;
}

/** 🧭️ Whether the history shows the step: after an undo a row not known as undone before is undone (a row the projection had not shown yet counts), after a redo an undone row is live again. @see ./🧪️tests/🟦️.ts */
export function historyTraversedV1(verb: HistoryVerbV1, before: ShellHistoryProjectionV1["entries"], after: ShellHistoryProjectionV1["entries"]): boolean {
  return Object.entries(after).some(([key, row]) => (verb === "undo" ? row.applied === false && before[key]?.applied !== false : row.applied !== false && before[key]?.applied === false));
}

/** 🛤️ Reruns of stale commands of one program instance take turns, each against the latest root, so concurrent stale commands cannot keep refusing one another. */
async function enterStaleLane(session: ActiveSession): Promise<() => void> {
  const key = `${session.pluginId}#${session.instanceId}`;
  const previous = staleLanes.get(key) ?? Promise.resolve();
  let release!: () => void;
  const mine = new Promise<void>(resolve => { release = resolve; });
  staleLanes.set(key, previous.then(() => mine));
  await previous;
  return release;
}

/** 🎬️ Runs an action through the program handler, applies its history patch and host effects and settles the ledger entry. */
export async function dispatchProgramAction({ sessionWorkRef, isCurrentEffectOwner, applyHistoryPatch, applyLeftoverInteractionView, historyStore, refreshHistorySnapshot, applyHostEffects, observeLocalInteraction, awaitOperationSettle, uiTerminologyRef, uiLocale, dropForSealedInstance, dropForRetiredInstance, targetSession, plugin, dispatchViewState, action, dispatchExtraInstances, dispatchWindowId, expectedDocumentRevision, inputWindowIsCurrent, entry, actionOwner, lifecycle, onAction, actionOrigin, hostWindowId, core, applied, refuse, refusalReasonForError, propagateFailure }: Pick<ShellCoreAfterShellUriAndDocuments, "sessionWorkRef" | "isCurrentEffectOwner" | "applyHistoryPatch" | "applyLeftoverInteractionView" | "historyStore" | "refreshHistorySnapshot" | "applyHostEffects" | "observeLocalInteraction" | "awaitOperationSettle" | "uiTerminologyRef" | "uiLocale" | "dropForSealedInstance" | "dropForRetiredInstance"> & {
  readonly targetSession: ActiveSession;
  readonly plugin: ShellCoreAfterShellUriAndDocuments["loadedPlugins"][number]["handle"];
  readonly dispatchViewState: NonNullable<ReturnType<typeof hostArmedViewContext>>;
  readonly action: ShellInputActionV1;
  readonly dispatchExtraInstances: readonly { readonly id: string; readonly windowKindId: string; }[];
  readonly dispatchWindowId: string | undefined;
  readonly expectedDocumentRevision?: string;
  readonly inputWindowIsCurrent?: () => boolean;
  readonly entry: ReturnType<ShellCoreAfterShellUriAndDocuments["inputLedgerRef"]["current"]["issue"]>;
  readonly actionOwner: ReturnType<ShellCoreAfterShellUriAndDocuments["captureEffectOwner"]>;
  readonly lifecycle: ActionDispatchLifecycleV1 | undefined;
  readonly onAction: (requested: ShellInputActionV1, submittedOrigin?: ShellDialogOriginV1, propagateFailure?: boolean, lifecycle?: ActionDispatchLifecycleV1, requiredOperationOwner?: ReturnType<ShellCoreAfterShellUriAndDocuments["captureEffectOwner"]>) => Promise<InputOutcomeV1>;
  readonly actionOrigin: Readonly<{ pluginId: string; appId: string; controllerId: string; sessionInstanceId: number; document: Readonly<{ runtimeKey: string; clientInstanceId: string; scope: Readonly<{ spaceId: string; documentId: string; }> | null; }> | null; }> | null;
  readonly hostWindowId: string | undefined;
  readonly core: ShellCoreAfterShellUriAndDocuments;
  readonly applied: (commit?: InputCommitReceiptV1) => InputOutcomeV1;
  readonly refuse: (reason: InputRefusalReasonV1, detail?: string, alreadyNotified?: boolean, diagnostic?: InputDiagnosticV1, draftDisposition?: InputDraftDispositionV1, level?: "warning" | "debug") => InputOutcomeV1;
  readonly refusalReasonForError: (error: unknown) => { readonly reason: InputRefusalReasonV1; readonly detail?: string; readonly diagnostic?: InputDiagnosticV1; readonly draftDisposition?: InputDraftDispositionV1; };
  readonly propagateFailure: boolean;
}) {
  if (publishedArgsRequirePack(action.args)) return refuse("dispatch-failed", "staging.pack-required");
  if (action.commandAddress) {
    const command = browserInvocationDefinitionV1({ address: action.commandAddress, arguments: {} }, targetSession);
    if (!commandHostIngressAvailableV1(command, null)) return refuse("not-applied", "command.host-ingress-unavailable");
  }
  const releaseActionWork = sessionWorkRef.current.begin(targetSession.pluginId, targetSession.instanceId, "typed-operation");
  let releaseSourceWork = holdSourceRevision(core, targetSession, plugin);
  const releaseClipboard = isWorkspaceClipboardAction(action, { pluginId: targetSession.pluginId, appId: targetSession.app.id }) && (action.action === "copy" || action.action === "cut")
    ? subscribeWorkspaceClipboardWrites(`${targetSession.pluginId}#${targetSession.instanceId}`, fragment => {
      if (!isCurrentEffectOwner(actionOwner)) return false;
      core.clipboardFragmentRef.current = fragment;
      void writeSystemClipboardText(fragment, (notice) => core.showTransientNoticeRef.current(mediaClipboardNoticeTextV1(notice, core.uiLocaleRef.current), "warning", mediaClipboardNoticeCodeV1(notice)), () => isCurrentEffectOwner(actionOwner));
      return true;
    }) : undefined;
  const gesture = (action.args as Readonly<{ [GESTURE_WATCH_V1]?: GestureWatchV1 }> | null | undefined)?.[GESTURE_WATCH_V1];
  const release = (action.args as Readonly<{ [RELEASE_MARK_V1]?: number }> | null | undefined)?.[RELEASE_MARK_V1];
  if (release !== undefined) toolChoiceForShellV1(core.activeWindowIdRef).delivers(entry.provenance.inputSeq, release);
  const historyRows = () => programHistoryProjectionV1(historyStore.get(), programHistoryKeyV1(targetSession), EMPTY_SHELL_HISTORY_PROJECTION_V1).entries;
  const settleStaleTraversal = async (verb: HistoryVerbV1, before: ShellHistoryProjectionV1["entries"], commit?: InputCommitReceiptV1): Promise<InputOutcomeV1> => {
    await refreshHistorySnapshot({ pluginId: targetSession.pluginId, instanceId: targetSession.instanceId });
    if (historyTraversedV1(verb, before, historyRows())) return applied(commit);
    if (inputOriginNotifiesV1(entry.provenance.origin)) core.showTransientNotice(localizedLabelTextV1(historyLabels.notTraversed[verb], uiLocale), "warning", historyLabels.code);
    return refuse("not-applied", historyLabels.code, true);
  };
  const overtaken = (): InputOutcomeV1 => {
    if (inputActionNotifiesV1(entry.provenance.origin, action.action)) core.showTransientNotice(localizedLabelTextV1(historyLabels.overtaken, uiLocale), "warning", STALE_FAULT_CODE);
    return refuse("not-applied", STALE_FAULT_CODE, true);
  };
  let held: (() => void) | undefined;
  try {
    const origin = entry.provenance.origin, person = origin !== "guest" && origin !== "replay" && origin !== "tick";
    const commits = action.action !== "canvasPointerMove" && action.action !== "setCamera" && lifecycle?.taskTitle === undefined && !/^(export|import)/.test(action.action);
    if (operationDocumentCancellationTargetV1(action, targetSession.instanceId) === undefined) {
      if (commits) held = await plugin.commitHold?.(targetSession.instanceId, person, action.commandAddress !== undefined);
      else if (person) await plugin.commitTurn?.(targetSession.instanceId);
      else await plugin.commitSettled?.(targetSession.instanceId);
    }
    for (let attempt = 0; ; attempt += 1) {
      const lane = attempt === 0 ? undefined : await enterStaleLane(targetSession);
      let task: ReturnType<typeof beginDispatchedOperationTaskV1> | undefined;
      let taskAdmitted = false;
      let atWork: (() => void) | undefined;
      try {
      task = lifecycle?.taskTitle === undefined ? undefined : beginDispatchedOperationTaskV1({
        scope: core.documentTransferRef, title: lifecycle.taskTitle, actionId: action.commandAddress?.commandId ?? action.action, owner: targetSession.pluginId, instanceId: targetSession.instanceId,
        current: () => isCurrentEffectOwner(actionOwner),
        subscribe: listener => plugin.subscribeOperationCompletions(targetSession.instanceId, listener),
      });
      if (inputWindowIsCurrent?.() === false) return refuse("owner-mismatch", "input window was replaced");
      const rowsBefore = historyRows();
      let response: Awaited<ReturnType<typeof plugin.handleAction>>;
      if (entry.provenance.origin === "user" && action.action !== "canvasPointerMove" && action.action !== "setCamera") atWork = busySignV1.begin();
      try {
        const invocation = action.commandAddress
          ? { address: action.commandAddress, arguments: typeof action.args === "object" && action.args !== null ? action.args as Record<string, unknown> : {} }
          : windowActionInvocation({ ...targetSession, viewState: dispatchViewState }, action, dispatchExtraInstances, dispatchWindowId, expectedDocumentRevision);
        const currentOwner = isCurrentEffectOwner(actionOwner);
        const negotiated = browserMediaInvocationV1(invocation, targetSession, {
          zip: currentOwner && typeof plugin.queryInstance === "function",
          mesh: currentOwner && typeof plugin.openOriginalMediaIngress === "function" && typeof globalThis.indexedDB !== "undefined",
        });
        response = await invokeProgramInputV1(plugin, targetSession.instanceId, { ...action, args: negotiated.arguments }, () => JSON.stringify(negotiated), dispatchViewState, { order: causalOrderKeyV1(entry.provenance) });
      } catch (invokeError) {
        const verb = invokeError instanceof SemioFaultError ? staleHistoryVerbV1(action, invokeError.fault.code) : null;
        if (verb !== null) return await settleStaleTraversal(verb, rowsBefore);
        if (!(invokeError instanceof SemioFaultError) || invokeError.fault.code !== STALE_FAULT_CODE) throw invokeError;
        if (attempt < OVERTAKEN_RETRY_LIMIT_V1) continue;
        return overtaken();
      }
      const startedOperation = startedTypedOperationV1(response.output);
      releaseSourceWork?.admit(startedOperation?.operation);
      if (startedOperation !== undefined) noteShellOperationCauseV1(targetSession.pluginId, targetSession.instanceId, startedOperation.operation, entry.provenance.inputSeq);
      if (startedOperation !== undefined && !inputActionNotifiesV1(entry.provenance.origin, action.action)) quietOperationFaultsV1(targetSession.instanceId, startedOperation.operation);
      if (startedOperation !== undefined && isCurrentEffectOwner(actionOwner)) {
        const cancel = () => onAction(typedOperationCancellationActionV1(action, startedOperation), actionOrigin!, false, undefined, actionOwner);
        task?.admit(startedOperation.operation, cancel, startedOperation.generationValue);
        taskAdmitted = task !== undefined;
        lifecycle?.started({ operationId: startedOperation.operationId, generation: startedOperation.generation, cancel });
      }
      applyHistoryPatch(response.historyPatch, false, { pluginId: targetSession.pluginId, instanceId: targetSession.instanceId });
      if (inputWindowIsCurrent?.() !== false) applyLeftoverInteractionView(response.output, hostWindowId, targetSession);
      const rejectedNotice = historyOutputNoticeV1(response.output, programHistoryProjectionV1(historyStore.get(), programHistoryKeyV1(targetSession), EMPTY_SHELL_HISTORY_PROJECTION_V1).editCount);
      if (rejectedNotice !== null) core.showTransientNotice(rejectedNotice.text, rejectedNotice.kind, rejectedNotice.code);
      const ignoredRefusal = historySilentRefusalOfOutputV1(response.output);
      if (ignoredRefusal !== null) console.debug(`[os-shell] ${action.action} was ignored: ${ignoredRefusal}`);
      const needsHistoryRefresh = historyRefreshNeededV1(action.action, response.historyPatch);
      const ownsEffects = isCurrentEffectOwner(actionOwner);
      if (ownsEffects) {
        await applyHostEffects(response.requestedEffects ?? [], { ...targetSession, viewState: dispatchViewState }, resolveUiDirtyScope(response.uiScope), actionOwner);
      }
      const completion = await awaitOperationSettle(plugin, targetSession.instanceId, startedOperation?.operation);
      task?.settle(completion);
      atWork?.();
      if (action.action === "canvasPointerUp" || response.historyPatch?.upserts?.length || completion?.historyPatch?.upserts?.length) plugin.committed?.(targetSession.instanceId);
      if (startedOperation !== undefined && completion !== null) settleShellOperationCauseV1(targetSession.pluginId, targetSession.instanceId, startedOperation.operation, completion.fault !== undefined);
      if (needsHistoryRefresh) refreshHistorySnapshot({ pluginId: targetSession.pluginId, instanceId: targetSession.instanceId });
      const staleVerb = staleHistoryVerbV1(action, completion?.fault?.fault.code);
      if (staleVerb !== null && completion !== null) return programInputResultV1(await settleStaleTraversal(staleVerb, rowsBefore, inputCommitReceiptV1(completion.operation, completion.revision)), settledProgramOutputV1(response.output, startedOperation !== undefined, completion));
      if (completion?.fault?.fault.code === STALE_FAULT_CODE && attempt < OVERTAKEN_RETRY_LIMIT_V1) {
        releaseSourceWork?.finish();
        releaseSourceWork = holdSourceRevision(core, targetSession, plugin);
        continue;
      }
      held?.();
      if (completion?.fault?.fault.code === STALE_FAULT_CODE) return programInputResultV1(overtaken(), settledProgramOutputV1(response.output, startedOperation !== undefined, null));
      if (completion !== null) {
        if (completion.fault === undefined && completion.artifactPublished) gesture?.kept();
        else gesture?.lost();
      }
      if (completion?.fault !== undefined) {
        const declared = completion.fault.fault.code !== "interactive-job.worker-stalled" ? undefined : [...targetSession.app.commands, ...targetSession.app.windowKinds.flatMap((kind) => kind.actions)].find((candidate) => candidate.id === action.action);
        const interrupted = loadInterruptionTextV1(completion.fault.fault.code, entry.provenance.origin, core.uiLocaleRef.current, declared?.label ? resolveManifestLabel(declared.label, core.uiTerminologyRef.current, core.uiLocaleRef.current) : "");
        if (interrupted !== null) core.showTransientNotice(interrupted, "error", completion.fault.fault.code);
        if (ownsEffects && completion.fault.fault.code.startsWith("interactive-job.worker-")) await applyHostEffects([], { ...targetSession, viewState: dispatchViewState }, { kind: "full" }, actionOwner);
        return programInputResultV1(refuse("dispatch-failed", completion.fault.fault.code, true, inputDiagnosticV1(completion.fault.fault)), settledProgramOutputV1(response.output, startedOperation !== undefined, null));
      }
      if (startedOperation !== undefined && completion === null) return programInputResultV1(refuse("completion-unconfirmed"), settledProgramOutputV1(response.output, true, null));
      if (!ownsEffects) return programInputResultV1(applied(), settledProgramOutputV1(response.output, startedOperation !== undefined, completion));
      const loadRefusal = documentLoadRefusalDetailV1(actionOwner);
      if (loadRefusal !== undefined) return programInputResultV1(refuse("not-applied", loadRefusal, true), settledProgramOutputV1(response.output, startedOperation !== undefined, completion));
      return programInputResultV1(applied(completion === null ? undefined : inputCommitReceiptV1(completion.operation, completion.revision)), settledProgramOutputV1(response.output, startedOperation !== undefined, completion));

      } finally {
        if (!taskAdmitted) task?.end();
        atWork?.();
        lane?.();
      }
    }
  } catch (actionError) {
    gesture?.lost();
    let outcome: InputOutcomeV1;
    const diagnostic = actionError instanceof SemioFaultError ? inputDiagnosticV1(actionError.fault) : undefined;
    if (diagnostic?.code === COMMAND_INGRESS_CAPACITY_FAULT) {
      if (propagateFailure) throw actionError;
      return refuse("mutation-rejected", diagnostic.code, true, diagnostic, "retain", "debug");
    }
    const historyNotice = actionError instanceof SemioFaultError ? historyFaultNoticeV1(actionError.fault, programHistoryProjectionV1(historyStore.get(), programHistoryKeyV1(targetSession), EMPTY_SHELL_HISTORY_PROJECTION_V1).editCount) : null;
    const silentRefusal = actionError instanceof SemioFaultError ? historySilentRefusalOfFaultV1(actionError.fault) : null;
    const draftDisposition = actionError instanceof SemioFaultError ? historyInputDraftDispositionV1(actionError.fault) : undefined;
    const appNotice = actionError instanceof SemioFaultError ? dispatchFaultNoticeV1(actionError.fault, targetSession.app, uiTerminologyRef.current, isTypedOperationFault(actionError)) : null;
    if (core.isViewerReadOnlyFault(actionError)) {
      core.showTransientNotice(viewerReadOnlyNoticeText(uiLocale), "info", SURFACE_FAULT_CODES.ViewerReadOnly);
      outcome = refuse("viewer-read-only", undefined, true, diagnostic, draftDisposition);
    } else if (core.isMutationRejectedFault(actionError)) {
      core.showMutationRejectedNotice((actionError as SemioFaultError).fault);
      outcome = refuse("mutation-rejected", undefined, true, diagnostic, draftDisposition);
    } else if (silentRefusal !== null) {
      outcome = refuse("dispatch-failed", silentRefusal, true, diagnostic, draftDisposition);
    } else if (historyNotice !== null) {
      core.showTransientNotice(historyNotice.text, historyNotice.kind, historyNotice.code);
      outcome = refuse("dispatch-failed", faultRefusalDetailV1(historyNotice.code, (actionError as SemioFaultError).fault.message), true, diagnostic, draftDisposition);
    } else if (appNotice !== null) {
      if (inputOriginNotifiesV1(entry.provenance.origin)) core.showTransientNotice(appNotice.text, appNotice.kind, appNotice.code);
      outcome = refuse("dispatch-failed", faultRefusalDetailV1(appNotice.code, (actionError as SemioFaultError).fault.message), true, diagnostic);
    } else if (dropForSealedInstance(plugin, targetSession, "action failure", action.action)) {
      outcome = refuse("instance-sealed", `${targetSession.pluginId}#${targetSession.instanceId}`);
    } else if (dropForRetiredInstance(targetSession, `action ${action.action}`, actionError)) {
      outcome = refuse("instance-retired", `${targetSession.pluginId}#${targetSession.instanceId}`);
    } else {
      const { reason, detail, diagnostic, draftDisposition } = refusalReasonForError(actionError);
      outcome = refuse(reason, detail, false, diagnostic, draftDisposition);
    }
    if (propagateFailure) throw actionError;
    return outcome;
  } finally {
    held?.();
    releaseClipboard?.();
    releaseSourceWork?.finish();
    releaseActionWork();
    if (releaseSourceWork === null && OBSERVED_INTERACTION_ACTION_IDS.has(action.action)) observeLocalInteraction({ plugin, instanceId: targetSession.instanceId });
  }
}
