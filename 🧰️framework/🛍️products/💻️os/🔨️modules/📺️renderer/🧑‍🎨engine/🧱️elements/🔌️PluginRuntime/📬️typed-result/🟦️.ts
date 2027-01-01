import { GUEST_HOST_ANSWER_CEILING_BYTES } from "@semio-tech/framework";
import { type TypedOperationToken, typedOperationDiagnosticFragment } from "@semio-tech/framework/actor/wire-turn";
import { typedOperationArtifactReceipt } from "@semio-tech/framework-actor/wire-turn/turn-result";
import { OperationDiagnosticObservers } from "@semio-tech/framework/actor/wire-turn/diagnostic/delivery";
import { OperationDiagnosticInbox } from "@semio-tech/framework/actor/wire-turn/diagnostic";
import { NativeDecodeControl } from "@semio-tech/framework/value/decode";
import type { Diagnostic as OwnedOperationDiagnostic } from "@semio-tech/framework/diagnostic/controlled";
import { SemioFaultError, type Fault, type FaultOrigin, type Severity } from "@semio-tech/framework";
import { yieldPluginUiContinuation } from "../⏩️continuation-yield/🟦️.ts";
/** 📬️ Typed-operation result pages: terminal and pending output carriers, the per-instance owner ledger routing fault pages to the host call that owns them, and the effect consumer.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | PluginRuntime}, which re-exports every public name below so import specifiers stay unchanged.
 */

import { type ShardEventEnvelope } from "@semio-tech/framework/actor/shard-client/wire";
import { TYPED_OPERATION_LANE_FAULT, TYPED_OPERATION_LANE_TERMINAL, typedOperationAcknowledgements as wireTypedOperationAcknowledgements, typedOperationResult as wireTypedOperationResult } from "@semio-tech/framework/actor/wire-turn";
import { CLAIMED_DOWNLOAD_HANDLE, parseClaimedDownloadMetadata } from "@semio-tech/framework/actor/wire-turn";
import { SEGMENTED_DOWNLOAD_MARKER_PREFIX } from "../../📤️SegmentedDownload/🟦️.ts";
import { decodeWirePack, DIRECTORY_PROJECTION_RECEIPT_SCHEMA, type WireTurnResult, type WireVariant } from "../🪝️wire-codec/🟦️.ts";

export const TYPED_OPERATION_TERMINAL_OUTPUT = "typed-operation-terminal-output";
export const TYPED_OPERATION_PENDING_OUTPUT = "typed-operation-pending-output";
export const TYPED_OPERATION_TERMINAL_SEEN = "typed-operation-terminal-seen";

//#region 🔖️plugin-runtime
//#region 🔖️ActorAdapter
//#region 📬️TypedOperationResult
/** 📬️ One turn's result pages and the acknowledgements they owe — the page codec is
 * `🖼️wire-turn.ts`'s, shared with the wgpu bridge; only the OWNER-attributing policy below is this
 * renderer's own. */
export const typedOperationResult = wireTypedOperationResult;

/** 🛑️ Per-instance owners that admit a host-cancel page's exact effect token; the page is acknowledged only once its owner returns `true`. */
export const hostCancellationAdmissions = new Map<number, (payload: Uint8Array) => boolean>();

/** 🛑️ Registers `admit` as the receiver's cancellation owner and returns the retirement that drops it, only if it is still the registered owner. */
export function registerHostCancellation(receiver: number, admit: (payload: Uint8Array) => boolean): () => void {
  hostCancellationAdmissions.set(receiver, admit);
  return () => { if (hostCancellationAdmissions.get(receiver) === admit) hostCancellationAdmissions.delete(receiver); };
}

export function typedOperationAcknowledgements(result: WireTurnResult): ShardEventEnvelope[] {
  return wireTypedOperationAcknowledgements(result, hostCancellationAdmissions);
}

/** 🚨️ Real fault code a typed-operation fault page is surfaced under when no host call may be
 * rejected with it — its operation never revealed a first result page to a live call, or the call that
 * owned it has already returned. Rejecting an arbitrary in-flight caller would misattribute someone
 * else's failure, which is exactly the defect this router exists to remove. */
export const TYPED_OPERATION_UNATTRIBUTED_FAULT = "interactive-job.unattributed-result-fault";

/** 🚨️ Real fault code the parked-result registry evicts its oldest entry under once its fixed
 * capacity is exhausted — an evicted fault is always surfaced, never silently dropped. */
export const TYPED_OPERATION_PARK_EVICTION_FAULT = "interactive-job.parked-result-capacity";

