/** 📥️ The host effects that bring a document in: archive loading and file open requests.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | useApplyHostEffects}: each function is one effect arm of the `applyHostEffects` pass, moved verbatim. */
import { supersedeGateV1 } from "../../../🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts";
import { encodePackValue } from "@semio-tech/framework/packs";
import { createHostedNaturalSourceSenderV1 } from "../../../🔌️PluginRuntime/📚️natural-source/🌐️hosted/🟦️.ts";
import { yieldPluginUiContinuation } from "../../../🔌️PluginRuntime/⏩️continuation-yield/🟦️.ts";
import { localizedLabelTextV1 } from "../../📣️replay-refusal/🟦️.ts";
import { trackFileIntakeV1 } from "../../🏁️operation-settle/📥️handoff/intake.ts";
import { currentShellLocaleV1 } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { guestRefusalFaultV1, settledFaultNoticeV1 } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { naturalFileActionV1, naturalFilePickerAcceptV1, sendNaturalFilesToActionV1 } from "./📚️natural-file-action/🟦️.ts";
import { examplesForApp, SemioFaultError, type Effect } from "@semio-tech/framework";
import { acceptsDroppedFileV1, droppedDocumentSetLimitV1, hasDroppedPickV1, takeDroppedPickV1 } from "../../../🛠️ShellHelpers/🛬️file-drop-port/🟦️.ts";
import { preselectedEffectV1, preselectedFilesV1 } from "../../../🛠️ShellHelpers/🖼️media-clipboard/🟦️.ts";
import { oversizedPictureV1, oversizedPictureWordsV1, pictureMaximumPixelsV1 } from "../../../🛠️ShellHelpers/📐️picture-limit/🟦️.ts";
import { programHistoryKeyV1, programHistoryProjectionV1 } from "../../🪟️spawned-program/🟦️.ts";
import { type ActiveSession } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { documentTransferNoticeTextV1, documentTransferNoticeCodeV1, documentLoadCancelledV1 } from "../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { fileChooserAllowedV1, FileOpenSizeRefusalV1, type FilePreparationProgressV1, NATURAL_FILE_BROWSER_MAXIMUM_BYTES_V1, readSelectedFilesBoundedV1, requestFileOpen, requestFileSelectionV1 } from "../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { ownedEffectInvocationV1, type EffectDispatchOne, type EffectInvocationSink } from "../../../🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts";
import { EMPTY_SHELL_HISTORY_PROJECTION_V1, programHistoryProjectionsWithLoadV1 } from "../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import { exceedsCommandWireV1, importOpenedFilesV1, trackImportPickControlsV1, reserveImportPickV1, beginReservedImportPickV1, awaitImportPickTerminalV1, importChunkCompletesFileV1, IMPORT_ABORT_ACTION_ID } from "../../../🛠️ShellHelpers/🎞️media-import/🟦️.ts";
import { browserPictureCodec, PICTURE_INLINE_LOCAL, PICTURE_PREVIEW, picturePortV1, readImportedFilesV1, type ImportedFileV1 } from "../../../🛠️ShellHelpers/📷️picture-import/🟦️.ts";
import { svgPictureFileV1, svgPicturePortV1 } from "../../../🛠️ShellHelpers/🖋️svg-picture/🟦️.ts";
import { localDocumentOriginals } from "../../../🛠️ShellHelpers/🗄️document-originals/🟦️.ts";
import { hubDocumentOriginalKeeper } from "../../🧵️backbone-worker/📤️original-upload/🟦️.ts";
import { byteFileAboveV1, fileCatalogSchemaV1 } from "../../../🛠️ShellHelpers/🗂️byte-file-import/📜️declaration.ts";
import { createByteFileStagingV1, retireSavedByteFilesV1, trackSubmittedByteFileV1, type SubmittedByteFileV1 } from "../../../🛠️ShellHelpers/🗂️byte-file-import/🟦️.ts";
import { pickPortableCatalogV1, PortableCatalogBindingRefusal, PORTABLE_CATALOG_NAME } from "../../../🛠️ShellHelpers/🎒️portable-catalog/🟦️.ts";
import { declaresObjFileSetV1, modelFileAsGlbV1, modelFileSetAsGlbV1, modelFileSetPickerV1, modelFilesV1, modelSelectionV1, normalizedOriginalModelV1, validatePickedModelsV1, validatesPickedModelsV1 } from "../../../🛠️ShellHelpers/🧊️model-file/🟦️.ts";
import { ModelFault } from "../../../🛠️ShellHelpers/🧊️model-file/🔄️conversion/🟦️.ts";
import { BlobStoreFault } from "../../../../../../🏪️store/👷️worker/🧱️blob-cache/🧬️schema/🟦️.ts";
import { resolveManifestLabel } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { originalMediaFailureNoticeV1, pickOriginalMedia } from "../../../🔌️PluginRuntime/🚚️handle-turn-drive/original-media-pick.ts";
import { requestedMeshPreviewV1, signedOriginalMeshPreviewV1 } from "./📎️mesh-preview.ts";
import { OriginalMediaReadRefusal } from "../../../🔌️PluginRuntime/🚚️handle-turn-drive/original-media-sender.ts";
import { originalMediaRequest } from "../../../🔌️PluginRuntime/🚚️handle-turn-drive/original-media-wire.ts";
import { createSignedOriginalMediaExchange } from "../../../🔌️PluginRuntime/🚚️handle-turn-drive/signed-original-media-exchange.ts";
import { parseSignedOriginalMediaLoan } from "@semio-tech/framework/browser-bundle/action-handoff";
import { coerceWireBytes } from "../../../🔌️PluginRuntime/🟦️.tsx";
import type { ShellCoreAfterSpawnedSession } from "../../🛫️spawned-session/🟦️.ts";
import { documentLoadRunningV1, noteDocumentLoadEndV1 } from "../../⏳️document-load-gate/🟦️.ts";
import { exampleRestoredAfterUnappliedLoadV1, noteReplacedExampleV1 } from "../../../🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts";
import { typedOperationFaultError } from "../../../🔌️PluginRuntime/📬️typed-result/🟦️.ts";
import { startedTypedOperationV1, typedOperationCancellationActionV1, type DocumentLoadOperationV1 } from "../../🏁️operation-settle/🟦️.ts";
import { backgroundWorkOvertakenV1 } from "../../🏁️operation-settle/background-fault.ts";
import { beginDispatchedOperationTaskV1, beginOperationTaskV1 } from "../../🏁️operation-settle/🧵️tasks/🟦️.ts";
import type { OpenDocumentSession } from "../../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";
import { selectedFileRefusalNoticeV1, selectedFileDispatchV1, selectedFileReplacementV1, type SelectedFileRegistryV1 } from "../🎟️selected-file-operations/🟦️.ts";
import { identicalImportTextV1, importOutcomeV1, noteHostAnswerV1, watchHostAnswersV1 } from "./🛬️import-outcome/🟦️.ts";
import { offerReplacedUndoV1, replacedNoticeWordsV1, sameDocumentStateV1 } from "./🔔️replaced-notice/🟦️.ts";
import { emptyDocumentArchiveV1 } from "../../🆕️new-document/🟦️.ts";
import { encodeWindowActionInvocation } from "../../📨️window-invocation/🟦️.ts";
import { appOffersRegisteredExamples, buildActiveExampleAction, EMPTY_EXAMPLE_ID } from "../../../🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts";
import { importLandingV1 } from "./🚦️import-landing/🟦️.ts";
import { uniqueProgramDocumentV1 } from "../../🪟️spawned-program/document-owner.ts";
import { showPendingImportV1 } from "../../../🛠️ShellHelpers/🫥️pending-picture/🟦️.tsx";
import { takeNewDocumentFallbackV1 } from "../../🆕️new-document/🟦️.ts";

const IMPORT_RERUN_LIMIT = 8;
const IMPORT_SETTLE_WAITS = 20;
const IMPORT_CANCEL_GRACE_MS = 5_000;
const importLanes = new WeakMap<OpenDocumentSession["plugin"], Map<number, Promise<void>>>();
const importBatchLanes = new WeakMap<OpenDocumentSession["plugin"], Map<number, Promise<void>>>();

