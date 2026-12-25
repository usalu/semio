/** 📥️ The host effects that bring a document in: archive loading and file open requests.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | useApplyHostEffects}: each function is one effect arm of the `applyHostEffects` pass, moved verbatim. */
import { encodePackValue } from "@semio-tech/framework/packs";
import { createHostedNaturalSourceSenderV1 } from "../../../🔌️PluginRuntime/📚️natural-source/🌐️hosted/🟦️.ts";
import { yieldPluginUiContinuation } from "../../../🔌️PluginRuntime/⏩️continuation-yield/🟦️.ts";
import { guestRefusalFaultV1, settledFaultNoticeV1 } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { naturalFileActionV1, sendNaturalFilesToActionV1 } from "./📚️natural-file-action/🟦️.ts";
import { SemioFaultError, type Effect } from "@semio-tech/framework";
import { preselectedFilesV1 } from "../../../🛠️ShellHelpers/🖼️media-clipboard/🟦️.ts";
import { programHistoryKeyV1 } from "../../🪟️spawned-program/🟦️.ts";
import { type ActiveSession } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { documentTransferNoticeCodeV1, documentLoadCancelledV1 } from "../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { fileChooserAllowedV1, FileOpenSizeRefusalV1, readSelectedFilesBoundedV1, requestFileOpen, requestFileSelectionV1 } from "../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { ownedEffectInvocationV1, type EffectDispatchOne, type EffectInvocationSink } from "../../../🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts";
import { programHistoryProjectionsWithLoadV1 } from "../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import { importOpenedFilesV1 } from "../../../🛠️ShellHelpers/🎞️media-import/🟦️.ts";
import { resolveManifestLabel } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { pickOriginalMedia } from "../../../🔌️PluginRuntime/🚚️handle-turn-drive/original-media-pick.ts";
import { originalMediaRequest } from "../../../🔌️PluginRuntime/🚚️handle-turn-drive/original-media-wire.ts";
import { createSignedOriginalMediaExchange } from "../../../🔌️PluginRuntime/🚚️handle-turn-drive/signed-original-media-exchange.ts";
import { parseSignedOriginalMediaLoan } from "@semio-tech/framework/browser-bundle/action-handoff";
import { coerceWireBytes } from "../../../🔌️PluginRuntime/🟦️.tsx";
import type { ShellCoreAfterSpawnedSession } from "../../🛫️spawned-session/🟦️.ts";
import { documentLoadRunningV1, noteDocumentLoadEndV1 } from "../../⏳️document-load-gate/🟦️.ts";
import { exampleRestoredAfterUnappliedLoadV1, noteReplacedExampleV1 } from "../../../🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts";
import { startedTypedOperationV1, typedOperationCancellationActionV1, type DocumentLoadOperationV1 } from "../../🏁️operation-settle/🟦️.ts";
import { beginDispatchedOperationTaskV1 } from "../../🏁️operation-settle/🧵️tasks/🟦️.ts";
import type { OpenDocumentSession } from "../../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";
import { selectedFileDispatchV1, selectedFileReplacementV1, type SelectedFileRegistryV1 } from "../🎟️selected-file-operations/🟦️.ts";

/** 🧵️ Dispatches one import action and keeps the operation it starts as a cancellable task until that operation ends. An aborted `signal` cancels the operation too, also when it is admitted only afterwards. */
async function dispatchOwnedImportV1({ core, handle, session, effectOwner, current, title, action, signal, apply, dispatch }: {
  readonly core: ShellCoreAfterSpawnedSession;
  readonly handle: OpenDocumentSession["plugin"];
  readonly session: ActiveSession;
  readonly effectOwner: ReturnType<ShellCoreAfterSpawnedSession["captureEffectOwner"]>;
  readonly current: () => boolean;
  readonly title: string;
  readonly action: string;
  readonly signal: AbortSignal;
  readonly apply: EffectInvocationSink;
  readonly dispatch: (sink: EffectInvocationSink) => Promise<void>;
}): Promise<void> {
  const task = beginDispatchedOperationTaskV1({
    title, actionId: action, owner: session.pluginId, instanceId: session.instanceId, current, revealMs: core.operationRevealDelay,
    subscribe: (listener) => handle.subscribeOperationCompletions(session.instanceId, listener),
    subscribeTerminal: (listener) => handle.subscribeOperationTerminals(session.instanceId, listener),
  });
  let admitted = false;
  signal.addEventListener("abort", task.cancel, { once: true });
  try {
    await dispatch(async (response, target) => {
      const started = startedTypedOperationV1(response.output);
      if (started !== undefined && !admitted) {
        admitted = true;
        const cancellation = typedOperationCancellationActionV1({ controllerId: session.app.controllerId, action }, started);
        task.admit(started.operation, () => core.onActionRef.current(cancellation, effectOwner.source ?? undefined, false, undefined, effectOwner), started.generationValue);
        if (signal.aborted) task.cancel();
      }
      await apply(response, target);
    });
  } finally {
    signal.removeEventListener("abort", task.cancel);
    if (!admitted) task.end();
  }
}