/** 📏️ Foreign fault pages one instance's router parks for their owning host call before the oldest is
 * evicted through {@link TYPED_OPERATION_PARK_EVICTION_FAULT}. */
export const TYPED_OPERATION_PARK_CAPACITY = 32;

/** 📥️ Bounds retained download metadata and completed replay witnesses per actor. */
export const TYPED_OPERATION_DOWNLOAD_CAPACITY = 32;
type DownloadPublication = { readonly payload: string; readonly effect: WireVariant; readonly claimed: boolean };
type RetainedDownload = DownloadPublication & { readonly token: TypedOperationToken; delivered: boolean };

function downloadEffect(token: TypedOperationToken, payload: Uint8Array): DownloadPublication {
  if (payload.byteLength > 65536) throw new Error("typed-operation download metadata exceeds its bound");
  const text = new TextDecoder("utf-8", { fatal: true }).decode(payload);
  const metadata: unknown = JSON.parse(text);
  if (!Array.isArray(metadata) || metadata.length !== 4) throw new Error("typed-operation download metadata is invalid");
  const [filename, mimeType, format, length] = metadata;
  if (typeof filename !== "string" || typeof mimeType !== "string" || !Number.isSafeInteger(length) || length < 0) throw new Error("typed-operation download metadata is invalid");
  const claimed = format === CLAIMED_DOWNLOAD_HANDLE;
  const data = String(token.operation);
  let encoding: string;
  if (claimed) {
    encoding = parseClaimedDownloadMetadata(payload, token).encoding;
  } else {
    if (format !== null && format !== "base64" && format !== "identity") throw new Error("typed-operation download metadata is invalid");
    encoding = SEGMENTED_DOWNLOAD_MARKER_PREFIX + (format ?? "identity");
  }
  return { payload: text, claimed, effect: { tag: "download-media-export", val: { filename, mimeType, data, encoding } } };
}

/** 🚨️ Real fault code of a typed-operation fault page whose payload is not a canonical Fault JSON object, so the shell still tells the person something went wrong and names the code. */
export const TYPED_OPERATION_UNDECODABLE_FAULT = "interactive-job.undecodable-fault";

