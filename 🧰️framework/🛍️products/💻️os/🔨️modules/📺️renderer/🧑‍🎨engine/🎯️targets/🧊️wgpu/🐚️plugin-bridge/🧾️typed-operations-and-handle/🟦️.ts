import type { PluginWasmHandle } from "../../../../🧱️elements/🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";
import { decodeJsonSyntax } from "../../../../../../../../../🔨️modules/🎒️pack/🔤️json/📥️decode/🟦️.ts";
import { JsonMemberPolicy } from "../../../../../../../../../🔨️modules/🎒️pack/🔤️json/🧩️members/🟦️.ts";
import type { ShellAppCommandV1, ShellAppFrameV1 } from "@semio-tech/framework/mcp/channel";
import type { AgentGuestOperationV1 } from "../../../../🧱️elements/🏛️ShellHost/🌉️agent-artifact-route/📖️guest-calls/🟦️.ts";
import { type Effect, GUEST_HOST_ANSWER_CEILING_BYTES, guestAnswerPages, type InvocationResponse, type PluginDispatchHintV1, type PluginManifest, SemioFaultError } from "@semio-tech/framework";
import { AppChannelClient, decodeAppFrame, decodeFaultFromWire, faultDisplayMessage } from "@semio-tech/framework/app-channel";
import { type AppFrameValue, type WindowConfigPackEntry } from "@semio-tech/framework/wire-contracts";
import { decodeInvocationResultPacks, decodePackValue, decodePackWire, encodePackValue } from "@semio-tech/framework/packs";
import { leftoverShellInvocationFrames, scanTypedOperationPages, type TypedOperationAckEvent, type WireTurnResult, wireTurnStatusTag, type WireVariant } from "../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
import { pendingTurnEffects, wgpuHostEffect } from "../🎛️contributions-and-effects/🟦️.ts";
import { turnDiagnosticsEnabled } from "../../⏱️turn-budget/🟦️.ts";
import { TypedOperationRouter, TYPED_OPERATION_DOWNLOAD_CAPACITY } from "../../../../🧱️elements/🔌️PluginRuntime/📬️typed-result/🟦️.ts";
import { typedOperationResult } from "@semio-tech/framework/actor/wire-turn";
import { wgpuCancellationAdmissions } from "../📥️operation-document-load/🟦️.ts";
import type { WgpuAttributedDocumentEffect } from "../🔌️plugin-module-loader/🖼️render-and-turn-drivers/attributed-document-effect.ts";
import type { MediaTransportPort } from "@semio-tech/framework-os/modules/renderer/engine/media/lifecycle";
import type { ActorCodecRequest, ActorCodecSuccess } from "../../../../../../../../../🔨️modules/🎭️actor/📦️packages/🟦️typescript/🧬️codec/🟦️.ts";

export type WgpuPluginExtensionCompletion = {
  readonly instanceId: number;
  readonly req: bigint;
  assertActive(): void;
  complete(outcome: { readonly ok: Uint8Array } | { readonly fault: Uint8Array }): Promise<InvocationResponse>;
};

/** 📄️ Cuts one host answer into guest-safe pages — the wgpu twin of PluginRuntime's capture. */
export function wgpuGuestAnswerPages(answer: Uint8Array): { readonly prologue: readonly Uint8Array[]; readonly terminal: Uint8Array } {
  return guestAnswerPages(answer);
}

export function wgpuHostAnswerCeilingBytes(): number {
  return GUEST_HOST_ANSWER_CEILING_BYTES;
}

/** 📏️ Continuation turns ONE host call may spend settling the typed operations it started before
 * it hands the rest to {@link drainTypedOperationBatches}. A `Migrated` interactive job returns its
 * "started" reply immediately, so this only has to carry the operation far enough to publish its
 * first pages and their acknowledgements. */
export const WGPU_TYPED_OPERATION_SETTLE_LIMIT = 64;

/** 📏️ Continuation polls per standing drain batch for one instance. */
export const WGPU_TYPED_OPERATION_DRAIN_BUDGET = 4_096;

/** 📏️ Retained authority for the host effects a drain accumulates between drains. An operation
 * publishes at most one host effect per continuation turn, so a completion that never arrives would
 * otherwise grow without bound; exceeding it fails closed. */
export const WGPU_TYPED_OPERATION_EFFECT_CAPACITY = 4_096;

const wgpuDownloadRouters = new Map<number, TypedOperationRouter>();
const wgpuDownloadOwners = new Map<number, Map<bigint, bigint>>();
const wgpuCompletedDownloads = new Map<number, { operation: bigint; effect: WireVariant }[]>();

function wgpuDownloadRouter(instanceId: number): TypedOperationRouter {
  let router = wgpuDownloadRouters.get(instanceId);
  if (!router) { router = new TypedOperationRouter(); wgpuDownloadRouters.set(instanceId, router); }
  return router;
}