/** 🛤️ Imports of one program instance take turns, each against the document the previous one left. */
async function enterImportLane(handle: OpenDocumentSession["plugin"], instanceId: number, signal?: AbortSignal, registry = importLanes): Promise<Readonly<{ release: () => void }>> {
  signal?.throwIfAborted();
  const lanes = registry.get(handle) ?? new Map<number, Promise<void>>();
  registry.set(handle, lanes);
  const previous = lanes.get(instanceId);
  const { promise, resolve } = Promise.withResolvers<void>();
  lanes.set(instanceId, promise);
  const release = () => {
    if (lanes.get(instanceId) === promise) lanes.delete(instanceId);
    resolve();
  };
  if (previous !== undefined && signal !== undefined) {
    const interrupted = Promise.withResolvers<void>();
    const cancel = () => interrupted.reject(signal.reason);
    if (signal.aborted) cancel();
    else signal.addEventListener("abort", cancel, { once: true });
    try {
      await Promise.race([previous, interrupted.promise]);
      signal.throwIfAborted();
    } catch (error) {
      void previous.then(release);
      throw error;
    } finally {
      signal.removeEventListener("abort", cancel);
    }
  } else {
    await previous;
  }
  return { release };
}

const pictureSelections = new WeakMap<OpenDocumentSession["plugin"], Map<number, AbortController>>();

const documentSelections = new WeakMap<OpenDocumentSession["plugin"], Map<number, AbortController>>();

function reserveFileSelectionV1(registry: typeof pictureSelections, handle: OpenDocumentSession["plugin"], instanceId: number) {
  const entries = registry.get(handle) ?? new Map<number, AbortController>();
  registry.set(handle, entries);
  const controller = new AbortController();
  const previous = entries.get(instanceId);
  entries.set(instanceId, controller);
  previous?.abort();
  return {
    signal: controller.signal,
    release: () => { if (entries.get(instanceId) === controller) entries.delete(instanceId); },
  };
}

class ImportPickUnconfirmedV1 extends Error {}

/** 🔁️ Dispatches one import in its turn and returns once it is admitted; an import a newer document overtook runs again until it lands, and one that never lands is told as failed. A large picture runs past one settle watchdog, so the import waits
 * {@link IMPORT_SETTLE_WAITS} of them before it is called unconfirmed. */
async function dispatchOwnedImportV1(owned: Omit<Parameters<typeof admitOwnedImportV1>[0], "cancelRequested"> & { readonly landing: (settled: Promise<boolean>) => void; readonly missingTerminal?: () => void; readonly reportOwnedFeedback?: () => void; readonly discardRefused?: () => Promise<void>; readonly retireCovered?: () => Promise<void> }): Promise<void> {
  const { promise: abandoned, resolve: abandon } = Promise.withResolvers<null>();
  let givenUp = false;
  let cancelDeadline: ReturnType<typeof setTimeout> | undefined;
  const request = { ...owned, cancelRequested: () => { cancelDeadline ??= setTimeout(() => { givenUp = true; abandon(null); }, IMPORT_CANCEL_GRACE_MS); } };
  const { core, handle, session, current, title, signal, landing } = request;
  const lane = await enterImportLane(handle, session.instanceId, signal);
  const releaseWork = core.sessionWorkRef.current.begin(session.pluginId, session.instanceId, "typed-operation");
  const end = (): void => {
    clearTimeout(cancelDeadline);
    lane.release();
    releaseWork();
  };
  let running = false;
  try {
    signal.throwIfAborted();
    const first = await admitOwnedImportV1(request);
    if (first === undefined) {
      if (request.missingTerminal !== undefined) {
        request.missingTerminal();
        throw new ImportPickUnconfirmedV1("import-pick.file-unconfirmed");
      }
      return;
    }
    running = true;
    landing((async () => {
      let operation: typeof first | undefined = first;
      for (let run = 0; operation !== undefined; run += 1) {
        const settleLifetime = owned.cancellationOwner === undefined ? undefined : new AbortController();
        const settle = async () => {
          for (let wait = 1; ; wait += 1) {
            const completion = await Promise.race([core.awaitOperationSettle(handle, session.instanceId, operation!.id, settleLifetime?.signal ?? signal), abandoned]);
            if (completion !== null || signal.aborted || givenUp || !current() || wait >= IMPORT_SETTLE_WAITS) return completion;
          }
        };
        const active = operation;
        let release: (() => void) | undefined;
        const timer = setTimeout(() => {
          if (!current() || signal.aborted) return;
          const locale = currentShellLocaleV1();
          release = core.holdTransientNotice?.(documentTransferNoticeTextV1("importing", title, locale), documentTransferNoticeCodeV1("importing"), {
            label: localizedLabelTextV1({ en: "Cancel", de: "Abbrechen" }, locale),
            run: () => { if (current() && !signal.aborted) active.cancel(); },
          });
        }, core.operationRevealDelay);
        const completion = await settle().finally(() => {
          settleLifetime?.abort();
          clearTimeout(timer);
          release?.();
          active.end();
        });
        if (completion?.fault?.fault.code === "operation.cancelled" || (completion === null && givenUp)) {
          if (completion !== null && owned.discardRefused !== undefined) await owned.discardRefused();
          if (current() && !signal.aborted) core.documentTransferRef.current.notifyDocumentTransfer("import-cancelled", title, "info");
          return false;
        }
        const landed = importLandingV1(completion, signal.aborted || !current(), backgroundWorkOvertakenV1);
        if (landed.kind === "landed") {
          await owned.retireCovered?.();
          if (current() && !signal.aborted && completion?.requestedEffects?.some((effect) => typeof effect === "object" && effect !== null && (
            ("notify" in effect && Boolean(effect.notify.message)) ||
            ("loadDocument" in effect && Boolean(handle.loadAppDocumentArchive && effect.loadDocument.pack && effect.loadDocument.spr))
          ))) request.reportOwnedFeedback?.();
          return true;
        }
        if (landed.kind === "unconfirmed") {
          core.documentTransferRef.current.notifyDocumentTransfer("import-unconfirmed", title, "warning");
          return false;
        }
        if (landed.kind === "refused") {
          if (owned.discardRefused !== undefined) await owned.discardRefused();
          const reason = settledFaultNoticeV1(landed.fault, session.app, core.uiTerminologyRef.current).text;
          core.documentTransferRef.current.notifyDocumentTransfer("action-file-failed", title, "error", { detail: reason });
          return false;
        }
        if (run === IMPORT_RERUN_LIMIT) throw new Error(landed.code);
        operation = await admitOwnedImportV1(request);
      }
      return true;
    })().catch((error: unknown) => {
      const cancelled = documentLoadCancelledV1(error, signal);
      if (!cancelled) console.warn(`[os-shell] import of ${title} did not land`, error);
      core.documentTransferRef.current.notifyDocumentTransfer(cancelled ? "import-cancelled" : "import-failed", title, cancelled ? "info" : "error");
      return false;
    }).finally(end));
  } finally {
    if (!running) end();
  }
}

/** 🧵️ Dispatches one import action, keeps the operation it starts as a cancellable task until that operation ends and answers its id. An aborted `signal` cancels the operation too, also when it is admitted only afterwards. */
async function admitOwnedImportV1({ core, handle, session, effectOwner, current, cancellationOwner, title, action, signal, apply, dispatch, cancelRequested }: {
  readonly cancelRequested: () => void;
  readonly cancellationOwner?: () => boolean;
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
}): Promise<Readonly<{ id: bigint; end: () => void; cancel: () => void }> | undefined> {
  const task = beginDispatchedOperationTaskV1({
    scope: core.documentTransferRef, title, actionId: action, owner: session.pluginId, instanceId: session.instanceId, current: cancellationOwner ?? current, signal, revealMs: core.operationRevealDelay,
    subscribe: (listener) => handle.subscribeOperationCompletions(session.instanceId, listener),
    subscribeTerminal: (listener) => handle.subscribeOperationTerminals(session.instanceId, listener),
  });
  let admitted: bigint | undefined;
  let cancelledEarly = false;
  const startedAt = Date.now();
  const waiting = beginOperationTaskV1({ scope: core.documentTransferRef, title, actionId: action, owner: session.pluginId, current, revealMs: core.operationRevealDelay, cancel: async () => { cancelledEarly = true; return { kind: "applied" }; } });
  try {
    await dispatch(async (response, target) => {
      const started = startedTypedOperationV1(response.output);
      if (started !== undefined && admitted === undefined) {
        admitted = started.operation;
        const cancellation = typedOperationCancellationActionV1({ controllerId: session.app.controllerId, action }, started);
        task.admit(started.operation, () => { cancelRequested(); return core.onActionRef.current(cancellation, effectOwner.source ?? undefined, false, undefined, effectOwner); }, started.generationValue, Math.max(0, core.operationRevealDelay - (Date.now() - startedAt)));
        waiting.end();
        if (signal.aborted || cancelledEarly) task.cancel();
      }
      await apply(response, target);
    });
    return admitted === undefined ? undefined : { id: admitted, end: task.end, cancel: task.cancel };
  } catch (error) {
    task.end();
    throw error;
  } finally {
    waiting.end();
    if (admitted === undefined) task.end();
  }
}