/** 🎞️ The media port refusal a guest words as one fault code, as the framework's `MediaError::Payload` prints it. */
const MEDIA_REFUSAL_CODE = /^media payload error on port `[^`]*`: ([a-z][a-z0-9_-]*(?:\.[a-z0-9_-]+)+)$/u;

const FAULT_SEVERITIES: ReadonlySet<string> = new Set<Severity>(["info", "warning", "error", "fatal"]);
const FAULT_ORIGINS: ReadonlySet<string> = new Set<FaultOrigin>(["edge", "renderer", "os", "module", "plugin", "app", "extension", "framework"]);

/** 🏷️ A {@link SemioFaultError} decoded from a typed-operation fault page: the guest's own refusal of one operation. It is told with {@link settledFaultNoticeV1}'s words (the app's declared notice, else the code and cause) whether its page arrives after the owning call returned (the fault fan-out) or inside it (this error reaching the dispatch's `catch`): an inline one-shot publishes its refusal in the very turn of its dispatch. */
export class TypedOperationFaultError extends SemioFaultError {}

const quietOperationFaults = new Set<string>();
const QUIET_OPERATION_CAPACITY = 256;
const settlingOperationFaults = new Set<string>();

/** 🏁️ Whether completion callbacks are receiving this fault synchronously. */
export function operationFaultIsSettlingV1(receiver: number, operation: bigint): boolean { return settlingOperationFaults.has(`${receiver}/${operation}`); }

/** 🔕️ Whether a pending operation was started without user-facing notice authority. */
export function operationFaultIsQuietV1(receiver: number, operation: bigint): boolean { return quietOperationFaults.has(`${receiver}/${operation}`); }

/** 🤫️ Marks an operation the host started on its own (a framing tick): its refusal is logged, never announced to the person. */
export function quietOperationFaultsV1(receiver: number, operation: bigint): void {
  quietOperationFaults.add(`${receiver}/${operation}`);
  if (quietOperationFaults.size > QUIET_OPERATION_CAPACITY) quietOperationFaults.delete(quietOperationFaults.values().next().value!);
}

/** 🔎️ Whether `error` is the refusal of a typed operation ({@link TypedOperationFaultError}) and not a fault of the dispatch itself. */
export function isTypedOperationFault(error: unknown): error is TypedOperationFaultError {
  return error instanceof TypedOperationFaultError;
}

/** 🧯️ Decodes one typed-operation fault page into a {@link TypedOperationFaultError}: the canonical Fault JSON a guest settles a refusal with keeps its `code`, `params`, `severity` and `causes`, so the shell's fault catalog resolves the localized notice exactly as for a refused command; a payload that is not such an object becomes {@link TYPED_OPERATION_UNDECODABLE_FAULT} carrying the text, never a plain `Error`. */
export function typedOperationFaultError(text: string): TypedOperationFaultError {
  let raw: unknown;
  try { raw = JSON.parse(text); } catch { raw = undefined; }
  const object = raw !== null && typeof raw === "object" && !Array.isArray(raw) ? raw as Record<string, unknown> : undefined;
  if (object === undefined || typeof object.code !== "string" || object.code === "") {
    return new TypedOperationFaultError({ origin: "plugin", code: MEDIA_REFUSAL_CODE.exec(text)?.[1] ?? TYPED_OPERATION_UNDECODABLE_FAULT, severity: "error", message: text, scope: {}, retryable: false });
  }
  const params = object.params !== null && typeof object.params === "object" && !Array.isArray(object.params)
    ? Object.fromEntries(Object.entries(object.params as Record<string, unknown>).filter((entry): entry is [string, string] => typeof entry[1] === "string"))
    : undefined;
  const causes = Array.isArray(object.causes)
    ? object.causes.flatMap((cause): { readonly message: string; readonly code?: string }[] => cause !== null && typeof cause === "object" && typeof (cause as { message?: unknown }).message === "string" ? [{ message: (cause as { message: string }).message, ...(typeof (cause as { code?: unknown }).code === "string" ? { code: (cause as { code: string }).code } : {}) }] : [])
    : undefined;
  const fault: Fault = {
    origin: typeof object.origin === "string" && FAULT_ORIGINS.has(object.origin) ? object.origin as FaultOrigin : "plugin",
    code: object.code,
    severity: typeof object.severity === "string" && FAULT_SEVERITIES.has(object.severity) ? object.severity as Severity : "error",
    message: typeof object.message === "string" ? object.message : object.code,
    scope: object.scope !== null && typeof object.scope === "object" && !Array.isArray(object.scope) ? object.scope as Fault["scope"] : {},
    retryable: object.retryable === true,
    ...(params === undefined ? {} : { params }),
    ...(causes === undefined || causes.length === 0 ? {} : { causes }),
  };
  return new TypedOperationFaultError(fault);
}

/** 🛂️ The error of a command the guest refused on its way in: a canonical Fault JSON stays the guest's own refusal, so the shell tells the person its words. */
export function commandIngressFaultError(pluginId: string, display: string): Error {
  const error = typedOperationFaultError(display);
  return error.fault.code === TYPED_OPERATION_UNDECODABLE_FAULT ? new Error(`plugin ${pluginId}: command ingress fault: ${display}`) : error;
}

/** 📣️ Per-instance fan-out of typed-operation faults no awaiting host call received (keyed by the instance id the page's token names, like {@link operationDiagnosticFanouts}) — the shell subscribes and tells the person in their language. */
export const operationFaultFanouts = new Map<number, OperationDiagnosticObservers<SemioFaultError>>();

/** 📣️ Hands a typed-operation fault to the instance's observers; without any it is logged, never dropped silently. Returns whether an observer received it. */
export function publishOperationFault(receiver: number, error: SemioFaultError): boolean {
  const listeners = operationFaultFanouts.get(receiver);
  if (!listeners?.size) { console.error(`${error.fault.code}: ${error.fault.message}`); return false; }
  listeners.publish(error);
  return true;
}

/** 🎬️ Per-instance fan-out of the exact token each operation ended under, on its terminal or fault page, whichever call observed that page. */
export const operationTerminalFanouts = new Map<number, OperationDiagnosticObservers<TypedOperationToken>>();

/** 🏁️ Subscribes to terminal pages only after their exact acknowledgement crosses the actor. */
const acknowledgedImportTerminals = new Map<number, OperationDiagnosticObservers<{ token: TypedOperationToken; lane: "terminal" | "fault" }>>();
export function subscribeAcknowledgedImportTerminalV1(receiver: number, listener: (event: { token: TypedOperationToken; lane: "terminal" | "fault" }) => void): () => void {
  const observers = acknowledgedImportTerminals.get(receiver) ?? new OperationDiagnosticObservers<{ token: TypedOperationToken; lane: "terminal" | "fault" }>(64, error => console.error("plugin.acknowledged-terminal-observer-failed", error));
  acknowledgedImportTerminals.set(receiver, observers);
  const dispose = observers.subscribe(listener);
  return () => { dispose(); if (!observers.size && acknowledgedImportTerminals.get(receiver) === observers) acknowledgedImportTerminals.delete(receiver); };
}
/** 📬️ Publishes only exact terminal or fault tokens whose acknowledgements crossed. */
export function publishAcknowledgedImportTerminalsV1(results: readonly WireTurnResult[], sent: readonly ShardEventEnvelope[]): void {
  if (acknowledgedImportTerminals.size === 0) return;
  for (const result of results) for (const effect of result.effects) {
    const page = typedOperationResult(effect);
    if (!page || (page.lane !== TYPED_OPERATION_LANE_TERMINAL && page.lane !== TYPED_OPERATION_LANE_FAULT)) continue;
    const expected = page.acknowledgement.payload;
    const crossed = sent.some(event => {
      if (event.kind !== "message" || typeof event.payload !== "object" || event.payload === null) return false;
      const payload = event.payload as { source?: { tag?: unknown; val?: unknown }; payload?: unknown };
      return payload.source?.tag === expected.source.tag && payload.source.val === expected.source.val && Array.isArray(payload.payload) && payload.payload.length === expected.payload.length && payload.payload.every((byte, index) => byte === expected.payload[index]);
    });
    if (crossed) acknowledgedImportTerminals.get(page.token.receiver)?.publish({ token: page.token, lane: page.lane === TYPED_OPERATION_LANE_TERMINAL ? "terminal" : "fault" });
  }
}


/** 🏁️ Per-instance sinks that settle the waiter of one operation which ended in a fault: a fault page whose owning host call already returned must still end the input that started the operation, or that input stays pending forever. */
export const operationFaultSettlers = new Map<number, Set<(operation: bigint, error: SemioFaultError) => void>>();

/** 🏁️ Hands an operation's unattributed fault to the instance's settle sinks; returns whether one took it. */
export function settleOperationFault(receiver: number, operation: bigint, error: SemioFaultError): boolean {
  const sinks = operationFaultSettlers.get(receiver);
  if (sinks === undefined || sinks.size === 0) return false;
  let delivered = false;
  const key = `${receiver}/${operation}`;
  const nested = settlingOperationFaults.has(key);
  settlingOperationFaults.add(key);
  try {
    for (const sink of [...sinks]) {
      try { sink(operation, error); delivered = true; }
      catch (failure) { console.error("operation-fault settler failed", failure); }
    }
  } finally { if (!nested) settlingOperationFaults.delete(key); }
  return delivered;
}

/** 🚨️ Shell fault path for a typed-operation fault page no host call may be rejected with. */
function reportTypedOperationFault(code: string, message: string): void {
  console.error(`${code}: ${message}`);
}

/** 🧭️ One host call's typed-operation ownership scope — one queued command turn, one `refreshUi`, one
 * instance-open settle, one extension completion, one document-port exchange. Opened by
 * {@link TypedOperationRouter.open}, closed exactly once by {@link withTypedOperationCall}. */
export type PluginOperationDiagnostic = Readonly<{ token: TypedOperationToken; diagnostic: OwnedOperationDiagnostic }>;

export const operationDiagnosticFanouts = new Map<number, OperationDiagnosticObservers<PluginOperationDiagnostic>>();

export function publishOperationDiagnostic(token: TypedOperationToken, diagnostic: OwnedOperationDiagnostic): void {
  const listeners = operationDiagnosticFanouts.get(token.receiver);
  if (!listeners?.size) { console[diagnostic.severity === "info" ? "info" : diagnostic.severity === "warning" ? "warn" : "error"](diagnostic.code + ": " + diagnostic.message); return; }
  const receipt = { token, diagnostic };
  listeners.publish(receipt);
}

export const TYPED_OPERATION_DIAGNOSTIC = "typed-operation-diagnostic";

export function typedOperationOwnerKey(token: TypedOperationToken): string { return `${token.receiver}/${token.operation}/${token.generation}`; }

type ParkedTypedOperationFault = { readonly call: TypedOperationCall; readonly receiver: number; readonly operation: bigint; readonly message: string; readonly settled: boolean };

/** 🗿️ Fault code of an operation the document overtook: its waiter ends as soon as the page is accepted, whichever call observes it. */
const TYPED_OPERATION_STALE_FAULT = "interactive-job.stale";

export class TypedOperationCall {
  readonly diagnostics: OwnedOperationDiagnostic[] = [];
  diagnosticProgress: { readonly bytes: number; readonly nodes: number } | null = null;
  diagnosticOwnedBytes = 0;
  readonly router: TypedOperationRouter;readonly label: string;readonly adopts: boolean;
  constructor(router: TypedOperationRouter, label: string, adopts: boolean = true) {this.router=router;this.label=label;this.adopts=adopts;}
  observe(token: TypedOperationToken): boolean { return this.router.observe(this, token); }
  fault(token: TypedOperationToken, message: string): boolean { return this.router.fault(this, token, message); }
  accept(effects: readonly WireVariant[]): Promise<void> { return this.router.accept(this, effects); }
  takeDiagnosticEffects(): WireVariant[] { return this.diagnostics.splice(0).map(val => ({ tag: TYPED_OPERATION_DIAGNOSTIC, val })); }
  takeFault(): string | null { return this.router.takeFault(this); }
  handled(effect: WireVariant): boolean { return this.router.handled(effect); }
  close(): void { this.router.close(this); }
}

/** 🎟️ How many started operations {@link startedOperations} remembers before it forgets the oldest. */
export const STARTED_OPERATION_CAPACITY = 256;
const startedOperations = new Set<string>();

/** 🎟️ Remembers that a command already answered with the handle of `operation`: its pages belong to whoever awaits that operation, never to a later command that observes them first. */
export function noteStartedOperationV1(receiver: number, operation: bigint): void {
  startedOperations.add(`${receiver}/${operation}`);
  if (startedOperations.size > STARTED_OPERATION_CAPACITY) startedOperations.delete(startedOperations.values().next().value!);
}

/** 🧭️ Per-instance owner ledger routing typed-operation result pages to the host call that owns their
 * operation. Ownership is read off the wire the Rust host already publishes: `🔌️plugin/🦀️.rs`'s
 * `MountedTypedCommandFullOperation` mounts every operation at `result_sequence: 0` and bumps it per
 * acknowledged page (`acknowledge_result_page`), so the page carrying `sequence === 0` is that
 * operation's first reveal and names the call that dispatched it. A fault page observed inside a
 * foreign call's settle loop is parked for its owner — still acknowledged, since the guest blocks on
 * the ACK — instead of rejecting the observer; a fault whose owner already returned, or whose
 * operation never revealed a first page here, goes to the shell fault path exactly once. */
export class TypedOperationRouter {
  private readonly owners = new Map<string, TypedOperationCall>();
  private readonly downloads = new Map<string, RetainedDownload>();
  private readonly publishedArtifacts = new Set<string>();
  private readonly claimedDownloadOwners = new Map<number, (effect: WireVariant) => void>();
  private closed = false;
  private readonly diagnosticInbox = new OperationDiagnosticInbox(32, token => {
    const original = this.owners.get(typedOperationOwnerKey(token));
    const ownership = new NativeDecodeControl(GUEST_HOST_ANSWER_CEILING_BYTES, event => { if (original) original.diagnosticOwnedBytes = event.ownedBytes; return !this.closed; });
    return { syntax: { maximumBytes: 65536, maximumNodes: 4096, maximumDepth: 8, chunk: 256, cancelled: () => this.closed, progress: value => { if (original) original.diagnosticProgress = value; }, yield: yieldPluginUiContinuation }, ownership };
  });
  private readonly live = new Set<TypedOperationCall>();
  private readonly parked: ParkedTypedOperationFault[] = [];
  private readonly acceptedFaults = new WeakSet<WireVariant>();
  private readonly report: (code: string, message: string) => void;private readonly publishDiagnostic: (token: TypedOperationToken, diagnostic: OwnedOperationDiagnostic) => void;private readonly publishFault: (receiver: number, error: SemioFaultError) => boolean;private readonly settleFault: (receiver: number, operation: bigint, error: SemioFaultError) => boolean;
  constructor(report: (code: string, message: string) => void = reportTypedOperationFault, publishDiagnostic: (token: TypedOperationToken, diagnostic: OwnedOperationDiagnostic) => void = publishOperationDiagnostic, publishFault: (receiver: number, error: SemioFaultError) => boolean = publishOperationFault, settleFault: (receiver: number, operation: bigint, error: SemioFaultError) => boolean = settleOperationFault) {this.report=report;this.publishDiagnostic=publishDiagnostic;this.publishFault=publishFault;this.settleFault=settleFault;}
  open(label: string, adopts = true): TypedOperationCall {
    const call = new TypedOperationCall(this, label, adopts);
    this.live.add(call);
    return call;
  }
  observe(call: TypedOperationCall, token: TypedOperationToken): boolean {
    const key = typedOperationOwnerKey(token), owner = this.owners.get(key);
    if (owner) return owner === call;
    if (token.sequence !== 0 || !call.adopts || !this.live.has(call) || startedOperations.has(`${token.receiver}/${token.operation}`)) return false;
    this.owners.set(key, call);
    return true;
  }
  fault(call: TypedOperationCall, token: TypedOperationToken, message: string): boolean {
    const { operation, sequence } = token;
    if (this.observe(call, token)) return true;
    const owner = this.owners.get(typedOperationOwnerKey(token));
    if (!owner || !this.live.has(owner)) {
      const error = typedOperationFaultError(message);
      const settled = this.settleFault(token.receiver, BigInt(operation), error);
      if (!this.announce(token.receiver, BigInt(operation), error) && !settled) this.report(TYPED_OPERATION_UNATTRIBUTED_FAULT, `${message} (operation ${operation} sequence ${sequence} observed by ${call.label})`);
      return false;
    }
    this.park({ call: owner, receiver: token.receiver, operation, message, settled: false });
    return false;
  }
  private park(entry: ParkedTypedOperationFault): void {
    if (this.parked.length >= TYPED_OPERATION_PARK_CAPACITY) {
      const evicted = this.parked.shift()!;
      this.report(TYPED_OPERATION_PARK_EVICTION_FAULT, `${evicted.message} (operation ${evicted.operation} parked for ${evicted.call.label} evicted at capacity ${TYPED_OPERATION_PARK_CAPACITY})`);
      this.abandon(evicted);
    }
    this.parked.push(entry);
  }
  private abandon(entry: ParkedTypedOperationFault): void {
    const error = typedOperationFaultError(entry.message);
    if (!entry.settled) this.settleFault(entry.receiver, BigInt(entry.operation), error);
    this.announce(entry.receiver, BigInt(entry.operation), error);
  }
  private acceptFault(call: TypedOperationCall, token: TypedOperationToken, effect: WireVariant, payload: Uint8Array): void {
    if (this.acceptedFaults.has(effect)) return;
    const message = new TextDecoder().decode(payload), error = typedOperationFaultError(message);
    const stale = error.fault.code === TYPED_OPERATION_STALE_FAULT, owner = this.owners.get(typedOperationOwnerKey(token));
    if (owner === call && !stale) return;
    this.acceptedFaults.add(effect);
    if (stale && owner && this.live.has(owner)) {
      this.settleFault(token.receiver, BigInt(token.operation), error);
      this.park({ call: owner, receiver: token.receiver, operation: token.operation, message, settled: true });
    } else this.fault(call, token, message);
  }
  handled(effect: WireVariant): boolean { return this.acceptedFaults.has(effect); }
  isLive(call: TypedOperationCall): boolean { return this.live.has(call); }
  async accept(call: TypedOperationCall, effects: readonly WireVariant[]): Promise<void> {
    for (const effect of effects) {
      const page = typedOperationResult(effect);
      if (!page) continue;
      if (page.lane === 9) this.retainDownload(page.token, page.payload);
      if (typedOperationArtifactReceipt(page) !== null) {
        this.publishedArtifacts.add(`${page.token.receiver}/${page.token.operation}`);
        if (this.publishedArtifacts.size > STARTED_OPERATION_CAPACITY) this.publishedArtifacts.delete(this.publishedArtifacts.values().next().value!);
      }
      if (page.lane === TYPED_OPERATION_LANE_FAULT) {
        const key = `${page.token.receiver}/${page.token.operation}`, pending = this.downloads.get(key);
        this.publishedArtifacts.delete(key);
        if (pending?.token.generation === page.token.generation) this.downloads.delete(key);
      }
      this.observe(call, page.token);
      if (page.lane === TYPED_OPERATION_LANE_FAULT) this.acceptFault(call, page.token, effect, page.payload);
      if (page.lane === TYPED_OPERATION_LANE_TERMINAL || page.lane === TYPED_OPERATION_LANE_FAULT) operationTerminalFanouts.get(page.token.receiver)?.publish(page.token);
      const key = typedOperationOwnerKey(page.token), owner = this.owners.get(key);
      const fragment = typedOperationDiagnosticFragment(page);
      if (fragment) {
        const receipt = await this.diagnosticInbox.receive(fragment);
        if (receipt) {
          if (owner && this.live.has(owner)) owner.diagnostics.push(receipt.diagnostic);
          this.publishDiagnostic(receipt.token, receipt.diagnostic);
        }
      } else if (page.lane === TYPED_OPERATION_LANE_TERMINAL) this.diagnosticInbox.finish(page.token);
      else if (page.lane === TYPED_OPERATION_LANE_FAULT) this.diagnosticInbox.cancel(page.token);
    }
  }
  private retainDownload(token: TypedOperationToken, bytes: Uint8Array): void {
    if (this.closed) throw new Error("typed-operation download owner is closed");
    const key = `${token.receiver}/${token.operation}`, next = downloadEffect(token, bytes), prior = this.downloads.get(key);
    if (prior) {
      if (prior.token.generation !== token.generation || prior.token.sequence !== token.sequence || prior.token.attempt !== token.attempt || prior.payload !== next.payload) throw new Error("typed-operation download identity conflict");
      return;
    }
    if (this.downloads.size >= TYPED_OPERATION_DOWNLOAD_CAPACITY) {
      const completed = [...this.downloads].find(([, value]) => value.delivered);
      if (!completed) throw new Error("typed-operation download custody is full");
      this.downloads.delete(completed[0]);
    }
    const retained = { token: { ...token }, ...next, delivered: false };
    this.downloads.set(key, retained);
    this.publishClaimedDownload(retained);
  }
  private publishClaimedDownload(entry: RetainedDownload): void {
    if (!entry.claimed || entry.delivered) return;
    const owner = this.claimedDownloadOwners.get(entry.token.receiver);
    if (!owner) return;
    entry.delivered = true;
    try { owner(entry.effect); }
    catch (error) { this.report("interactive-job.claimed-download-observer", String(error)); }
  }
  subscribeClaimedDownload(receiver: number, owner: (effect: WireVariant) => void): () => void {
    if (this.closed || this.claimedDownloadOwners.has(receiver) || this.claimedDownloadOwners.size >= TYPED_OPERATION_DOWNLOAD_CAPACITY) throw new Error("typed-operation download owner is unavailable");
    this.claimedDownloadOwners.set(receiver, owner);
    for (const entry of this.downloads.values()) {
      if (entry.token.receiver === receiver) this.publishClaimedDownload(entry);
    }
    return () => { if (this.claimedDownloadOwners.get(receiver) === owner) this.claimedDownloadOwners.delete(receiver); };
  }
  /** 🧾️ Consumed by the same actor's successful native operation-completed frame. */
  takeArtifactPublication(receiver: number, operation: bigint): boolean {
    return this.publishedArtifacts.delete(`${receiver}/${operation}`);
  }
  takeDownload(receiver: number, operation: bigint): WireVariant | undefined {
    const entry = this.downloads.get(receiver + "/" + operation);
    if (!entry || entry.delivered || entry.claimed) return undefined;
    entry.delivered = true;
    return entry.effect;
  }
  private announce(receiver: number, operation: bigint, error: SemioFaultError): boolean {
    if (quietOperationFaults.delete(`${receiver}/${operation}`)) {
      console.debug(`[os-shell] a host operation was refused: ${error.fault.code}: ${error.fault.message}`);
      return true;
    }
    return this.publishFault(receiver, error);
  }
  takeFault(call: TypedOperationCall): string | null {
    const index = this.parked.findIndex((entry) => entry.call === call);
    return index === -1 ? null : this.parked.splice(index, 1)[0]!.message;
  }
  closeAll(): void { this.closed = true; this.claimedDownloadOwners.clear(); this.downloads.clear(); this.publishedArtifacts.clear(); this.diagnosticInbox.cancelAll(); for (const call of this.live) this.close(call); }
  close(call: TypedOperationCall): void {
    this.live.delete(call);
    for (const [key, owner] of [...this.owners]) if (owner === call) this.owners.delete(key);
    for (const diagnostic of call.diagnostics.splice(0)) this.report(TYPED_OPERATION_UNATTRIBUTED_FAULT, `${diagnostic.code}: ${diagnostic.message} (diagnostic outlived ${call.label})`);
    for (let index = this.parked.length - 1; index >= 0; index -= 1) {
      if (this.parked[index]!.call !== call) continue;
      const dropped = this.parked.splice(index, 1)[0]!;
      this.report(TYPED_OPERATION_UNATTRIBUTED_FAULT, `${dropped.message} (operation ${dropped.operation} outlived ${call.label})`);
      this.abandon(dropped);
    }
  }
}

/** 🧭️ One {@link TypedOperationRouter} per live plugin instance, keyed by its actor id (1:1 with the
 * instance, the same keying {@link retainedWindowByActor} uses) and dropped by
 * {@link teardownPluginActor}. */
export const typedOperationRoutersByActor = new Map<string, TypedOperationRouter>();

export function typedOperationRouterForActor(actorId: string): TypedOperationRouter {
  let router = typedOperationRoutersByActor.get(actorId);
  if (!router) {
    router = new TypedOperationRouter();
    typedOperationRoutersByActor.set(actorId, router);
  }
  return router;
}

/** 🧭️ Runs one host call under `actorId`'s typed-operation ownership scope: the call rejects with the
 * fault page parked for this exact call and never with a foreign operation's. `adopts: false` marks a call that dispatches no
 * operation (a window refresh): it never becomes the owner of an operation whose first page it happens to observe, so a refusal
 * of an action that settles while a refresh drains reaches the shell's localized notice instead of failing that refresh
 * (round 4 of ticket 26/11/22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END: `tree window refresh failed SemioFaultError: pdf page 99 does not exist`). */
export async function withTypedOperationCall<T>(actorId: string, label: string, body: (call: TypedOperationCall) => Promise<T>, adopts = true): Promise<T> {
  const router = typedOperationRouterForActor(actorId);
  const call = router.open(`${actorId}:${label}`, adopts);
  try {
    const value = await body(call);
    if (!router.isLive(call)) throw Error(`typed-operation owner cancelled: ${call.label}`);
    const fault = call.takeFault();
    if (fault !== null) throw typedOperationFaultError(fault);
    return value;
  } finally {
    call.close();
  }
}

export function consumeTypedOperationEffects(effects: readonly WireVariant[], call?: TypedOperationCall): WireVariant[] {
  const consumed: WireVariant[] = call?.takeDiagnosticEffects() ?? [];
  let terminal = false;
  let terminalOutput: unknown = undefined;
  let ownedFault: TypedOperationFaultError | undefined;
  for (const effect of effects) {
    if (effect.tag === TYPED_OPERATION_PENDING_OUTPUT) {
      if (terminalOutput !== undefined) throw new Error("typed-operation emitted more than one directory projection receipt");
      terminalOutput = effect.val;
      continue;
    }
    if (effect.tag === TYPED_OPERATION_TERMINAL_SEEN) {
      terminal = true;
      continue;
    }
    if (effect.tag === "publish-event" && (effect.val as { readonly topic?: unknown } | null)?.topic === DIRECTORY_PROJECTION_RECEIPT_SCHEMA) {
      if (terminalOutput !== undefined) throw new Error("typed-operation emitted more than one directory projection receipt");
      terminalOutput = decodeWirePack((effect.val as { readonly payload?: unknown }).payload, "typed-operation.terminal-output");
      consumed.push(effect);
      continue;
    }
    const page = typedOperationResult(effect);
    if (!page) {
      consumed.push(effect);
      continue;
    }
    if (page.lane === TYPED_OPERATION_LANE_FAULT) {
      if (call?.handled(effect)) continue;
      const message = new TextDecoder().decode(page.payload);
      if (!call) throw typedOperationFaultError(message);
      if (call.fault(page.token, message)) ownedFault ??= typedOperationFaultError(message);
      continue;
    }
    call?.observe(page.token);
    if (page.lane === TYPED_OPERATION_LANE_TERMINAL) {
      terminal = true;
      continue;
    }
    if (page.lane === 7) {
      const event: unknown = JSON.parse(new TextDecoder().decode(page.payload));
      if (event && typeof event === "object" && !Array.isArray(event) && (event as { readonly kind?: unknown }).kind === DIRECTORY_PROJECTION_RECEIPT_SCHEMA) {
        if (terminalOutput !== undefined) throw new Error("typed-operation emitted more than one directory projection receipt");
        terminalOutput = (event as { readonly payload?: unknown }).payload;
      }
      continue;
    }
    if (page.lane !== 9) continue;
    if (!call) {
      const download = downloadEffect(page.token, page.payload);
      if (download.claimed) throw new Error("claimed download requires its original actor owner");
      consumed.push(download.effect);
    }
  }
  if (ownedFault) throw ownedFault;
  if (terminalOutput !== undefined) {
    consumed.push({ tag: terminal ? TYPED_OPERATION_TERMINAL_OUTPUT : TYPED_OPERATION_PENDING_OUTPUT, val: terminalOutput });
  } else if (terminal) {
    consumed.push({ tag: TYPED_OPERATION_TERMINAL_SEEN, val: null });
  }
  return consumed;
}
//#endregion 📬️TypedOperationResult
//#endregion 🔖️ActorAdapter
//#endregion 🔖️plugin-runtime