export function completeWgpuDownload(instanceId: number, operation: bigint): boolean {
  const router = wgpuDownloadRouters.get(instanceId);
  if (!router) return false;
  const queue = wgpuCompletedDownloads.get(instanceId) ?? [];
  if (queue.length >= TYPED_OPERATION_DOWNLOAD_CAPACITY) throw new Error("wgpu-download.completion-capacity");
  const effect = router.takeDownload(instanceId, operation);
  if (!effect) return false;
  queue.push({ operation, effect });
  wgpuCompletedDownloads.set(instanceId, queue);
  return true;
}

export function takeWgpuDownloads(instanceId: number): { operation: bigint; effect: WireVariant }[] {
  const queue = wgpuCompletedDownloads.get(instanceId) ?? [];
  wgpuCompletedDownloads.delete(instanceId);
  const owners = wgpuDownloadOwners.get(instanceId);
  for (const entry of queue) owners?.delete(entry.operation);
  return queue;
}

export function retireWgpuDownloads(instanceId: number): void {
  wgpuDownloadRouters.get(instanceId)?.closeAll();
  wgpuDownloadRouters.delete(instanceId);
  wgpuDownloadOwners.delete(instanceId);
  wgpuCompletedDownloads.delete(instanceId);
}

type WgpuSettlementPage = { readonly token: { readonly receiver: number; readonly operation: bigint; readonly generation: bigint; readonly sequence: number; readonly attempt: number }; readonly lane: number; readonly payload: Uint8Array };
export type WgpuSettlement = { readonly operation: string; readonly generation: string; readonly sequence: number; readonly attempt: number; readonly status: "succeeded" | "cancelled" | "faulted" | "unconfirmed"; readonly code?: string; readonly message?: string };
export type WgpuSettlementBatch = { readonly receipts: readonly WgpuSettlement[]; readonly overflow: boolean };
const wgpuSettlements = new Map<number, { receipts: WgpuSettlement[]; overflow: boolean }>();

/** 🧾️ Projects only terminal pages addressed to this globally allocated instance. */
export async function observeWgpuSettlements(instance: number, pages: readonly WgpuSettlementPage[]): Promise<void> {
  for (const page of pages) {
    if (page.token.receiver !== instance || (page.lane !== 10 && page.lane !== 11)) continue;
    let status: WgpuSettlement["status"] = "unconfirmed", code: string | undefined, message: string | undefined;
    try {
      const body = new TextDecoder("utf-8", { fatal: true }).decode(page.payload);
      if (page.lane === 10 && body === "typed-operation-complete") status = "succeeded";
      else if (page.lane === 10 && body === "") status = "cancelled";
      else {
        await decodeJsonSyntax(body, JsonMemberPolicy.Reject, { maximumBytes: 65536, maximumNodes: 4096, maximumDepth: 64, chunk: 4096, cancelled: () => false, progress: () => {}, yield: async () => {} });
        const value: unknown = JSON.parse(body);
        if (value !== null && typeof value === "object" && !Array.isArray(value)) {
          const object = value as Record<string, unknown>;
          if (page.lane === 10 && object.version === 1 && object.kind === "terminal" && typeof object.operationId === "string" && typeof object.generation === "string" && /^\d+$/.test(object.operationId) && /^\d+$/.test(object.generation) && BigInt(object.operationId) === page.token.operation && BigInt(object.generation) === page.token.generation) {
            if (object.outcome === "complete") status = "succeeded";
            else if (object.outcome === "cancelled") status = "cancelled";
            else if (object.outcome === "fault") status = "faulted";
          } else if (page.lane === 11 && typeof object.code === "string" && object.code.length > 0 && typeof object.message === "string" && typeof object.origin === "string" && typeof object.severity === "string" && typeof object.retryable === "boolean" && object.scope !== null && typeof object.scope === "object" && !Array.isArray(object.scope)) {
            status = "faulted"; code = object.code; message = object.message;
          }
        }
      }
    } catch { status = "unconfirmed"; }
    const queue = wgpuSettlements.get(instance) ?? { receipts: [], overflow: false };
    if (queue.receipts.length === 64) { queue.receipts = []; queue.overflow = true; }
    queue.receipts.push({ operation: String(page.token.operation), generation: String(page.token.generation), sequence: page.token.sequence, attempt: page.token.attempt, status, ...(code === undefined ? {} : { code }), ...(message === undefined ? {} : { message }) });
    wgpuSettlements.set(instance, queue);
  }
}

/** 📤️ Takes one instance’s confirmed and refused terminal pages in order. */
export function takeWgpuSettlements(instance: number): WgpuSettlementBatch {
  const queue = wgpuSettlements.get(instance) ?? { receipts: [], overflow: false };
  wgpuSettlements.delete(instance);
  return queue;
}