/**
 * 📦️ Loads a pack and spr pair through the program's stepped archive loader with progress and cancellation.
 *
 * 🚧️ `Effect::LoadDocument` is pack+spr bytes only (no JSON-text fallback exists on the wire) and loads through the
 * stepped archive load — a program without `loadAppDocumentArchive` simply cannot receive this effect.
 */
export async function applyLoadDocumentEffect(request: Pick<ShellCoreAfterSpawnedSession, "loadedPlugins" | "uiTerminologyRef" | "uiLocaleRef" | "historyStore" | "loadDocumentPair" | "isCurrentEffectOwner" | "refreshHistorySnapshot"> & {
  readonly baseSession: ActiveSession;
  readonly effect: Extract<Effect, Readonly<Record<"loadDocument", unknown>>>;
  readonly core: ShellCoreAfterSpawnedSession;
  readonly effectOwner: ReturnType<ShellCoreAfterSpawnedSession["captureEffectOwner"]>;
  readonly operation?: DocumentLoadOperationV1;
  readonly selectedFileOperations: SelectedFileRegistryV1<OpenDocumentSession["plugin"], OpenDocumentSession>;
}): Promise<boolean> {
  const { loadedPlugins, uiTerminologyRef, uiLocaleRef, historyStore, loadDocumentPair, isCurrentEffectOwner, refreshHistorySnapshot, baseSession, effect, core, effectOwner, operation, selectedFileOperations } = request;
  const pluginEntry = loadedPlugins.find((entry) => entry.handle.pluginId === baseSession.pluginId);
  const payload = effect.loadDocument;
  if (payload.pack && payload.spr && pluginEntry?.handle.loadAppDocumentArchive) {
    const packBytes = coerceWireBytes(payload.pack);
    const sprBytes = coerceWireBytes(payload.spr);
    const file = supersedeGateV1(core.sessionRef).documentName(resolveManifestLabel(baseSession.app.label, uiTerminologyRef.current, uiLocaleRef.current) || baseSession.app.id);
    const current = () => isCurrentEffectOwner(effectOwner);
    if (operation !== undefined && operation.instanceId !== baseSession.instanceId) return false;
    const task = core.documentTransferRef.current.trackDocumentTransfer(file, baseSession.pluginId);
    const ownedLoad = operation === undefined ? undefined : core.operationDocumentLoads.begin(baseSession.pluginId, operation, current);
    if (operation !== undefined && ownedLoad === undefined) { task.finish(); return false; }
    const switching = core.documents.documentSwitchesV1.current();
    const signal = AbortSignal.any([task.signal, ...(ownedLoad === undefined ? [] : [ownedLoad.signal]), ...(switching === null ? [] : [switching.signal])]);
    signal.addEventListener("abort", () => core.documentLoadGateRef.current.markCancelling(baseSession.pluginId, baseSession.instanceId), { once: true });
    const exampleKey = programHistoryKeyV1(baseSession);
    const reportSwitch = switching?.track();
    let switched = false;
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
      if (!cancelled) console.warn(`[os-shell] ${documentTransferNoticeCodeV1("load-failed")} ${baseSession.pluginId}#${baseSession.instanceId}`, error);
      /** 🆕️ A new instance has no previous document of its own, so "unchanged" would be false: go back, or say what is open now. */
      const back = takeNewDocumentFallbackV1(pluginEntry.handle, baseSession.instanceId);
      if (back !== undefined) void back().catch(() => false).then((returned) => core.documentTransferRef.current.notifyDocumentTransfer(returned ? "new-document-failed" : "new-document-unloaded", file, "error"));
      else if (cancelled) core.documentTransferRef.current.notifyDocumentTransfer("load-cancelled", file, "info");
      else core.documentTransferRef.current.notifyDocumentTransfer("load-failed", file, "error", { available: current, retry: () => void applyLoadDocumentEffect({ ...request, operation: undefined }).then((loaded) => loaded ? core.refreshUi(baseSession, { kind: "full" }) : undefined) });
      return cancelled;
    };
    noteHostAnswerV1(pluginEntry.handle, baseSession.instanceId, "loading");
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
      if (loaded) takeNewDocumentFallbackV1(pluginEntry.handle, baseSession.instanceId);
      switched = loaded;
      if (persistenceFailure !== undefined && selected !== undefined) core.failDocumentBackbone(selected.key, selected.entry, persistenceFailure.error);
      if (loaded && sprBytes.length > 0) noteReplacedExampleV1(core.committedExamplesByProgramRef, exampleKey, replacedExample);
      if (loaded && selected === undefined) await keepReplacedDocumentV1(core.openDocumentSessionsRef.current, pluginEntry.handle, baseSession.instanceId);
      if (loaded) { core.exampleBeforePickByProgramRef.current.delete(exampleKey); await refreshHistorySnapshot(baseSession); }
      return loaded;
    } catch (error) {
      if (reportedFailure !== undefined && reportedFailure.error !== error) console.warn("[os-shell] attached document recovery failed", error);
      const cancelled = reportLoadFailure(error);
      noteDocumentLoadEndV1(effectOwner, cancelled);
      if (!cancelled) restoreExample();
    } finally {
      ownedLoad?.finish(false);
      reportSwitch?.(switched);
      showLoad(null);
      task.finish();
      noteHostAnswerV1(pluginEntry.handle, baseSession.instanceId, switched ? "loaded" : "not-loaded");
    }
  } else {
    console.error("[os-shell] loadDocument: program has no archive loader", baseSession.pluginId, Object.keys(payload));
  }
  return false;
}

/** 💾️ Writes every stored document of one program instance from its present state: a whole-document replacement publishes
 * no batch of its own, so nothing else would. */
export async function keepReplacedDocumentV1(sessions: ReadonlyMap<string, OpenDocumentSession>, handle: OpenDocumentSession["plugin"] | undefined, instanceId: number): Promise<void> {
  for (const entry of sessions.values()) if (entry.plugin === handle && entry.session.instanceId === instanceId) await entry.persistence.published();
}

/** 🚫️ The refusal the program itself gave for a file, `null` for a transfer fault (file unreadable, connection lost). */
function programRefusalV1(error: unknown) {
  if (error instanceof SemioFaultError) return ["edge", "renderer", "os"].includes(error.fault.origin) ? null : error.fault;
  return error instanceof Error ? guestRefusalFaultV1(error.message) : null;
}

/** 📂️ Reads the files the user picks and imports them through the program's import action. */
export async function applyRequestFileOpenEffect(request: Parameters<typeof importRequestedFilesV1>[0]): Promise<void> {
  const { baseSession, effectOwner } = request;
  if (!request.isCurrentEffectOwner(effectOwner)) return;
  const args = request.effect.requestFileOpen.args;
  const drop = typeof args === "object" && args !== null && "originalMedia" in args
    && hasDroppedPickV1({ pluginId: baseSession.pluginId, instanceId: baseSession.instanceId, inputSeq: effectOwner.inputSeq });
  if (!drop && preselectedFilesV1(request.effect) === undefined && !fileChooserAllowedV1()) {
    request.core.documentTransferRef.current.notifyDocumentTransfer("file-chooser-blocked", "", "warning", {
      retry: () => { void applyRequestFileOpenEffect(request).catch((error: unknown) => console.error("[os-shell] file chooser retry failed", error)); },
    });
    return;
  }
  await importRequestedFilesV1(request);
}