/**
 * 📦️ Loads a pack and spr pair through the program's stepped archive loader with progress and cancellation.
 *
 * 🚧️ `Effect::LoadDocument` is pack+spr bytes only (no JSON-text fallback exists on the wire) and loads through the
 * stepped archive load — a program without `loadAppDocumentArchive` simply cannot receive this effect.
 */
export async function applyLoadDocumentEffect({ loadedPlugins, uiTerminologyRef, uiLocaleRef, historyStore, loadDocumentPair, isCurrentEffectOwner, refreshHistorySnapshot, baseSession, effect, core, effectOwner, operation, selectedFileOperations }: Pick<ShellCoreAfterSpawnedSession, "loadedPlugins" | "uiTerminologyRef" | "uiLocaleRef" | "historyStore" | "loadDocumentPair" | "isCurrentEffectOwner" | "refreshHistorySnapshot"> & {
  readonly baseSession: ActiveSession;
  readonly effect: Extract<Effect, Readonly<Record<"loadDocument", unknown>>>;
  readonly core: ShellCoreAfterSpawnedSession;
  readonly effectOwner: ReturnType<ShellCoreAfterSpawnedSession["captureEffectOwner"]>;
  readonly operation?: DocumentLoadOperationV1;
  readonly selectedFileOperations: SelectedFileRegistryV1<OpenDocumentSession["plugin"], OpenDocumentSession>;
}) {
  const pluginEntry = loadedPlugins.find((entry) => entry.handle.pluginId === baseSession.pluginId);
  const payload = effect.loadDocument;
  if (payload.pack && payload.spr && pluginEntry?.handle.loadAppDocumentArchive) {
    const packBytes = coerceWireBytes(payload.pack);
    const sprBytes = coerceWireBytes(payload.spr);
    const file = resolveManifestLabel(baseSession.app.label, uiTerminologyRef.current, uiLocaleRef.current) || baseSession.app.id;
    const current = () => isCurrentEffectOwner(effectOwner);
    if (operation !== undefined && operation.instanceId !== baseSession.instanceId) return false;
    const task = core.documentTransferRef.current.trackDocumentTransfer(file, baseSession.pluginId);
    const ownedLoad = operation === undefined ? undefined : core.operationDocumentLoads.begin(baseSession.pluginId, operation, current);
    if (operation !== undefined && ownedLoad === undefined) { task.finish(); return false; }
    const signal = ownedLoad === undefined ? task.signal : AbortSignal.any([task.signal, ownedLoad.signal]);
    signal.addEventListener("abort", () => core.documentLoadGateRef.current.markCancelling(baseSession.pluginId, baseSession.instanceId), { once: true });
    const exampleKey = programHistoryKeyV1(baseSession);
    const committed = core.committedExamplesByProgramRef.current.get(exampleKey);
    const replacedExample = (committed !== undefined && committed.inputSeq === effectOwner.inputSeq ? core.exampleBeforePickByProgramRef.current.get(exampleKey) : committed?.exampleId) ?? "";
    let restored = false;
    const restoreExample = () => {
      if (restored || core.focusedExampleProgramRef.current !== exampleKey) return;
      restored = true;
      const restoration = exampleRestoredAfterUnappliedLoadV1(core.exampleBeforePickByProgramRef.current.get(exampleKey), core.committedExamplesByProgramRef.current.get(exampleKey));
      if (restoration === undefined) return;
      core.committedExamplesByProgramRef.current.set(exampleKey, restoration.memory);
      core.exampleBeforePickByProgramRef.current.delete(exampleKey);
      core.dispatch({ type: "SET_ACTIVE_EXAMPLE_ID", value: restoration.visibleExampleId });
    };
    const showLoad = (load: { readonly completed: number; readonly total: number } | null) => historyStore.update((projections) => programHistoryProjectionsWithLoadV1(projections, programHistoryKeyV1(baseSession), load));
    let reportedFailure: { readonly error: unknown; readonly cancelled: boolean } | undefined;
    const reportLoadFailure = (error: unknown) => {
      if (reportedFailure !== undefined) return reportedFailure.cancelled;
      const cancelled = documentLoadCancelledV1(error, signal);
      reportedFailure = { error, cancelled };
      console.warn(`[os-shell] ${documentTransferNoticeCodeV1(cancelled ? "load-cancelled" : "load-failed")} ${baseSession.pluginId}#${baseSession.instanceId}`, error);
      core.documentTransferRef.current.notifyDocumentTransfer(cancelled ? "load-cancelled" : "load-failed", file, cancelled ? "info" : "error");
      return cancelled;
    };
    try {
      signal.throwIfAborted();
      const persistenceCurrent = () => current() && effectOwner.plugin === pluginEntry.handle && effectOwner.session.pluginId === baseSession.pluginId && effectOwner.session.instanceId === baseSession.instanceId;
      const selected = await selectedFileReplacementV1(selectedFileOperations, core.openDocumentSessionsRef.current, pluginEntry.handle, baseSession.instanceId, operation, persistenceCurrent, signal);
      signal.throwIfAborted();
      let persistenceFailure: { error: unknown } | undefined;
      const loaded = await loadDocumentPair(pluginEntry.handle, baseSession.instanceId, packBytes, sprBytes, current, { signal, loadFailed: reportLoadFailure, onCommitted: selected === undefined ? undefined : async (key, entry) => {
        if (key !== selected.key || entry !== selected.entry || !persistenceCurrent() || core.openDocumentSessionsRef.current.get(key) !== entry) return;
        try { await entry.persistence.published(); } catch (error) { persistenceFailure = { error }; }
      }, progress: (status) => { task.progress(status.completed, status.total > 0 ? status.total : null); const stopping = core.documentLoadGateRef.current.cancelling(baseSession.pluginId, baseSession.instanceId) || status.state === "cancelled"; showLoad(documentLoadRunningV1(status.state) && !stopping ? status : null); if (stopping) restoreExample(); } });
      ownedLoad?.finish(loaded);
      if (persistenceFailure !== undefined && selected !== undefined) core.failDocumentBackbone(selected.key, selected.entry, persistenceFailure.error);
      if (loaded && sprBytes.length > 0) noteReplacedExampleV1(core.committedExamplesByProgramRef, exampleKey, replacedExample);
      if (loaded) { core.exampleBeforePickByProgramRef.current.delete(exampleKey); await refreshHistorySnapshot(baseSession); }
      return loaded;
    } catch (error) {
      if (reportedFailure !== undefined && reportedFailure.error !== error) console.warn("[os-shell] attached document recovery failed", error);
      const cancelled = reportLoadFailure(error);
      noteDocumentLoadEndV1(effectOwner, cancelled);
      if (!cancelled) restoreExample();
    } finally {
      ownedLoad?.finish(false);
      showLoad(null);
      task.finish();
    }
  } else {
    console.error("[os-shell] loadDocument: program has no archive loader", baseSession.pluginId, Object.keys(payload));
  }
  return false;
}