/** 📬️ The wgpu host's half of the typed-operation result exchange.
 *
 * ⚖️ `route_exchange_output` (`⚛️reactor/🔄️turn/🦀️.rs`) publishes a mounted operation's result pages as
 * `Effect::SendMessage{Shell{instance}}` beside the ordinary `AppFrame` replies, and the guest PARKS
 * the operation until the host answers each page with its ACK token. A host that does not answer
 * freezes the operation mid-flight — which is why `flowEvalTick` could reach the guest's command door
 * on this target and never produce a `flowEvalResolve`. This type is the whole obligation in one
 * place: collect the pages out of a turn's effects, hand back the acknowledgements the next
 * submission owes, surface a fault page by name, and leave the remaining effects untouched for the
 * host's own routing. The page codec itself is `🖼️wire-turn/🟦️.ts`'s, shared with React. */
export class WgpuTypedOperationDrive {
  #acknowledgements: TypedOperationAckEvent[] = [];
  #deferredEvents = 0;
  #pages = 0;
  #terminal = false;
  #observations = 0;
  #status = "";
  readonly #hostEffects = new WeakMap<WireTurnResult, readonly WireVariant[]>();

  readonly instanceId: number;

  constructor(instanceId: number) { this.instanceId = instanceId; }

  /** 📬️ Scans one submitted turn and its native acknowledgement replies, retaining only the submitted turn's deferred count. */
  async observe(turns: readonly WireTurnResult[]): Promise<void> {
    const submitted = turns[0];
    if (submitted && !this.#hostEffects.has(submitted)) this.#deferredEvents = submitted.deferredEvents ?? 0;
    for (const turn of turns) {
      if (this.#hostEffects.has(turn)) continue;
      const scan = scanTypedOperationPages(turn.effects, wgpuCancellationAdmissions);
      await observeWgpuSettlements(this.instanceId, scan.pages);
      const downloads = turn.effects.filter(effect => { const page = typedOperationResult(effect); return page?.lane === 9 || page?.lane === 11; });
      if (downloads.some(effect => typedOperationResult(effect)?.token.receiver !== this.instanceId)) throw new Error("wgpu-download.receiver-mismatch");
      if (downloads.length) {
        const owners = wgpuDownloadOwners.get(this.instanceId) ?? new Map<bigint, bigint>();
        const next = new Map(owners);
        for (const effect of downloads) {
          const page = typedOperationResult(effect)!;
          if (page.lane === 9) {
            const generation = next.get(page.token.operation);
            if (generation !== undefined && generation !== page.token.generation) throw new Error("wgpu-download.generation-conflict");
            if (generation === undefined && next.size >= TYPED_OPERATION_DOWNLOAD_CAPACITY) throw new Error("wgpu-download.custody-capacity");
            next.set(page.token.operation, page.token.generation);
          } else if (next.get(page.token.operation) === page.token.generation) next.delete(page.token.operation);
        }
        const call = wgpuDownloadRouter(this.instanceId).open("wgpu-download", false);
        try { await call.accept(downloads); } finally { call.close(); }
        wgpuDownloadOwners.set(this.instanceId, next);
      }
      this.#hostEffects.set(turn, scan.kept);
      this.#acknowledgements.push(...scan.acknowledgements);
      this.#pages += scan.pages.length;
      this.#terminal ||= scan.terminal;
    }
    this.#observations += 1;
    this.#status = wireTurnStatusTag(turns.at(-1)?.status) === "more-work" ? "more-work" : "other";
    if (this.#observations % 256 === 0) this.report("heartbeat");
  }

  /** 📬️ The acknowledgements the NEXT submitted turn owes, handed over exactly once. */
  takeAcknowledgements(): readonly TypedOperationAckEvent[] {
    const owed = this.#acknowledgements;
    this.#acknowledgements = [];
    return owed;
  }

  /** 🧩️ Every effect of `turns` that was NOT transport — pages already consumed by {@link observe}. */
  hostEffects(turns: readonly WireTurnResult[]): WireVariant[] {
    return turns.flatMap((turn) => this.#hostEffects.get(turn) ?? turn.effects);
  }

  /** 🔄️ Whether the actor still owes this call a turn: an unanswered page, or a guest that says it
   * has work left this activation. */
  owesASettle(last: WireTurnResult | undefined): boolean {
    return this.#deferredEvents > 0 || this.#acknowledgements.length > 0 || wireTurnStatusTag(last?.status) === "more-work";
  }

  /** 🔄️ Whether the turns just accepted did anything at all — a settle loop that keeps submitting
   * against a silent actor is the drain's job, not a host call's. */
  progressed(turns: readonly WireTurnResult[]): boolean {
    return this.#deferredEvents > 0 || this.#acknowledgements.length > 0 || turns.some((turn) => turn.uiPatches.length > 0 || turn.effects.length > 0);
  }

  report(phase: string): void {
    if (turnDiagnosticsEnabled()) console.debug(`[TRACE] wgpu typed-operation drive ${JSON.stringify({ instance: this.instanceId, phase, observations: this.#observations, status: this.#status, deferred: this.#deferredEvents, pages: this.#pages, acknowledgements: this.#acknowledgements.length, terminal: this.#terminal })}`);
  }
}

/** 🏁️ One guest publication that answers NO host call, as the shell takes it between two dispatches.
 *
 * ⚖️ A typed operation outlives the command that started it: the admitting reply carries no outcome, and the
 * operation's own `UiDirtyScope` and command-log delta arrive turns later — on an `AppFrame::OperationCompleted`, the
 * ONLY carrier of both, and on the throttled UI-progress `Invocation` frames a long run pushes meanwhile. React hears
 * them through `subscribeOperationCompletions` and `subscribeOperationProgress`. This target heard neither: the
 * completion matched no waiter and fell into the channel's completion lane nothing subscribed to, the progress scope
 * waited in the leftover ledger for a dispatch that had no reason to come. An operation that ended on the standing
 * drain — an example load of a few hundred one-item steps, the replay behind an accepted history edit — therefore
 * changed the document and left the surface and the History rows as they were
 * (ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING, live fault F11).
 *
 * The law of what each publication owes the shell is the shared corpus
 * `🧱️elements/🛠️ShellHelpers/🧫️fixtures/🧫️operation-publication/🔣️.json`. */
export type WgpuOperationPublication = {
  /** 🏁️ `true` for an `AppFrame::OperationCompleted`; `false` for a UI-progress frame and for the drain's own report. */
  readonly completed: boolean;
  /** 🏗️ The typed operation a completion ends, decimal. */
  readonly operation?: string;
  readonly uiScope?: NonNullable<InvocationResponse["uiScope"]>;
  readonly historyPatch?: NonNullable<InvocationResponse["historyPatch"]>;
  /** 🧯️ Why the standing drain stopped — the shell tells it as a notice; a refused completion is never silence. */
  readonly fault?: string;
  /** 🧹️ The bounded lane gave up entries before this one: the shell re-reads the whole history projection. */
  readonly resync?: true;
  readonly requestedEffects?: readonly Effect[];
};

/** 🏁️ Per-instance publications the shell has not taken yet, oldest first ({@link takeOperationPublications}). */
export const pendingOperationPublications = new Map<number, WgpuOperationPublication[]>();

/** 📏️ How many untaken publications one instance keeps. A history patch is a DELTA — its rows exist nowhere else — so
 * a lane that outgrows this authority never drops its oldest entries: it collapses into one `resync` publication. */
export const WGPU_OPERATION_PUBLICATION_CAPACITY = 64;

/** 🏁️ Queues one publication for the shell's next take. A publication that dirtied nothing, patched no history and
 * reports no fault is bookkeeping — a retained operation completes on every drain poll — and is not queued at all. */
export function stashOperationPublication(instanceId: number, publication: WgpuOperationPublication): void {
  if (!publication.requestedEffects?.length && publication.fault === undefined && publication.historyPatch === undefined && publication.resync !== true && (publication.uiScope === undefined || publication.uiScope.kind === "none")) return;
  const queue = [...(pendingOperationPublications.get(instanceId) ?? []), publication];
  const requestedEffects = queue.flatMap(entry => entry.requestedEffects ?? []);
  if (requestedEffects.length > WGPU_TYPED_OPERATION_EFFECT_CAPACITY) throw new Error("wgpu-bridge.background-effect-capacity");
  if (queue.length <= WGPU_OPERATION_PUBLICATION_CAPACITY) {
    pendingOperationPublications.set(instanceId, queue);
    return;
  }
  const fault = queue.reduce<string | undefined>((last, entry) => entry.fault ?? last, undefined);
  pendingOperationPublications.set(instanceId, [{ completed: queue.some((entry) => entry.completed), uiScope: { kind: "full" }, resync: true, ...(fault === undefined ? {} : { fault }), ...(requestedEffects.length ? { requestedEffects } : {}) }]);
}

/** 🏁️ The publication one `AppChannelClient.onOperationCompleted` completion is — its scope and history patch, each
 * only when the frame carried one. */
export function operationCompletionPublication(completion: { readonly operation?: bigint; readonly uiScope?: unknown; readonly historyPatch?: unknown }): WgpuOperationPublication {
  const uiScope = completion.uiScope as InvocationResponse["uiScope"] | null;
  const historyPatch = completion.historyPatch as InvocationResponse["historyPatch"] | null;
  return { completed: true, ...(completion.operation === undefined ? {} : { operation: String(completion.operation) }), ...(uiScope ? { uiScope } : {}), ...(historyPatch && typeof historyPatch === "object" ? { historyPatch } : {}) };
}

/** 🎞️ Queues the scope and history patch of one uncorrelated UI-progress `Invocation` frame the standing drain
 * uncovered, and answers whether the lane now carries EVERYTHING that frame said. A frame with an output, diagnostics
 * or mutations still owes the next dispatch its fold ({@link wgpuInvocationFromFrames}); a pure progress frame owes it
 * nothing, and left in the leftover ledger it would be folded a second time over that dispatch's own scope. */
export function stashOperationProgress(instanceId: number, frame: Uint8Array): boolean {
  const decoded = decodeAppFrame(frame) as AppFrameValue;
  if (!("Invocation" in decoded) || decoded.Invocation.in_reply_to !== 0) return false;
  const carried = decoded.Invocation;
  if (carried.ui_scope.length === 0 && carried.history_patch.length === 0) return false;
  const uiScope = carried.ui_scope.length > 0 ? (decodePackWire(new Uint8Array(carried.ui_scope), "progress.uiScope") as InvocationResponse["uiScope"] | null) : null;
  const historyPatch = carried.history_patch.length > 0 ? (decodePackWire(new Uint8Array(carried.history_patch), "progress.historyPatch") as InvocationResponse["historyPatch"] | null) : null;
  stashOperationPublication(instanceId, { completed: false, ...(uiScope ? { uiScope } : {}), ...(historyPatch && typeof historyPatch === "object" ? { historyPatch } : {}) });
  return carried.output.length === 0 && carried.diagnostics.length === 0 && carried.mutations.length === 0 && carried.inverse_group.length === 0;
}

/** 🏁️ Hands the shell every publication queued for `instanceId` since its last take, oldest first. */
export function takeOperationPublications(instanceId: number): readonly WgpuOperationPublication[] {
  const queue = pendingOperationPublications.get(instanceId) ?? [];
  pendingOperationPublications.delete(instanceId);
  return queue;
}

/** 📥️ Projects the four `pack`-typed payloads of one `Invocation` reply frame onto exact JSON. The wire
 * codec returns lossless integer carriers, so a raw decode would hand the shell `{kind, value}` objects
 * wherever a plugin returned a `u64` — the `render`/`handleAction` output, the diagnostics list, the UI
 * scope and the history patch all cross this one boundary. */
export type AppFrameInvocationPayload = { readonly output: ArrayLike<number>; readonly diagnostics: ArrayLike<number>; readonly ui_scope: ArrayLike<number>; readonly history_patch: ArrayLike<number>; readonly mutations: ArrayLike<number>; readonly inverse_group: ArrayLike<number> };

export function decodeInvocationPayloads(frame: AppFrameInvocationPayload): Pick<InvocationResponse, "output" | "diagnostics" | "uiScope" | "historyPatch" | "mutations" | "inverseGroup"> {
  const diagnostics = decodePackWire(new Uint8Array(frame.diagnostics), "invocation.diagnostics");
  const historyPatch = decodePackWire(new Uint8Array(frame.history_patch), "invocation.historyPatch");
  return {
    ...decodeInvocationResultPacks(frame),
    output: decodePackWire(new Uint8Array(frame.output), "invocation.output"),
    diagnostics: Array.isArray(diagnostics) ? (diagnostics as InvocationResponse["diagnostics"]) : [],
    uiScope: decodePackWire(new Uint8Array(frame.ui_scope), "invocation.uiScope") as InvocationResponse["uiScope"],
    historyPatch: historyPatch && typeof historyPatch === "object" ? (historyPatch as InvocationResponse["historyPatch"]) : undefined,
  };
}

/** 📬️ Folds ONE call's answer out of the frames it resolved with AND the leftover effects the same
 * outcome carried — the wgpu twin of `PluginRuntime`'s `invocationFromFrames`, and the only place
 * this target decides what a dispatch answered.
 *
 * 🕹️ The leftover half is not an extra: a framework-reserved tool verb (`interactionSelect`,
 * `interactionHover`, `clearSelection`, `selectAll`, `setSelectionMode`, `setGranularity`) is
 * ADMITTED by the dispatch turn with an empty `InvocationResult` and a `SpawnJob`, and its real
 * answer — `output.interactionView` plus the app-declared refresh scope — is published by the job's
 * completion turn, which lands in the leftover lane. Reading the frames alone therefore answers
 * `uiScope: undefined` (the shell reads `UiDirtyScope::None`), so `refresh` renders NOTHING, the
 * guest is never asked to re-render, and its `World3dScene.selectionJson` stays `[]` however the
 * pick went — the wgpu selection round trip's own defect, measured on 6118 across 7 of 8
 * generation3d examples in both roles (ticket 26/09/09/PROCEDURAL-3D-END-TO-END,
 * `📓️wgpu-selection-roundtrip-2026-09-15.md`).
 *
 * Per-field, never wholesale: an admission that already carried mutations or a history patch must
 * not be blanked by a completion frame that carries neither. */
export function wgpuInvocationFromFrames(frames: readonly AppFrameValue[], leftover: readonly WireVariant[]): InvocationResponse {
  let output: unknown = null;
  let diagnostics: InvocationResponse["diagnostics"] = [];
  let uiScope: InvocationResponse["uiScope"];
  let historyPatch: InvocationResponse["historyPatch"];
  let mutations: InvocationResponse["mutations"] = [];
  let inverseGroup: InvocationResponse["inverseGroup"] = { invocationId: "", mutations: [], inverseMutations: [] };
  const applyInvocationFrame = (frame: AppFrameInvocationPayload): void => {
    if (frame.output.length) output = decodePackWire(new Uint8Array(frame.output), "invocation.output");
    if (frame.diagnostics.length) {
      const decoded = decodePackWire(new Uint8Array(frame.diagnostics), "invocation.diagnostics");
      diagnostics = Array.isArray(decoded) ? (decoded as InvocationResponse["diagnostics"]) : [];
    }
    if (frame.ui_scope.length) uiScope = decodePackWire(new Uint8Array(frame.ui_scope), "invocation.uiScope") as InvocationResponse["uiScope"];
    if (frame.history_patch.length) {
      const decoded = decodePackWire(new Uint8Array(frame.history_patch), "invocation.historyPatch");
      historyPatch = decoded && typeof decoded === "object" ? (decoded as InvocationResponse["historyPatch"]) : undefined;
    }
    if (frame.mutations.length || frame.inverse_group.length) ({ mutations, inverseGroup } = decodeInvocationResultPacks(frame));
  };
  for (const frame of frames) {
    if ("Invocation" in frame) {
      applyInvocationFrame(frame.Invocation);
    } else if ("Error" in frame) {
      const fault = decodeFaultFromWire(frame.Error.fault, decodePackValue);
      if (fault) throw new SemioFaultError(fault);
      throw new Error(`invocation failed: ${faultDisplayMessage(frame.Error.fault, decodePackValue)}`);
    }
  }
  for (const frame of leftoverShellInvocationFrames<AppFrameValue>(leftover, decodeAppFrame)) {
    if ("Invocation" in frame) applyInvocationFrame(frame.Invocation);
  }
  const requestedEffects = leftover.map((effect) => wgpuHostEffect(effect)).filter((effect): effect is Effect => effect !== null);
  return { output, mutations, inverseGroup, diagnostics, requestedEffects, events: [], uiScope, historyPatch };
}

export async function performInvocation(client: AppChannelClient, instanceId: number, invocation: unknown, viewState: unknown, dispatch?: PluginDispatchHintV1): Promise<InvocationResponse> {
  return performPackedInvocation(client, instanceId, encodePackValue(invocation), viewState, dispatch);
}

/** 📫️ Sends an admitted command backing without packing the invocation again. */
export async function performPackedInvocation(client: AppChannelClient, instanceId: number, commandPack: Uint8Array, viewState: unknown, dispatch?: PluginDispatchHintV1): Promise<InvocationResponse> {
  const frames = await client.command(commandPack, viewState, dispatch);
  const leftover = pendingTurnEffects.get(instanceId) ?? [];
  const result = wgpuInvocationFromFrames(frames, leftover);
  pendingTurnEffects.delete(instanceId);
  return result;
}

/** 🎛️ Optional steering for one {@link WgpuPluginHandle.invoke} call — the wgpu twin of
 * `PluginExtensionInvokeContext` (`🔌️PluginRuntime/🟦️.tsx`). */
export interface WgpuPluginInvokeContext {
  readonly originInstanceId?: number;
  readonly signal?: AbortSignal;
  readonly onProgress?: (progress: { readonly capability: string; readonly turns: number; readonly budget: number }) => void;
}

/** 🐚️ The typed handle this file hands to a `bootFrameworkOsWgpu`/`🟦️.ts` caller — narrower than
 * `PluginRuntime`'s wide `PluginWasmHandle` (no transactions/merge/conflicts/backbone/presence): only
 * the surface `🌉️ProgramBridge/🎯️targets/🧊️wgpu/🦀️.rs`'s `wasm32` branch actually calls. */
export interface WgpuPluginHandle extends MediaTransportPort {
  readonly sendNaturalSourceAction?: PluginWasmHandle["sendNaturalSourceAction"];
  readonly pluginId: string;
  readonly manifest: PluginManifest;
  /** 🪪️ The package this module was admitted as, off its served descriptor — the identity a hub
   * execution-target lease must name before the shell binds a hub document to this program. */
  readonly packageId: string;
  readonly componentSha256: string;
  readonly createApp: (appId: string) => Promise<number>;
  readonly destroyApp: (instanceId: number) => Promise<void>;
  readonly readAppDocumentIdentity: (instanceId: number) => Promise<{ readonly appInstanceId: number; readonly parentDocumentId: string | null; readonly baseRevision: string }>;
  readonly readDocumentFrontier: (instanceId: number, signal?: AbortSignal) => Promise<import("@semio-tech/framework/replication").LocalInteractionIdentity>;
  /** 🎯️ `dispatch` (`PluginDispatchHintV1`, kernel) is the input ledger's causal `order` for this one
   * call, threaded into {@link serializeWgpuActorCall} — see its `## order` section; absent ⇒ arrival order. */
  readonly handleAction: (instanceId: number, invocation: unknown, viewState: unknown, dispatch?: PluginDispatchHintV1) => Promise<InvocationResponse>;
  readonly handleCommand: (instanceId: number, invocation: unknown, viewState: unknown, dispatch?: PluginDispatchHintV1) => Promise<InvocationResponse>;
  readonly render: (instanceId: number, surfaceId: string, bodyKey: string, viewState: unknown) => Promise<unknown>;
  readonly renderDocument: (instanceId: number, surfaceId: string, bodyKey: string, viewState: unknown) => Promise<string>;
  readonly contextMenu: (instanceId: number, request: unknown) => Promise<unknown>;
  readonly readWindowConfigPacks: (instanceId: number) => Promise<readonly WindowConfigPackEntry[]>;
  readonly loadWindowConfigPack: (instanceId: number, entry: WindowConfigPackEntry) => Promise<void>;
  readonly captureExtensionCompletion: (instanceId: number, req: bigint) => WgpuPluginExtensionCompletion;
  readonly captureDocumentOriginalCompletion: (instanceId: number, req: bigint) => WgpuPluginExtensionCompletion;
  /** 📥️ Calls INTO this program — the wgpu counterpart of `PluginRuntime`'s own `invoke`, driving the
   * SAME `Event::Request`/`respond` protocol through the SAME `driveInboundRequest` so the two
   * renderer targets cannot diverge into two inbound-call ABIs. */
  readonly invoke: (capability: string, request: Uint8Array | string, context?: WgpuPluginInvokeContext) => Promise<Uint8Array>;
  readonly dispatchInvokeExtension: (instanceId: number, extensionId: string, capability: string, requestJson: string, req: bigint) => Promise<InvocationResponse>;
  readonly pushScopedContributions: (instanceId: number, appId: string, viewStateJson: string) => Promise<InvocationResponse>;
  /** 📡️ Binds or retires this instance's document backbone at `uri` for `bindingGeneration` — the
   * browser twin of the native `DocumentBackboneBindingCommandV1` exchange. Resolves the host effects
   * the guest left beside its verified receipt; a refusal rejects with the guest's own code. */
  readonly documentBackbone: (instanceId: number, operation: "bind" | "retire", bindingGeneration: bigint, uri: string) => Promise<InvocationResponse>;
  /** 📥️ Delivers one hot backbone message from the document actor at `uri` to this instance. */
  readonly receiveDocumentBackbone: (instanceId: number, uri: string, payload: Uint8Array) => Promise<InvocationResponse>;
  /** 📥️ Force-applies one `protocol::encode_envelopes` causal batch (`AppCommand::ApplyEnvelopes`). */
  readonly applyMutations: (instanceId: number, operations: Uint8Array) => Promise<void>;
  /** 🗃️ Restores one encoded document archive — the one whole-document load (a plain document is an archive without members):
   * stepped admit, poll and acknowledge through `AppChannelClient.loadDocumentArchive`, so a long history folds across turns. */
  readonly subscribeWgpuDownloads: (listener: (instanceId: number) => void) => () => void;
  readonly takeWgpuDownloads: (instanceId: number) => { operation: bigint; effect: WireVariant }[];
  readonly takeSegmentedDownloadChunk: (instanceId: number, operationId: bigint) => Promise<Uint8Array | undefined>;
  readonly retireSegmentedDownload: (instanceId: number, operationId: bigint) => Promise<void>;
  readonly loadAppDocumentArchive: (instanceId: number, archive: Uint8Array, signal?: AbortSignal, progress?: (status: { readonly completed: number }) => void) => Promise<void>;
  readonly inspectAppDocumentArchive?: (instanceId: number, archive: Uint8Array, signal?: AbortSignal, progress?: (status: { readonly completed: number }) => void) => Promise<number>;
  readonly readAppDocumentReplayCoverage?: (instanceId: number, documentId: string, inspectionOperation: number, frames: readonly Uint8Array[], signal: AbortSignal, progress?: (completed: number, total: number | null) => void) => Promise<readonly number[]>;
  /** 🪪️ Takes custody of one attributed document effect, so its outcome and progress are owned by its exact identity. */
  readonly adoptHostDocumentEffect: (instanceId: number, operation: bigint, generation: bigint, sequence: number, attempt: number) => void;
  /** 📦️ The next attributed document effect the guest published, as bytes with its exact origin, or `null`. */
  readonly takeAttributedDocumentEffect: (instanceId: number) => WgpuAttributedDocumentEffect | null;
  /** 🤝️ Delivers one host outcome to its guest; settles (`true`) only once the guest's exact receipt page is acknowledged. */
  readonly acknowledgeHostDocumentOutcome: (instanceId: number, receipt: Uint8Array) => Promise<boolean>;
  /** 📈️ Reports absolute host load progress for one adopted effect; best effort and coalesced while the actor is busy. */
  readonly notifyHostDocumentProgress: (instanceId: number, progress: Uint8Array) => void;
  /** 🧹️ Releases every adopted effect of one instance and aborts what is still running. */
  readonly retireHostDocumentEffects: (instanceId: number) => void;
  /** 📂️ Delivers declared media (`AppCommand::MediaIn`) and waits for its mutation commit: how a picked natural file enters a fresh instance. */
  readonly importAppMedia: (instanceId: number, port: string, descriptor: unknown, data: Uint8Array) => Promise<void>;
  /** 📚️ Captures the complete drawing, history and owned members before a surface transfer. */
  readonly readAppDocumentArchive: (instanceId: number, signal?: AbortSignal, progress?: (completed: number, total: number | null) => void) => Promise<Uint8Array>;
  readonly readDecodedState: (instanceId: number, query: unknown) => Promise<unknown>;
  readonly inspectPortableArchive: (appId: string, archive: Uint8Array, signal: AbortSignal, progress?: (completed: number, total: number | null) => void) => Promise<readonly string[]>;
  /** 🧾️ The instance's whole history projection (`AppCommand::ReadHistory` → `HistorySnapshot`), the browser twin of the
   * native shell's `read_history` — what a restored document archive re-reads its rows and head from. */
  readonly readHistory: (instanceId: number) => Promise<unknown>;
  /** 📇️ Answers one shell-channel call the live guest serves alone. */
  readonly answerGuestCall: (instanceId: number, artifactRef: string, command: ShellAppCommandV1, operation: AgentGuestOperationV1) => Promise<ShellAppFrameV1>;
  /** 🔭️ The output one previewed invocation answers, decoded; `null` when it answers none. */
  readonly previewOutput: (instanceId: number, request: Uint8Array) => Promise<unknown>;
  /** 🧬️ Calls this program's component `codec` interface on a live instance's actor, serialized with
   * its turns: the browser twin of the native `OwnedComponentDocumentCodec`. A guest fault rejects
   * with the fault's display message; a program with no live instance refuses. */
  readonly codec: <Request extends ActorCodecRequest>(request: Request) => Promise<ActorCodecSuccess<Request["operation"]>>;
  /** 👥️ The last `AppFrame::Ephemeral` this instance's guest appended to an answer (`AppChannelClient.ephemeral`),
   * or `null` — what the shell's presence heartbeat carries as the peer's app presence pack and interaction. */
  readonly ephemeralSnapshot: (instanceId: number) => WgpuEphemeralSnapshot | null;
  /** 🏁️ What the guest published between two host calls since the last take — typed-operation completions, UI-progress
   * frames and the standing drain's own fault: the wgpu twin of React's `subscribeOperationCompletions` and
   * `subscribeOperationProgress` ({@link takeOperationPublications}). */
  readonly takeOperationPublications: (instanceId: number) => readonly WgpuOperationPublication[];
  readonly takeOperationSettlements: (instanceId: number) => WgpuSettlementBatch;
  readonly dispose: () => Promise<void>;
}

/** 👥️ One instance's published ephemeral state as the JS bridge hands it to Rust: pack bytes, never number arrays —
 * the app presence pack, the interaction slice, and the guest's own tool run and history edit (`AppFrame::Ephemeral`
 * `tool_run` / `history_edit`, empty when it has none), which the presence heartbeat publishes like React's. */
export type WgpuEphemeralSnapshot = { readonly presence: Uint8Array; readonly presenceGeneration: number; readonly interaction: Uint8Array; readonly toolRun: Uint8Array; readonly historyEdit: Uint8Array };

/** 👥️ Projects the app channel's last ephemeral frame onto the bridge's byte shape. */
export function wgpuEphemeralSnapshot(ephemeral: { readonly presence: readonly number[]; readonly presenceGeneration: number; readonly interaction: readonly number[]; readonly toolRun: readonly number[]; readonly historyEdit: readonly number[] } | null): WgpuEphemeralSnapshot | null {
  return ephemeral === null
    ? null
    : { presence: Uint8Array.from(ephemeral.presence), presenceGeneration: ephemeral.presenceGeneration, interaction: Uint8Array.from(ephemeral.interaction), toolRun: Uint8Array.from(ephemeral.toolRun), historyEdit: Uint8Array.from(ephemeral.historyEdit) };
}