/** 📥️ Takes the files of one open request, picked or dropped, into the program. */
async function importRequestedFilesV1({ originWindow, loadedPlugins, isCurrentEffectOwner, resolvedTargetViewState, effect, baseSession, core, applyDeferredResponse, effectOwner, selectedFileOperations, uiTerminologyRef, showTransientNoticeRef, showPendingMesh }: Pick<ShellCoreAfterSpawnedSession, "uiTerminologyRef" | "showTransientNoticeRef" | "loadedPlugins" | "isCurrentEffectOwner" | "resolvedTargetViewState"> & {
  readonly originWindow: string | null;
  readonly showPendingMesh?: (owner: Readonly<{ shell: object; plugin: string; app: string; instance: number; window: string; document?: string }>, file: File) => (() => void) | null;
  readonly effect: Extract<Effect, Readonly<Record<"requestFileOpen", unknown>>>;
  readonly baseSession: ActiveSession;
  readonly core: ShellCoreAfterSpawnedSession;
  readonly applyDeferredResponse: EffectInvocationSink;
  readonly selectedFileOperations: SelectedFileRegistryV1<OpenDocumentSession["plugin"], OpenDocumentSession>;
  readonly effectOwner: ReturnType<ShellCoreAfterSpawnedSession["captureEffectOwner"]>;
}) {
  const { accept, readAs, args } = effect.requestFileOpen;
  let { importAction, multiple, maxFileBytes } = effect.requestFileOpen;
  const owner = { pluginId: baseSession.pluginId, appId: baseSession.app.id, instanceId: baseSession.instanceId };
  const openSession = () => uniqueProgramDocumentV1(core.openDocumentSessionsRef.current.values(), owner);
  const trackByteFile = (file: SubmittedByteFileV1 | undefined, documentId?: string) => {
    if (file === undefined) return undefined;
    const attached = openSession();
    if (attached !== null && attached.scope === undefined &&
        (documentId === undefined || attached.documentId === documentId) &&
        attached.persistenceBindings.some(binding => binding.kind === "browser" && binding.epoch !== undefined)) {
      return trackSubmittedByteFileV1(attached, file);
    }
    return undefined;
  };
  const hubSession = () => {
    const entry = openSession();
    return entry?.scope ? entry : undefined;
  };
  const filter = accept || ".spk,.dsl,.ops,application/octet-stream";
  const showModelPreview = originWindow && showPendingMesh ? (file: File) => {
    const document = effectOwner.source?.document?.runtimeKey;
    return showPendingMesh({ shell: core.scope.rootRef, plugin: baseSession.pluginId, app: baseSession.app.id,
      instance: baseSession.instanceId, window: originWindow, ...(document === undefined ? {} : { document }) }, file);
  } : undefined;
  const actor = effectOwner.browserActor === undefined ? null : core.directBrowserActorForSession(baseSession);
  if (effectOwner.browserActor !== undefined && (actor === null || !isCurrentEffectOwner(effectOwner))) return;
  const localPicture = actor === null && typeof args === "object" && args !== null && "originalMedia" in args && hubSession() === undefined ? picturePortV1(baseSession.app) : undefined;
  if (localPicture !== undefined) {
    importAction = localPicture.action;
    multiple = false;
    maxFileBytes = localPicture.maximumBytes;
  }
  if (localPicture === undefined && typeof args === "object" && args !== null && "originalMedia" in args) {
    const issued = args.originalMedia;
    const current = () => isCurrentEffectOwner(effectOwner) && (effectOwner.browserActor?.current() ?? true);
    const host = loadedPlugins.find((entry) => entry.handle.pluginId === baseSession.pluginId)?.handle;
    if (!current()) return;
    if (multiple) throw new Error("original-media.selection-count");
    const request = originalMediaRequest(issued, baseSession.instanceId);
    const meshPreview = requestedMeshPreviewV1(showModelPreview, current);
    const signedPreview = actor !== null && showModelPreview !== undefined ? signedOriginalMeshPreviewV1(meshPreview.offer, current) : undefined;
    const exchange = actor !== null ? (() => {
      const cross = effectOwner.browserActor?.crossOriginalMedia;
      if (!cross) throw new Error("original-media.signed-ingress-unavailable");
      const signed = parseSignedOriginalMediaLoan(issued, actor.retained.scope.documentId);
      return createSignedOriginalMediaExchange(signed, {
        current, active: () => actor.current(), dispatch: cross,
        publish: result => core.publishBrowserActorResult(actor, result, effectOwner),
        ...(signedPreview ? { preview: signedPreview.offer } : {}),
      });
    })() : (() => {
      if (!host?.openOriginalMediaIngress) throw new Error("original-media.host-unavailable");
      if (effectOwner.plugin !== host || effectOwner.session.pluginId !== baseSession.pluginId || effectOwner.session.instanceId !== baseSession.instanceId) throw new Error("original-media.owner-mismatch");
      return host.openOriginalMediaIngress(baseSession.instanceId, request);
    })();
    const transfers = core.documentTransferRef.current;
    const staged = modelFileAsGlbV1(baseSession.app, importAction || "importSnapshot") ? createByteFileStagingV1() : undefined;
    let stagedUrl: string | undefined;
    let submitted: { file: SubmittedByteFileV1; untrack?: () => void } | undefined;
    let pickedName = "";
    try {
      const select = () => {
        const held = takeDroppedPickV1({ pluginId: baseSession.pluginId, instanceId: baseSession.instanceId, inputSeq: effectOwner.inputSeq });
        if (held === undefined) return requestFileSelectionV1(filter);
        if (held === null) return Promise.resolve([]);
        pickedName = held.name;
        if (!acceptsDroppedFileV1(filter.split(",").map(entry => entry.trim()), held)) throw new Error("file-drop.pick-format");
        return Promise.resolve([held]);
      };
      const status = await pickOriginalMedia(request, exchange, select, current, (file) => {
        pickedName = file.name;
        return transfers.trackDocumentTransfer(file.name, baseSession.pluginId);
      }, staged && {
        async source(file, control) {
          const checked = () => {
            control.signal.throwIfAborted();
            if (!control.current()) throw new Error("original-media.stale-selection");
          };
          const normalized = await normalizedOriginalModelV1(file, request.maximumFileBytes, {
            signal: control.signal, progress: (completed, total) => { checked(); control.progress(completed, total * 2); },
            ...(showModelPreview ? { preview: (model: File) => { checked(); meshPreview.offer(model, control.signal); } } : {}),
          });
          checked();
          stagedUrl = await staged.keep(normalized, {
            signal: control.signal, progress: (completed, total) => { checked(); control.progress(total + completed, total * 2); },
          });
          checked();
          return normalized;
        },
        submit() {
          if (stagedUrl === undefined) throw new Error("original-media.missing-staged-model");
          const file = staged.submit(stagedUrl);
          if (file !== undefined) submitted = { file, untrack: trackByteFile(file, request.loan.documentId) };
        },
        async refuse() {
          const owner = submitted;
          if (owner === undefined) return;
          submitted = undefined;
          owner.untrack?.();
          await owner.file.release().catch(error => console.warn("[os-shell] refused original model could not be released", error));
        },
      });
      if (status === "cancelled" && pickedName && current()) transfers.notifyDocumentTransfer("import-cancelled", pickedName, "info");
    } catch (error) {
      if (!current()) return;
      if (!pickedName) throw error;
      const code = error instanceof ModelFault && error.fault === "empty" ? "import-empty-file"
        : error instanceof ModelFault && error.fault === "too-large" ? "import-size-limit" : originalMediaFailureNoticeV1(error, staged === undefined);
      if (code === "import-media-failed") console.warn(`[os-shell] ${documentTransferNoticeCodeV1(code)} ${baseSession.pluginId}#${baseSession.instanceId}: ${error instanceof Error ? error.message : String(error)}`, error);
      transfers.notifyDocumentTransfer(code, pickedName, "error", code === "import-size-limit" || code === "import-original-size-limit" ? { maximumBytes: error instanceof OriginalMediaReadRefusal ? error.maximumBytes ?? request.maximumFileBytes : request.maximumFileBytes } : undefined);
    } finally {
      signedPreview?.retire();
      meshPreview.retire();
      await staged?.release().catch(error => console.warn("[os-shell] unsubmitted original model could not be released", error));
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
    const files = preselectedFilesV1(effect) ?? await requestFileSelectionV1(naturalFilePickerAcceptV1(fileAction, filter), multiple);
    const transfers = core.documentTransferRef.current;
    if (send === undefined) {
      for (const file of files) transfers.notifyDocumentTransfer("action-file-failed", file.name, "error");
      return;
    }
    const release = await local?.commitHold?.(baseSession.instanceId, false);
    try {
    await sendNaturalFilesToActionV1({
      spec: fileAction, actionId: importAction || "importSnapshot", args: encodePackValue(args ?? {}), namedArgs: (fileName) => encodePackValue({ ...(args as Readonly<Record<string, unknown>> | undefined), fileName, language: currentShellLocaleV1() }), batchArgs: (files) => encodePackValue({ ...(args as Readonly<Record<string, unknown>> | undefined), files }), instanceId: baseSession.instanceId,
      send, files, word: (told) => settledFaultNoticeV1(told, baseSession.app, uiTerminologyRef.current), show: (words) => showTransientNoticeRef.current(words.text, words.kind, words.code),
      notify: (notice, name, options) => transfers.notifyDocumentTransfer(notice, name, notice === "import-cancelled" ? "info" : "error", options),
      track: (name) => transfers.trackDocumentTransfer(name, baseSession.pluginId),
      current: () => isCurrentEffectOwner(effectOwner) && (actor === null
        ? effectOwner.plugin === local && effectOwner.session.instanceId === baseSession.instanceId
        : effectOwner.browserActor?.current() === true),
    });
    await keepReplacedDocumentV1(core.openDocumentSessionsRef.current, local, baseSession.instanceId);
    } finally {
      release?.();
    }
    return;
  }
  const pluginEntry = loadedPlugins.find((entry) => entry.handle.pluginId === baseSession.pluginId);
  if (!pluginEntry || (actor === null && (effectOwner.plugin !== pluginEntry.handle || effectOwner.session.pluginId !== baseSession.pluginId || effectOwner.session.instanceId !== baseSession.instanceId))) return;
  const scoped = baseSession.app.actions.some((action) => action.id === "importPickBegin");
  const abortsImport = baseSession.app.actions.some((action) => action.id === IMPORT_ABORT_ACTION_ID);
  const pick = scoped ? reserveImportPickV1(JSON.stringify([owner.pluginId, owner.appId, owner.instanceId])) : undefined;
  const ownerCurrent = () => isCurrentEffectOwner(effectOwner);
  if (!ownerCurrent()) return;
  const mode = typeof args === "object" && args !== null && "mode" in args ? args.mode : undefined;
  const documentSetLimit = droppedDocumentSetLimitV1(baseSession.app, importAction || "importSnapshot");
  const selection = !scoped && documentSetLimit !== undefined && (mode === undefined || mode === "open")
    ? reserveFileSelectionV1(documentSelections, pluginEntry.handle, baseSession.instanceId) : undefined;
  const current = () => ownerCurrent() && !selection?.signal.aborted && (pick === undefined || pick.current());
  let reportedUnconfirmed = false;
  const reportUnconfirmed = (title: string) => {
    if (reportedUnconfirmed || !ownerCurrent() || selection?.signal.aborted) return;
    reportedUnconfirmed = true;
    core.documentTransferRef.current.notifyDocumentTransfer("import-unconfirmed", title, "warning");
  };
  const controlSignal = new AbortController().signal;
  const sendControl: EffectDispatchOne = actor === null ? async (action, actionArgs) => {
    const pending: Promise<boolean>[] = [];
    await dispatchOwnedImportV1({
      landing: (settled) => { pending.push(settled); }, ...(pick ? { missingTerminal: () => reportUnconfirmed("Import") } : {}), core, handle: pluginEntry.handle, session: baseSession, effectOwner, current: ownerCurrent, title: "Import", action, signal: controlSignal, apply: applyDeferredResponse,
      dispatch: (sink) => selectedFileDispatchV1(selectedFileOperations, core.openDocumentSessionsRef.current, pluginEntry.handle, baseSession.instanceId, ownerCurrent, [pluginEntry, baseSession, sink, ownerCurrent, resolvedTargetViewState, { causedBy: effectOwner.inputSeq, windowId: baseSession.viewState.windowId ?? null }])(action, actionArgs),
    });
    if (!(await Promise.all(pending)).every(Boolean)) throw new Error("import-pick.control-unconfirmed");
  } : async (action, actionArgs) => {
    const lane = pick === undefined ? undefined : await enterImportLane(pluginEntry.handle, baseSession.instanceId, action === "importPickBegin" ? pick.signal : undefined);
    try {
      if (!ownerCurrent()) throw new Error("action-owner-mismatch: selected file owner retired");
      const viewState = resolvedTargetViewState(baseSession);
      const invocation = ownedEffectInvocationV1({ ...baseSession, viewState }, action, actionArgs);
      const result = await core.dispatchDirectBrowserActorCommand(actor, invocation, viewState, effectOwner.inputSeq, true);
      if (result.outcome === "rejected") throw new Error(result.reason);
      const started = startedTypedOperationV1(result.started);
      if (started === undefined) {
        if (pick === undefined) return;
        reportUnconfirmed("Import");
        throw new ImportPickUnconfirmedV1("import-pick.control-unconfirmed");
      }
      const cancel = () => { const request = typedOperationCancellationActionV1({ controllerId: baseSession.app.controllerId, action }, started); return core.onActionRef.current(request, effectOwner.source ?? undefined, false, undefined, effectOwner); };
      await awaitImportPickTerminalV1((receive) => actor.retained.actions.watchOperationCompletion(result, receive), ownerCurrent, cancel, action === "importPickBegin" ? pick?.signal : undefined, () => reportUnconfirmed("Import"));
    } finally { lane?.release(); }
  };
  const pickControls = trackImportPickControlsV1(sendControl);
  const control = pickControls.dispatch;
  const catalogSchema = fileCatalogSchemaV1(baseSession.app, importAction || "importSnapshot");
  const needsSelectedFiles = maxFileBytes !== undefined || pick !== undefined || catalogSchema !== undefined || documentSetLimit !== undefined;
  const preselected = preselectedFilesV1(effect);
  const picker = modelFileSetPickerV1(baseSession.app, importAction || "importSnapshot", { accept: filter, readAs, multiple: Boolean(multiple), maxFileBytes, referenceAbove: byteFileAboveV1(baseSession.app, importAction || "importSnapshot") });
  const selectedPending = preselected !== undefined ? Promise.resolve(preselected) : !needsSelectedFiles ? Promise.resolve(undefined) : requestFileSelectionV1(picker.accept, picker.multiple, selection?.signal);
  const unboundedPending = preselected === undefined && !needsSelectedFiles ? requestFileOpen(filter, readAs, multiple) : Promise.resolve([]);
  void selectedPending.catch(() => {});
  void unboundedPending.catch(() => {});
  let resizeRetirement: Promise<boolean> | undefined;
  let selectionOutcome: Promise<void> | undefined;
  try {
  if (pick) await beginReservedImportPickV1(pick, control);
  let selected = await selectedPending;
  const unbounded = await unboundedPending;
  const picked = selected ?? unbounded;
  if (picked.length === 0 || !current()) return;

  const transfers = core.documentTransferRef.current;
  const title = picked.map((file) => file.name).join(", ");
  const maximumPixels = pictureMaximumPixelsV1(baseSession.app, importAction || "importSnapshot", core.mobile ? "mobile" : "desktop");
  const pictureLimits = maximumPixels === undefined || maxFileBytes === undefined ? undefined : { maximumPixels, maximumBytes: maxFileBytes };
  const pictureSelection = selected === undefined || pictureLimits === undefined ? undefined : reserveFileSelectionV1(pictureSelections, pluginEntry.handle, baseSession.instanceId);
  let offeredResize = false;
  const task = transfers.trackDocumentTransfer(title, baseSession.pluginId);
  let taskShown = true;
  let reportedTerminalFault: unknown;
  const finishTask = () => { if (taskShown) { taskShown = false; task.finish(); } };
  const byteFiles = createByteFileStagingV1();
  const withdraw = new AbortController();
  const running = AbortSignal.any([task.signal, withdraw.signal, ...(pick ? [pick.signal] : []), ...(selection ? [selection.signal] : [])]);
  let standIn: Readonly<{ drop: () => void; sent: (share: number) => void }> | undefined;
  let previewActive = true;
  const meshPreview = requestedMeshPreviewV1(showModelPreview, current);
  const clearMesh = meshPreview.retire;
  const requireCurrent = () => {
    if (!current()) withdraw.abort();
    running.throwIfAborted();
  };
  const phaseProgress = (start: number) => (completed: number, total: number | null) => {
    requireCurrent();
    const percent = start + (total ? Math.round(50 * completed / total) : 0);
    task.progress(percent, 100);
    standIn?.sent(percent / 100);
  };
  const cancelPreview = (name: string) => {
    if (running.aborted) return;
    withdraw.abort();
    transfers.notifyDocumentTransfer("import-cancelled", name, "info");
  };
  try {
    if (selected !== undefined && documentSetLimit !== undefined) {
      const total = selected.reduce((size, file) => size + file.size, 0);
      if (total > documentSetLimit) throw new FileOpenSizeRefusalV1(title, total, documentSetLimit);
    }
    if (selected && svgPicturePortV1(baseSession.app, importAction || "importSnapshot")) {
      const converted: File[] = [];
      for (const file of selected) {
        converted.push(await svgPictureFileV1(file, maxFileBytes ?? 0, maximumPixels ?? 0, running));
        if (!current()) { withdraw.abort(); running.throwIfAborted(); }
      }
      selected = converted;
    }
    const pictureFiles = selected;
    if (pictureSelection && pictureLimits && pictureFiles) {
      const active = () => ownerCurrent() && !pictureSelection.signal.aborted;
      const checking = AbortSignal.any([running, pictureSelection.signal]);
      for (const [index, file] of pictureFiles.entries()) {
        const oversized = await oversizedPictureV1(file, pictureLimits, browserPictureCodec, checking);
        if (!active() || !current()) return;
        if (checking.aborted) {
          transfers.notifyDocumentTransfer("import-cancelled", file.name, "info");
          return;
        }
        if (oversized === undefined) continue;
        offeredResize = true;
        let used = false;
        let retirementFailed = false;
        const retirement = resizeRetirement = pick === undefined ? Promise.resolve(true) :
          pickControls.abortIfActive(pick.sequence).then(() => true, () => {
            retirementFailed = true;
            pictureSelection.release();
            reportUnconfirmed("Import");
            return false;
          });
        const available = () => !used && !retirementFailed && active();
        const runResize = async () => {
          if (!(await retirement) || !active()) return;
          const resizeTask = transfers.trackDocumentTransfer(file.name, baseSession.pluginId);
          const signal = AbortSignal.any([resizeTask.signal, pictureSelection.signal]);
          try {
            const scaled = await oversized.scaled(signal);
            if (!active()) return;
            signal.throwIfAborted();
            if (scaled === undefined) {
              transfers.notifyDocumentTransfer("import-size-limit", file.name, "error", { maximumBytes: pictureLimits.maximumBytes });
              return;
            }
            const files = pictureFiles.map((member, position) => position === index ? scaled : member);
            await importRequestedFilesV1({ originWindow, loadedPlugins, isCurrentEffectOwner, resolvedTargetViewState, effect: preselectedEffectV1(effect, files), baseSession, core, applyDeferredResponse, effectOwner, selectedFileOperations, uiTerminologyRef, showTransientNoticeRef, showPendingMesh });
          } catch (error) {
            if (!active()) return;
            if (documentLoadCancelledV1(error, signal)) transfers.notifyDocumentTransfer("import-cancelled", file.name, "info");
            else {
              console.warn(`[os-shell] scaled import of ${file.name} failed`, error);
              transfers.notifyDocumentTransfer("import-failed", file.name, "error");
            }
          } finally {
            pictureSelection.release();
            resizeTask.finish();
          }
        };
        const words = oversizedPictureWordsV1(oversized, pictureLimits, core.uiLocaleRef.current);
        showTransientNoticeRef.current(words.told, "warning", "shell.documentTransfer.picture-too-large", {
          label: words.offer,
          available,
          run: () => { if (!available()) return; used = true; void runResize(); },
        });
        await retirement;
        return;
      }
    }
    const file = selected?.length === 1 ? selected[0] : undefined;
    if (originWindow && maximumPixels !== undefined && file) {
      const show = () => {
        if (!previewActive || running.aborted || !current() || standIn) return;
        standIn = showPendingImportV1({
          shell: core.scope.rootRef,
          owner: { plugin: baseSession.pluginId, app: baseSession.app.id, instance: baseSession.instanceId, window: originWindow },
          name: file.name, file, maximumPixels, current,
          cancel: () => cancelPreview(file.name),
        });
      };
      if (/^image\/(?:png|jpeg|webp)$/iu.test(file.type) || /\.(?:png|jpe?g|webp)$/iu.test(file.name)) show();
      else if (!file.type || file.type === "application/octet-stream") {
        void file.slice(0, 4096).arrayBuffer().then((buffer) => {
          const bytes = new Uint8Array(buffer);
          if (bytes.length >= 12 && bytes[0] === 82 && bytes[1] === 73 && bytes[2] === 70 && bytes[3] === 70 && bytes[8] === 87 && bytes[9] === 69 && bytes[10] === 66 && bytes[11] === 80) show();
        }).catch(() => {});
      }
    }
    const actionId = importAction || "importSnapshot";
    const above = byteFileAboveV1(baseSession.app, actionId);
    const catalogFile = catalogSchema !== undefined && file && PORTABLE_CATALOG_NAME.test(file.name) ? file : undefined;
    const catalogOwner = catalogFile === undefined ? null : openSession();
    const canKeepCatalog = catalogOwner !== null && catalogOwner.scope === undefined &&
      catalogOwner.persistenceBindings.some(binding => binding.kind === "browser" && binding.epoch !== undefined);
    const catalog = canKeepCatalog && catalogFile && catalogSchema !== undefined
      ? await pickPortableCatalogV1(catalogFile, catalogSchema, { signal: running, progress: phaseProgress(0), keepVerified: byteFiles.keepVerified })
      : undefined;
    let catalogCustody: readonly { file: SubmittedByteFileV1; untrack: () => void }[] | undefined;
    let catalogReady = false;
    const claimCatalog = (action: string, values: Readonly<Record<string, unknown>> | undefined) => {
      if (catalog === undefined || action !== actionId) return;
      if (catalogOwner === null || values?.name !== catalog.name || values.fileCatalog !== catalog.args.fileCatalog ||
          values.fileCatalogAssets !== catalog.args.fileCatalogAssets || openSession() !== catalogOwner) {
        throw new Error("portable-catalog.picker-owner-mismatch");
      }
      if (!importChunkCompletesFileV1(values) || catalogCustody !== undefined) return;
      catalogCustody = byteFiles.submitMany(catalog.references).map(file => ({
        file, untrack: trackSubmittedByteFileV1(catalogOwner, file, () => catalogReady),
      }));
    };
    const discardRefusedCatalog = async () => {
      const owned = catalogCustody ?? [];
      catalogCustody = undefined;
      await Promise.all(owned.map(({ file, untrack }) => {
        untrack();
        return file.release().catch(error => console.warn("[os-shell] refused catalog mesh could not be released", error));
      }));
    };
    const retireCoveredCatalog = async () => {
      if (catalogOwner === null || catalogCustody === undefined) return;
      catalogReady = true;
      const browser = catalogOwner.scope === undefined ? catalogOwner.persistenceBindings.find(binding => binding.kind === "browser") : undefined;
      if (browser?.epoch === undefined) return;
      const currentOwner = () => openSession() === catalogOwner && catalogOwner.persistenceBindings.includes(browser) && !core.documents.browserWriteGoneV1(browser);
      try {
        await retireSavedByteFilesV1(catalogOwner, () => core.documents.savedBrowserBlobHashesV1(browser.key ?? catalogOwner.documentId), currentOwner,
          (hashes, release) => core.documents.withSavedBrowserBlobCustodyV1(browser.key ?? catalogOwner.documentId, hashes, currentOwner, release));
      } catch (error) {
        console.warn("[os-shell] a covered catalog mesh could not be retired", error);
      }
    };
    const formats = { gltf: modelFileSetAsGlbV1(baseSession.app, actionId), obj: declaresObjFileSetV1(baseSession.app, actionId) };
    const setModel = selected !== undefined && (formats.gltf || formats.obj);
    if (setModel && (above === undefined || maxFileBytes === undefined)) throw new Error("model-file-set.missing-bounds");
    const validateModels = catalog === undefined && validatesPickedModelsV1(baseSession.app, importAction || "importSnapshot");
    const previewMesh = showModelPreview ? (file: File) => {
      if (previewActive) meshPreview.offer(file, running);
    } : undefined;
    const modelControl = { signal: running, progress: (completed: number, total: number) => phaseProgress(0)(completed, total * 2), preview: previewMesh };
    const models = validateModels && selected !== undefined ? await validatePickedModelsV1(selected, 8 * 1024 * 1024, modelControl) :
      above === undefined || selected === undefined || maxFileBytes === undefined || (!setModel && !modelFileAsGlbV1(baseSession.app, importAction || "importSnapshot")) ? undefined :
      setModel ? await modelSelectionV1(selected, above, maxFileBytes, modelControl, formats) :
      await modelFilesV1(selected, above, maxFileBytes, modelControl);
    const readable = models === undefined ? selected : models.flatMap((model) => ("file" in model ? [model.file] : []));
    const picture = picturePortV1(baseSession.app, importAction || "importSnapshot");
    const maximumFileBytes = maxFileBytes ?? NATURAL_FILE_BROWSER_MAXIMUM_BYTES_V1;
    const bounded = (
      files: readonly File[], limit: number, progress: (completed: number, total: number) => void,
      preparation?: (phase: FilePreparationProgressV1) => void,
    ) => readSelectedFilesBoundedV1(files, readAs, limit, {
      signal: running, progress,
      preparation: (phase) => { requireCurrent(); preparation?.(phase); },
      ...(above === undefined ? {} : { reference: { above, keep: byteFiles.keep } }),
    });
    const readProgress = models === undefined ? phaseProgress(0) : (completed: number, total: number) => phaseProgress(0)(total + completed, total * 2);
    const hub = picture === undefined ? undefined : hubSession();
    const worker = hub === undefined ? null : core.backboneWorkerRef.current;
    const read: readonly ImportedFileV1[] = catalog !== undefined ? [catalog] : readable === undefined || !needsSelectedFiles ? unbounded :
      picture === undefined ? await trackFileIntakeV1(core.documentTransferRef, { title, signal: running, cancel: task.cancel }, (report, preparation) => bounded(readable, maximumFileBytes, (completed, total) => { readProgress(completed, total); report(completed, total); }, preparation)) :
      await readImportedFilesV1(readable, picture.maximumBytes, {
        keeper: hub?.scope && worker
          ? hubDocumentOriginalKeeper(worker, { spaceId: hub.scope.spaceId, documentId: hub.documentId, clientInstanceId: hub.clientInstanceId }, current)
          : localDocumentOriginals().keeperFor(openSession()?.documentId),
        inline: hub === undefined ? PICTURE_INLINE_LOCAL : PICTURE_PREVIEW,
        codec: browserPictureCodec,
        other: async (file) => (await bounded([file], maximumFileBytes, () => undefined))[0]!,
        tooLarge: (file, limit) => new FileOpenSizeRefusalV1(file.name, file.size, limit),
        notKept: (name) => transfers.notifyDocumentTransfer("import-original-not-kept", name, "warning"),
      }, { signal: running, progress: readProgress });
    requireCurrent();
    let next = 0;
    const opened = models === undefined ? read : models.map((model) => ({ name: model.name, contents: "refusal" in model ? model.refusal : read[next++]!.contents }));
    const landings: Promise<boolean>[] = [];
    let feedbackOwned = false;
    const dispatchOne: EffectDispatchOne = actor === null
      ? (action, args) => dispatchOwnedImportV1({
        landing: (settled) => { landings.push(settled); void settled.then((landed) => { if (!landed) standIn?.drop(); }); }, reportOwnedFeedback: () => { feedbackOwned = true; }, ...(catalog === undefined ? {} : { discardRefused: discardRefusedCatalog, retireCovered: retireCoveredCatalog }), ...(pick && importChunkCompletesFileV1(args) ? { missingTerminal: () => reportUnconfirmed(title) } : {}), core, handle: pluginEntry.handle, session: baseSession, effectOwner, current, ...(selection === undefined ? {} : { cancellationOwner: ownerCurrent }), title, action, signal: running, apply: applyDeferredResponse,
         dispatch: (sink) => {
           if (!current()) throw new Error("action-owner-mismatch: selected file owner retired");
           const send = selectedFileDispatchV1(selectedFileOperations, core.openDocumentSessionsRef.current, pluginEntry.handle, baseSession.instanceId, current, [pluginEntry, baseSession, sink, current, resolvedTargetViewState, { causedBy: effectOwner.inputSeq, windowId: baseSession.viewState.windowId ?? null }]);
           claimCatalog(action, args);
           if (above !== undefined) trackByteFile(byteFiles.submit(args?.payload));
           return send(action, args).catch(async (error: unknown) => {
             if (catalog !== undefined && programRefusalV1(error) !== null) await discardRefusedCatalog();
             throw error;
           });
         },
      })
      : async (action, args) => {
        const lane = pick === undefined ? undefined : await enterImportLane(pluginEntry.handle, baseSession.instanceId, running);
        try {
          if (action === actionId) running.throwIfAborted();
          if (!current()) throw new Error("action-owner-mismatch: selected file owner retired");
          const viewState = resolvedTargetViewState(baseSession);
          const invocation = ownedEffectInvocationV1({ ...baseSession, viewState }, action, args);
          claimCatalog(action, args);
          const file = above === undefined ? undefined : byteFiles.submit(args?.payload);
          const untrack = trackByteFile(file);
          const observeTerminal = importChunkCompletesFileV1(args);
          const result = await core.dispatchDirectBrowserActorCommand(actor, invocation, viewState, effectOwner.inputSeq, observeTerminal);
          if (result.outcome === "rejected") {
            untrack?.();
            if (catalog !== undefined) await discardRefusedCatalog();
            await file?.release().catch(error => console.warn("[os-shell] refused byte file could not be released", error));
            throw new Error(result.reason);
          }
          if (!observeTerminal) return;
          const started = startedTypedOperationV1(result.started);
          if (started === undefined) {
            if (pick === undefined) return;
            reportUnconfirmed(title);
            throw new ImportPickUnconfirmedV1("import-pick.file-unconfirmed");
          }
          const cancel = () => { const request = typedOperationCancellationActionV1({ controllerId: baseSession.app.controllerId, action }, started); return core.onActionRef.current(request, effectOwner.source ?? undefined, false, undefined, effectOwner); };
          let fault: string | undefined;
          try {
            await awaitImportPickTerminalV1((receive) => actor.retained.actions.watchOperationCompletion(result, completion => {
              fault = completion.fault;
              receive(completion);
            }), ownerCurrent, cancel, running, () => reportUnconfirmed(title));
          } catch (error) {
            if (fault === undefined || !ownerCurrent()) throw error;
            previewActive = false;
            finishTask();
            standIn?.drop();
            const terminalFault = typedOperationFaultError(fault);
            const refusal = !running.aborted && ownerCurrent() ? programRefusalV1(terminalFault) : null;
            if (refusal !== null) {
              const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current);
              showTransientNoticeRef.current(notice.text, notice.kind === "fatal" ? "error" : notice.kind, notice.code);
              reportedTerminalFault = terminalFault;
            }
            if (catalog !== undefined) await discardRefusedCatalog();
            throw terminalFault;
          }
          if (catalog !== undefined) await retireCoveredCatalog();
        } finally { lane?.release(); }
      };
    const fitting = catalog === undefined ? opened.filter(file => !exceedsCommandWireV1(baseSession.pluginId, file.contents, importAction)) : opened;
    for (const file of opened) if (!fitting.includes(file)) transfers.notifyDocumentTransfer("import-command-limit", file.name, "error", { detail: `(${Math.ceil(file.contents.length * 3 / 4 / 1024)} KB)` });
    if (fitting.length === 0) { standIn?.drop(); return; }
    const preview = fitting[0]!.contents;
    if (!standIn && originWindow && fitting.length === 1 && maximumPixels !== undefined && /^data:image\/(png|jpeg|webp);base64,/u.test(preview)) {
      const name = fitting[0]!.name;
      standIn = showPendingImportV1({
        shell: core.scope.rootRef,
        owner: { plugin: baseSession.pluginId, app: baseSession.app.id, instance: baseSession.instanceId, window: originWindow },
        name, preview, maximumPixels, current,
        cancel: () => cancelPreview(name),
      });
    }
    const wasEmptyV1 = async (state: ArrayLike<number>): Promise<boolean> => {
      const handle = pluginEntry.handle;
      const app = baseSession.app;
      const instanceId = await handle.createApp(app.id);
      try {
        if (appOffersRegisteredExamples(app, examplesForApp(pluginEntry.manifest?.examples ?? [], app).length)) {
          const response = await handle.handleAction(instanceId, encodeWindowActionInvocation({ ...baseSession, instanceId }, buildActiveExampleAction(app.controllerId, EMPTY_EXAMPLE_ID)), baseSession.viewState);
          const archive = emptyDocumentArchiveV1(response.requestedEffects, coerceWireBytes);
          if (archive !== null) await handle.loadAppDocumentArchive?.(instanceId, archive);
        }
        const empty = await handle.readAppDocumentArchive?.(instanceId);
        return empty !== undefined && sameDocumentStateV1(state, empty.parent_pack);
      } finally {
        await handle.destroyApp(instanceId);
      }
    };
    const documentNameNow = () => supersedeGateV1(core.sessionRef).documentName(resolveManifestLabel(baseSession.app.label, uiTerminologyRef.current, core.uiLocaleRef.current) || baseSession.app.id);
    const offerUndo = (file: string) => {
      const key = programHistoryKeyV1(baseSession);
      const owner = core.captureProgramEffectOwner(baseSession);
      offerReplacedUndoV1({
        words: replacedNoticeWordsV1(file, documentNameNow(), core.uiLocaleRef.current),
        history: () => programHistoryProjectionV1(core.historyStore.get(), key, EMPTY_SHELL_HISTORY_PROJECTION_V1),
        subscribe: core.historyStore.subscribe,
        current: () => core.isCurrentEffectOwner(owner),
        show: (message, action) => core.holdTransientNotice?.(message, "shell.documentTransfer.import-replaced", action),
        undo: () => void core.onActionRef.current({ controllerId: baseSession.app.controllerId, action: "undo" }, owner.source ?? undefined, false, undefined, core.captureProgramEffectOwner(baseSession))
          .catch((error: unknown) => console.warn("[os-shell] the import could not be undone", error)),
      });
    };
    const presentArchive = async () => actor === null ? pluginEntry.handle.readAppDocumentArchive?.(baseSession.instanceId) : undefined;
    const before = await presentArchive();
    requireCurrent();
    const answers = watchHostAnswersV1(pluginEntry.handle, baseSession.instanceId);
    const lanes = pick !== undefined ? undefined : actor !== null ? importLanes : documentSetLimit !== undefined || abortsImport ? importBatchLanes : undefined;
    const lane = lanes === undefined ? undefined : await enterImportLane(pluginEntry.handle, baseSession.instanceId, running, lanes);
    const dispatchFile: EffectDispatchOne = actor !== null || documentSetLimit === undefined ? dispatchOne : async (action, args) => {
      const previous = landings.length;
      await dispatchOne(action, args);
      const landing = landings[previous];
      if (landing !== undefined && !await landing) throw new ImportPickUnconfirmedV1("import-pick.file-unconfirmed");
    };
    const status = await importOpenedFilesV1(baseSession.app, fitting, importAction || "importSnapshot", setModel ? false : Boolean(multiple), dispatchFile, running, (completed: number, total: number) => { if (selected === undefined) { task.progress(completed, total); standIn?.sent(completed / Math.max(1, total)); } else phaseProgress(50)(completed, total); }, { ...((localPicture === undefined ? args : undefined) as Readonly<Record<string, unknown>> | undefined), ...(pick ? { pickSequence: pick.sequence } : {}) }, async (action, actionArgs) => {
      if (action === "importPickFinish") {
        if (running.aborted || !current() || !(await Promise.all(landings)).every(Boolean) || running.aborted || !current()) throw new Error("import-pick.file-unconfirmed");
      }
      await control(action, actionArgs);
    }, documentSetLimit === undefined ? undefined : sendControl).finally(() => lane?.release());
    if (status === "cancelled") {
      standIn?.drop();
      if (!withdraw.signal.aborted && current()) transfers.notifyDocumentTransfer("import-cancelled", picked[0]!.name, "info");
    }
    else {
      selectionOutcome = importOutcomeV1(landings, before, presentArchive, () => feedbackOwned, answers).then(async (outcome) => {
        if (withdraw.signal.aborted || !current()) return;
        standIn?.drop();
        if (outcome === "unchanged" && ownerCurrent()) transfers.notifyDocumentTransfer("import-failed", picked[0]!.name, "error");
        else if (outcome === "identical" && ownerCurrent()) showTransientNoticeRef.current(identicalImportTextV1(title, documentNameNow(), core.uiLocaleRef.current), "info", "shell.documentTransfer.import-identical");
        else if (outcome === "changed") {
          await keepReplacedDocumentV1(core.openDocumentSessionsRef.current, pluginEntry.handle, baseSession.instanceId);
          if (before !== undefined && answers.loaded() && !(await wasEmptyV1(before.parent_pack).catch((error: unknown) => { console.warn("[os-shell] the empty document could not be read", error); return false; })) && current()) offerUndo(title);
        }
      }).catch((error: unknown) => {
        standIn?.drop();
        console.warn(`[os-shell] the import of ${picked[0]!.name} could not be judged`, error);
      });
    }
  } catch (error) {
    standIn?.drop();
    if (withdraw.signal.aborted || !current() || error instanceof ImportPickUnconfirmedV1 || (reportedTerminalFault !== undefined && error === reportedTerminalFault)) return;
    const refusal = documentLoadCancelledV1(error, running) ? null : programRefusalV1(error);
    if (refusal !== null) {
      const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current);
      showTransientNoticeRef.current(notice.text, notice.kind === "fatal" ? "error" : notice.kind, notice.code);
      return;
    }
    if (selected === undefined) throw error;
    if (error instanceof FileOpenSizeRefusalV1) {
      transfers.notifyDocumentTransfer("import-size-limit", error.fileName, "error", { maximumBytes: error.maximumBytes });
    } else if (error instanceof PortableCatalogBindingRefusal && !documentLoadCancelledV1(error, running)) {
      transfers.notifyDocumentTransfer("import-catalog-bindings", picked[0]!.name, "error");
    } else {
      const cancelled = documentLoadCancelledV1(error, running);
      transfers.notifyDocumentTransfer(cancelled ? "import-cancelled" : error instanceof Error && error.message.startsWith("svg-picture.") ? "import-svg-unsupported" : error instanceof BlobStoreFault && error.code === "storage.full" ? "import-storage-full" : selectedFileRefusalNoticeV1(error), picked[0]!.name, cancelled ? "info" : "error");
    }
  } finally {
    previewActive = false;
    if (selectionOutcome === undefined) clearMesh();
    else void selectionOutcome.finally(clearMesh);
    if (!offeredResize) pictureSelection?.release();
    await byteFiles.release().catch(error => console.warn("[os-shell] unsubmitted byte files could not be released", error));
    finishTask();
  }
  } finally {
    if (selectionOutcome === undefined) selection?.release();
    else if (selection !== undefined) void selectionOutcome.then(selection.release);
    if (pick) {
      if (ownerCurrent() && resizeRetirement === undefined) { try { await pickControls.abortIfActive(pick.sequence); } catch { reportUnconfirmed("Import"); } }
      pick.release();
    }
  }
}