/** 🚫️ The refusal the program itself gave for a file, `null` for a transfer fault (file unreadable, connection lost). */
function programRefusalV1(error: unknown) {
  if (error instanceof SemioFaultError) return ["edge", "renderer", "os"].includes(error.fault.origin) ? null : error.fault;
  return error instanceof Error ? guestRefusalFaultV1(error.message) : null;
}

/** 📂️ Reads the files the user picks and imports them through the program's import action. */
export async function applyRequestFileOpenEffect(request: Parameters<typeof importRequestedFilesV1>[0]): Promise<void> {
  if (preselectedFilesV1(request.effect) === undefined && !fileChooserAllowedV1()) {
    request.core.documentTransferRef.current.notifyDocumentTransfer("file-chooser-blocked", "", "warning", {
      retry: () => { void applyRequestFileOpenEffect(request).catch((error: unknown) => console.error("[os-shell] file chooser retry failed", error)); },
    });
    return;
  }
  await importRequestedFilesV1(request);
}

/** 📥️ Takes the files of one open request, picked or dropped, into the program. */
async function importRequestedFilesV1({ loadedPlugins, isCurrentEffectOwner, resolvedTargetViewState, effect, baseSession, core, applyDeferredResponse, effectOwner, selectedFileOperations, uiTerminologyRef, showTransientNoticeRef }: Pick<ShellCoreAfterSpawnedSession, "uiTerminologyRef" | "showTransientNoticeRef" | "loadedPlugins" | "isCurrentEffectOwner" | "resolvedTargetViewState"> & {
  readonly effect: Extract<Effect, Readonly<Record<"requestFileOpen", unknown>>>;
  readonly baseSession: ActiveSession;
  readonly core: ShellCoreAfterSpawnedSession;
  readonly applyDeferredResponse: EffectInvocationSink;
  readonly selectedFileOperations: SelectedFileRegistryV1<OpenDocumentSession["plugin"], OpenDocumentSession>;
  readonly effectOwner: ReturnType<ShellCoreAfterSpawnedSession["captureEffectOwner"]>;
}) {
  const { accept, readAs, importAction, multiple, args, maxFileBytes } = effect.requestFileOpen;
  const filter = accept || ".spk,.dsl,.ops,application/octet-stream";
  const actor = effectOwner.browserActor === undefined ? null : core.directBrowserActorForSession(baseSession);
  if (effectOwner.browserActor !== undefined && (actor === null || !isCurrentEffectOwner(effectOwner))) return;
  if (typeof args === "object" && args !== null && "originalMedia" in args) {
    const issued = args.originalMedia;
    const current = () => isCurrentEffectOwner(effectOwner) && (effectOwner.browserActor?.current() ?? true);
    const host = loadedPlugins.find((entry) => entry.handle.pluginId === baseSession.pluginId)?.handle;
    if (!current()) return;
    if (multiple) throw new Error("original-media.selection-count");
    const request = originalMediaRequest(issued, baseSession.instanceId);
    const exchange = actor !== null ? (() => {
      const cross = effectOwner.browserActor?.crossOriginalMedia;
      if (!cross) throw new Error("original-media.signed-ingress-unavailable");
      const signed = parseSignedOriginalMediaLoan(issued, actor.retained.scope.documentId);
      return createSignedOriginalMediaExchange(signed, { current, active: () => actor.current(), dispatch: cross, publish: result => core.publishBrowserActorResult(actor, result, effectOwner) });
    })() : (() => {
      if (!host?.openOriginalMediaIngress) throw new Error("original-media.host-unavailable");
      if (effectOwner.plugin !== host || effectOwner.session.pluginId !== baseSession.pluginId || effectOwner.session.instanceId !== baseSession.instanceId) throw new Error("original-media.owner-mismatch");
      return host.openOriginalMediaIngress(baseSession.instanceId, request);
    })();
    const transfers = core.documentTransferRef.current;
    let pickedName = "";
    try {
      const status = await pickOriginalMedia(request, exchange, () => requestFileSelectionV1(filter), current, (file) => {
        pickedName = file.name;
        return transfers.trackDocumentTransfer(file.name, baseSession.pluginId);
      });
      if (status === "cancelled" && pickedName) transfers.notifyDocumentTransfer("import-cancelled", pickedName, "info");
    } catch (error) {
      if (!pickedName) throw error;
      const code = error instanceof Error && error.message === "The selected media exceeds its admitted source extent" ? "import-size-limit" : "import-failed";
      if (code === "import-failed") console.warn(`[os-shell] ${documentTransferNoticeCodeV1(code)} ${baseSession.pluginId}#${baseSession.instanceId}: ${error instanceof Error ? error.message : String(error)}`, error);
      transfers.notifyDocumentTransfer(code, pickedName, "error");
    }
    return;
  }
  const fileAction = naturalFileActionV1(baseSession.app, importAction || "importSnapshot");
  if (fileAction !== null) {
    const local = actor === null ? loadedPlugins.find((entry) => entry.handle.pluginId === baseSession.pluginId)?.handle : undefined;
    const hosted = actor === null ? undefined : effectOwner.browserActor?.crossNaturalSource;
    const send = actor === null ? local?.sendNaturalSourceAction : hosted && createHostedNaturalSourceSenderV1({
      cross: hosted, publish: (result) => core.publishBrowserActorResult(actor, result, effectOwner), yieldTurn: yieldPluginUiContinuation, now: () => performance.now(),
    });
    const files = preselectedFilesV1(effect) ?? await requestFileSelectionV1(filter, multiple);
    const transfers = core.documentTransferRef.current;
    if (send === undefined) {
      for (const file of files) transfers.notifyDocumentTransfer("action-file-failed", file.name, "error");
      return;
    }
    await sendNaturalFilesToActionV1({
      spec: fileAction, actionId: importAction || "importSnapshot", args: encodePackValue(args ?? {}), instanceId: baseSession.instanceId,
      send, files, word: (told) => settledFaultNoticeV1(told, baseSession.app, uiTerminologyRef.current), show: (words) => showTransientNoticeRef.current(words.text, words.kind, words.code),
      notify: (notice, name, options) => transfers.notifyDocumentTransfer(notice, name, notice === "import-cancelled" ? "info" : "error", options),
      track: (name) => transfers.trackDocumentTransfer(name, baseSession.pluginId),
      current: () => isCurrentEffectOwner(effectOwner) && (actor === null
        ? effectOwner.plugin === local && effectOwner.session.instanceId === baseSession.instanceId
        : effectOwner.browserActor?.current() === true),
    });
    return;
  }
  const selected = preselectedFilesV1(effect) ?? (maxFileBytes === undefined ? undefined : await requestFileSelectionV1(filter, multiple));
  const unbounded = selected === undefined ? await requestFileOpen(filter, readAs, multiple) : [];
  const picked = selected ?? unbounded;
  if (picked.length === 0 || !isCurrentEffectOwner(effectOwner)) return;
  const pluginEntry = loadedPlugins.find((entry) => entry.handle.pluginId === baseSession.pluginId);
  if (!pluginEntry || (actor === null && (effectOwner.plugin !== pluginEntry.handle || effectOwner.session.pluginId !== baseSession.pluginId || effectOwner.session.instanceId !== baseSession.instanceId))) return;

  const transfers = core.documentTransferRef.current;
  const current = () => isCurrentEffectOwner(effectOwner);
  const title = picked.map((file) => file.name).join(", ");
  const task = transfers.trackDocumentTransfer(title, baseSession.pluginId);
  const phaseProgress = (start: number) => (completed: number, total: number | null) =>
    task.progress(start + (total ? Math.round(50 * completed / total) : 0), 100);
  try {
    const opened = selected === undefined || maxFileBytes === undefined ? unbounded :
      await readSelectedFilesBoundedV1(selected, readAs, maxFileBytes, { signal: task.signal, progress: phaseProgress(0) });
    const dispatchOne: EffectDispatchOne = actor === null
      ? (action, args) => dispatchOwnedImportV1({
        core, handle: pluginEntry.handle, session: baseSession, effectOwner, current, title, action, signal: task.signal, apply: applyDeferredResponse,
        dispatch: (sink) => selectedFileDispatchV1(selectedFileOperations, core.openDocumentSessionsRef.current, pluginEntry.handle, baseSession.instanceId, current, [pluginEntry, baseSession, sink, current, resolvedTargetViewState, { causedBy: effectOwner.inputSeq, windowId: baseSession.viewState.windowId ?? null }])(action, args),
      })
      : async (action, args) => {
        if (!isCurrentEffectOwner(effectOwner)) throw new Error("action-owner-mismatch: selected file owner retired");
        const viewState = resolvedTargetViewState(baseSession);
        const invocation = ownedEffectInvocationV1({ ...baseSession, viewState }, action, args);
        const result = await core.dispatchDirectBrowserActorCommand(actor, invocation, viewState, effectOwner.inputSeq);
        if (result.outcome === "rejected") throw new Error(result.reason);
      };
    const status = await importOpenedFilesV1(baseSession.app, opened, importAction || "importSnapshot", Boolean(multiple), dispatchOne, task.signal, selected === undefined ? task.progress : phaseProgress(50), args as Readonly<Record<string, unknown>> | undefined);
    if (status === "cancelled") transfers.notifyDocumentTransfer("import-cancelled", picked[0]!.name, "info");
  } catch (error) {
    const refusal = documentLoadCancelledV1(error, task.signal) ? null : programRefusalV1(error);
    if (refusal !== null) {
      const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current);
      showTransientNoticeRef.current(notice.text, notice.kind === "fatal" ? "error" : notice.kind, notice.code);
      return;
    }
    if (selected === undefined) throw error;
    if (error instanceof FileOpenSizeRefusalV1) {
      transfers.notifyDocumentTransfer("import-size-limit", error.fileName, "error", { maximumBytes: error.maximumBytes });
    } else {
      const cancelled = documentLoadCancelledV1(error, task.signal);
      transfers.notifyDocumentTransfer(cancelled ? "import-cancelled" : "import-failed", picked[0]!.name, cancelled ? "info" : "error");
    }
  } finally {
    task.finish();
  }
}
