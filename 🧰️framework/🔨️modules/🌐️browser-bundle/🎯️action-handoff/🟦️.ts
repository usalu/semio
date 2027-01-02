/** 🎯️ Strict private Shell-to-browser-actor action handoff. */
import { APP_CHANNEL_VERSION } from "../../🧾️app-channel/🔢️request-sequence/🟦️.ts";
import { admitSegmentedDownloadOperationId, SEGMENTED_DOWNLOAD_CONTRACT } from "../../🎭️actor/📮️shard-client/📤️segmented-download/🟦️.ts";
import { decodeRetainedByteRangePlan } from "../🔍️document-query/retained-byte-range-plan.ts";
import { decodePackValue } from "../../🎁️packs/🟦️.ts";
import { parseSignedOriginalMediaInput, parseSignedOriginalMediaLoan, parseSignedOriginalMediaReceipt, type SignedOriginalMediaInput, type SignedOriginalMediaLoan, type SignedOriginalMediaReceipt } from "./original-media.ts";
export { parseSignedOriginalMediaInput, parseSignedOriginalMediaLoan, parseSignedOriginalMediaReceipt } from "./original-media.ts";
import { parseBrowserActorNaturalSourceReceiptV1, parseBrowserActorNaturalSourceStepV1, type BrowserActorNaturalSourceReceiptV1, type BrowserActorNaturalSourceStepV1 } from "./natural-source.ts";
export { createNaturalSourceReceiptsV1, BROWSER_ACTOR_NATURAL_SOURCE_PAGE_BYTES, BROWSER_ACTOR_NATURAL_SOURCE_PAGES, parseBrowserActorNaturalSourceReceiptV1, parseBrowserActorNaturalSourceStepV1 } from "./natural-source.ts";
export type { NaturalSourceReceiptsV1, BrowserActorNaturalSourcePageV1, BrowserActorNaturalSourceReceiptV1, BrowserActorNaturalSourceStepV1 } from "./natural-source.ts";
export type { SignedOriginalMediaInput, SignedOriginalMediaLoan, SignedOriginalMediaReceipt, SignedOriginalMediaFrame } from "./original-media.ts";

export const BROWSER_ACTOR_ACTION_PACK_MAXIMUM_BYTES = 256 * 1024;
export const BROWSER_ACTOR_CLIPBOARD_TEXT_MAXIMUM_BYTES = 1024 * 1024;
/** 📦️ The fragment text, label, four identities, optional byte list (one tag plus f64 per byte), and bounded Pack framing. */
export const BROWSER_ACTOR_CLIPBOARD_EFFECT_MAXIMUM_BYTES = BROWSER_ACTOR_CLIPBOARD_TEXT_MAXIMUM_BYTES + BROWSER_ACTOR_ACTION_PACK_MAXIMUM_BYTES * 9 + BROWSER_ACTOR_ACTION_PACK_MAXIMUM_BYTES + 4 * 256 + 16 * 1024;
export const BROWSER_ACTOR_ACTION_MUTATION_MAXIMUM = 4_096;
export const BROWSER_ACTOR_ACTION_HOST_EFFECT_MAXIMUM = 1;
export const BROWSER_ACTOR_ACTION_HISTORY_PATCH_MAXIMUM = 8;
export const BROWSER_ACTOR_OPERATION_COMPLETIONS_MAXIMUM = 4096;
export const BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION = APP_CHANNEL_VERSION;

export type BrowserActorActionScopeV1 = { readonly spaceId: string; readonly documentId: string };

export type BrowserActorActionOwnerV1 = {
  readonly scope: BrowserActorActionScopeV1;
  readonly verifiedSurfaceId: string;
  readonly appChannelVersion: typeof BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION;
  readonly activationGeneration: string;
  readonly instanceId: number;
  readonly surfaceRevision: number;
  readonly actionSequence: number;
};

export type BrowserActorMountedDownloadActionV1 = "read" | "acknowledge" | "close" | "cancel";
export type BrowserActorMountedDownloadRequestV1 = Readonly<{
  operationId: string; generation: string; offset: string; action: BrowserActorMountedDownloadActionV1; length: number;
}>;
export type BrowserActorMountedDownloadReceiptV1 = BrowserActorMountedDownloadRequestV1 & Readonly<{
  chunk: Readonly<{offset: string; bytes: readonly number[] | null; outputClosed: boolean}> | null;
  acknowledged: boolean;
  sourceClosed: boolean;
}>;

export type BrowserActorActionPayloadV1 =
  | { readonly kind: "ui-intent"; readonly bytes: readonly number[] }
  | { readonly kind: "app-command"; readonly bytes: readonly number[] }
  | { readonly kind: "segmented-download"; readonly operationId: string }
  | ({ readonly kind: "mounted-download" } & BrowserActorMountedDownloadRequestV1)
  | SignedOriginalMediaInput
  | BrowserActorNaturalSourceStepV1;

export type BrowserActorActionRequestV1 = BrowserActorActionOwnerV1 & {
  readonly kind: "browser-actor-action";
  readonly payload: BrowserActorActionPayloadV1;
  readonly commitWitness?: Readonly<{version:1}>;
  readonly windowSelectionReceipt?: Readonly<{version:1}>;
  readonly operationCompletion?: true;
  readonly publicationReceipt?: true;
};

/** 🧾️ Renderer publication outcome for exactly one actor action owner. */
export type BrowserActorPublicationReceiptV1 = BrowserActorActionOwnerV1 & Readonly<{ kind: "browser-actor-publication-receipt"; status: "applied" | "unavailable" }>;

/** 🪪️ The original guest operation admitted for one authenticated action. */
export type BrowserActorOperationStartV1 = Readonly<{ operationId: string; generation: string }>;

export type BrowserActorOperationCompletionV1 = BrowserActorActionOwnerV1 & Readonly<{
  kind: "browser-actor-operation-completion";
  started: BrowserActorOperationStartV1;
  artifactPublished?: true;
  fault?: string;
}>;

export type BrowserActorClaimedDownloadOfferV1 = BrowserActorActionOwnerV1 & Readonly<{
  kind: "browser-actor-claimed-download-offer";
  started: BrowserActorOperationStartV1;
  filename: string;
  mimeType: string;
} & ({ maximumBytes: number; retainedByteRangePlan?: never } | { maximumBytes?: never; retainedByteRangePlan: string })>;

/** 🧾️ Exact native operation terminal captured inside the actor-owned action turn. */
export type BrowserActorActionCommitReceiptV1 = Readonly<{ operation: string; revision: string }>;

export type BrowserActorPickerCustodyV1 = Readonly<{
  effectIndex: number;
  issued: SignedOriginalMediaLoan;
  origin: Readonly<{ activationGeneration: string; actionSequence: number; instanceId: number; documentId: string; surfaceId: string; appId: string; windowKindId: string; windowId: string; actionId: string }>;
}>;

export type BrowserActorActionResultV1 = BrowserActorActionOwnerV1 & {
  readonly kind: "browser-actor-action-result";
  readonly outcome: "guest-applied" | "rejected";
  readonly mutationCount: number;
  readonly commit: BrowserActorActionCommitReceiptV1 | null;
  readonly started?: BrowserActorOperationStartV1;
  readonly hostEffects: readonly (readonly number[])[];
  readonly historyPatches: readonly (readonly number[])[];
  readonly pickerCustody?: readonly BrowserActorPickerCustodyV1[];
  readonly downloadChunk?: { readonly operationId: string; readonly bytes: readonly number[] | null };
  readonly originalMediaReceipt?: SignedOriginalMediaReceipt;
  readonly naturalSourceReceipt?: BrowserActorNaturalSourceReceiptV1;
  readonly windowSelectionReceipt?: readonly number[];
  readonly mountedDownloadReceipt?: BrowserActorMountedDownloadReceiptV1;
  readonly reason?: string;
};

function object(value: unknown, path: string, required: readonly string[], optional: readonly string[] = []): Readonly<Record<string, unknown>> {
  if (value === null || typeof value !== "object" || Array.isArray(value) || Object.getPrototypeOf(value) !== Object.prototype) throw new Error(`${path}: expected an object`);
  const record = value as Readonly<Record<string, unknown>>;
  const allowed = new Set([...required, ...optional]);
  if (Object.keys(record).some((key) => !allowed.has(key)) || required.some((key) => !(key in record))) throw new Error(`${path}: invalid exact fields`);
  return record;
}

/** 🧺️ `prefix`, then `detail` with control characters and runs of blanks folded to one space, cut on a character boundary to
 * the result's 256-byte text rule — so a rejected result always parses and the human reads WHY. */
function foldedRefusalReason(prefix: string, detail: string | null): string {
  const folded = (detail ?? "").replace(/[\u0000-\u001f\u007f]/gu, " ").split(/\s+/u).filter(Boolean).join(" ");
  let reason = folded.length === 0 ? prefix : `${prefix}: ${folded}`;
  const encoder = new TextEncoder();
  while (encoder.encode(reason).length > 256) reason = Array.from(reason).slice(0, -1).join("");
  return reason.trimEnd();
}

/** 🚫️ The rejected-result reason of a guest refusal: `action-guest-refused`, then the guest's own fault as the shell displays
 * it (`code: message`), folded and cut by {@link foldedRefusalReason} (the fault used to be dropped).
 * Rows: `🧫️fixtures/🔣️.json` `guestRefusals`. */
export function browserActorGuestRefusalReasonV1(detail: string | null): string {
  return foldedRefusalReason("action-guest-refused", detail);
}

/** 🚧️ The rejected-result reason of an action the document actor refused BEFORE it invoked the guest (owner, canonical form or
 * UI-quiescence admission): `action-refused`, then the admission fault, folded and cut by {@link foldedRefusalReason} (a
 * bare `action-refused` hid which admission rule refused every 3d.puzzle input on the p33 hub sweep).
 * Rows: `🧫️fixtures/🔣️.json` `admissionRefusals`. */
export function browserActorAdmissionRefusalReasonV1(detail: string | null): string {
  return foldedRefusalReason("action-refused", detail);
}

function text(value: unknown, path: string): string {
  if (typeof value !== "string" || value.length === 0 || new TextEncoder().encode(value).length > 256 || /[\u0000-\u001f\u007f]/u.test(value)) throw new Error(`${path}: invalid text`);
  return value;
}

function natural(value: unknown, path: string, minimum: number, maximum = Number.MAX_SAFE_INTEGER): number {
  if (typeof value !== "number" || !Number.isSafeInteger(value) || value < minimum || value > maximum) throw new Error(`${path}: invalid natural`);
  return value;
}

function generation(value: unknown): string {
  if (typeof value !== "string" || !/^[1-9][0-9]{0,19}$/u.test(value) || BigInt(value) > 0xffffffffffffffffn) throw new Error("browserActorAction.activationGeneration: invalid");
  return value;
}

function decimalU64(value: unknown, path: string): string {
  if (typeof value !== "string" || !/^(0|[1-9][0-9]{0,19})$/u.test(value) || BigInt(value) > 0xffffffffffffffffn) throw new Error(`${path}: invalid decimal u64`);
  return value;
}

/** 🧾️ Admits the bounded exact operation identity from a guest receipt. */
export function parseBrowserActorOperationStartV1(value: unknown): BrowserActorOperationStartV1 {
  const row = object(value, "browserActorOperationStart", ["operationId", "generation"]);
  return { operationId: decimalU64(row.operationId, "browserActorOperationStart.operationId"), generation: decimalU64(row.generation, "browserActorOperationStart.generation") };
}

function commitReceipt(value: unknown): BrowserActorActionCommitReceiptV1 | null {
  if (value === null) return null;
  const record = object(value, "browserActorActionResult.commit", ["operation", "revision"]);
  return { operation: decimalU64(record.operation, "browserActorActionResult.commit.operation"), revision: decimalU64(record.revision, "browserActorActionResult.commit.revision") };
}

function appChannelVersion(value: unknown): typeof BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION {
  if (value !== BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION) throw new Error("browserActorAction.appChannelVersion: unsupported");
  return BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION;
}

function scope(value: unknown): BrowserActorActionScopeV1 {
  const record = object(value, "browserActorAction.scope", ["documentId", "spaceId"]);
  return { spaceId: text(record.spaceId, "browserActorAction.scope.spaceId"), documentId: text(record.documentId, "browserActorAction.scope.documentId") };
}

function bytes(value: unknown, path: string, maximum = BROWSER_ACTOR_ACTION_PACK_MAXIMUM_BYTES): readonly number[] {
  if (!Array.isArray(value) || value.length === 0 || value.length > maximum) throw new Error(`${path}: invalid bounded bytes`);
  const copied = [...value];
  if (copied.some((byte) => typeof byte !== "number" || !Number.isInteger(byte) || byte < 0 || byte > 255)) throw new Error(`${path}: invalid bounded bytes`);
  return copied;
}

function downloadOperationId(value: unknown, path: string): string {
  const decimal = decimalU64(value, path);
  admitSegmentedDownloadOperationId(BigInt(decimal));
  return decimal;
}

function mountedDownloadIdentity(record: Readonly<Record<string, unknown>>): BrowserActorMountedDownloadRequestV1 {
  const { action } = record;
  if (action !== "read" && action !== "acknowledge" && action !== "close" && action !== "cancel") throw new Error("mounted-download: invalid action");
  return {
    action,
    operationId: downloadOperationId(record.operationId, "mounted-download.operationId"),
    generation: decimalU64(record.generation, "mounted-download.generation"),
    offset: decimalU64(record.offset, "mounted-download.offset"),
    length: action === "acknowledge" ? natural(record.length, "mounted-download.length", 1, 4096) : natural(record.length, "mounted-download.length", 0, 0),
  };
}

/** 📤️ Admits the exact native reply shape before the worker hands it to the browser. */
export function parseBrowserActorMountedDownloadReceiptV1(value: unknown): BrowserActorMountedDownloadReceiptV1 {
  const record = object(value, "mounted-download receipt", ["operationId", "generation", "offset", "action", "length", "chunk", "acknowledged", "sourceClosed"]);
  const source = mountedDownloadIdentity(record);
  const { acknowledged, sourceClosed } = record;
  if (typeof acknowledged !== "boolean" || typeof sourceClosed !== "boolean" || (acknowledged && source.action !== "acknowledge") || (sourceClosed && source.action !== "close" && source.action !== "cancel")) throw new Error("mounted-download: invalid settlement");
  if (record.chunk === null) return { ...source, acknowledged, sourceClosed, chunk: null };
  if (source.action !== "read") throw new Error("mounted-download: foreign page");
  const page = object(record.chunk, "mounted-download page", ["offset", "bytes", "outputClosed"]);
  const offset = decimalU64(page.offset, "mounted-download page offset");
  const copy = page.bytes === null ? null : bytes(page.bytes, "mounted-download page bytes", 4096);
  if (offset !== source.offset || typeof page.outputClosed !== "boolean" || (copy === null ? !page.outputClosed : copy.length === 0)) throw new Error("mounted-download: invalid page");
  return { ...source, acknowledged, sourceClosed, chunk: { offset, bytes: copy, outputClosed: page.outputClosed } };
}

function payload(value: unknown, documentId:string): BrowserActorActionPayloadV1 {
  if (value !== null && typeof value === "object" && "kind" in value && value.kind === "original-media") return parseSignedOriginalMediaInput(value,documentId);
  if (value !== null && typeof value === "object" && "kind" in value && value.kind === "natural-source") return parseBrowserActorNaturalSourceStepV1(value);
  if (value !== null && typeof value === "object" && "kind" in value && value.kind === "mounted-download") {
    const record = object(value, "mounted-download", ["kind", "operationId", "generation", "offset", "action", "length"]);
    return { kind: "mounted-download", ...mountedDownloadIdentity(record) };
  }
  if (value !== null && typeof value === "object" && "kind" in value && value.kind === "segmented-download") {
    const record = object(value, "browserActorAction.payload", ["kind", "operationId"]);
    return { kind: "segmented-download", operationId: downloadOperationId(record.operationId, "browserActorAction.payload.operationId") };
  }
  const record = object(value, "browserActorAction.payload", ["bytes", "kind"]);
  if (record.kind !== "ui-intent" && record.kind !== "app-command") throw new Error("browserActorAction.payload.kind: invalid");
  return { kind: record.kind, bytes: bytes(record.bytes, "browserActorAction.payload.bytes") };
}

/** 📦️ Copies a bounded publication batch before it crosses a lifetime boundary. */
export function parseBrowserActorHostEffectBytesV1(value: unknown): readonly (readonly number[])[] {
  if (!Array.isArray(value) || value.length > BROWSER_ACTOR_ACTION_HOST_EFFECT_MAXIMUM) throw new Error("browserActorActionResult.hostEffects: invalid bounded batch");
  let size = 0;
  return value.map((item) => {
    const copy = bytes(item, "browserActorActionResult.hostEffects", BROWSER_ACTOR_CLIPBOARD_EFFECT_MAXIMUM_BYTES);
    size += copy.length;
    if (size > BROWSER_ACTOR_ACTION_PACK_MAXIMUM_BYTES) {
      const decoded = decodePackValue(Uint8Array.from(copy));
      if (value.length !== 1 || size > BROWSER_ACTOR_CLIPBOARD_EFFECT_MAXIMUM_BYTES || decoded === null || typeof decoded !== "object" || Array.isArray(decoded) || Object.keys(decoded).length !== 1 || !Object.hasOwn(decoded, "clipboardWrite")) {
        throw new Error("browserActorActionResult.hostEffects: invalid bounded bytes");
      }
    }
    return copy;
  });
}

/** 🕰️ Copies the bounded batch of pack-encoded `HistoryPatch`es the guest published for one action; the Shell applies
 * them to its History projection exactly as the plugin-runtime lane applies an `Invocation.history_patch`. */
export function parseBrowserActorHistoryPatchBytesV1(value: unknown): readonly (readonly number[])[] {
  if (!Array.isArray(value) || value.length > BROWSER_ACTOR_ACTION_HISTORY_PATCH_MAXIMUM) throw new Error("browserActorActionResult.historyPatches: invalid bounded batch");
  let size = 0;
  return value.map((item) => {
    const copy = bytes(item, "browserActorActionResult.historyPatches");
    size += copy.length;
    if (size > BROWSER_ACTOR_ACTION_PACK_MAXIMUM_BYTES) throw new Error("browserActorActionResult.historyPatches: invalid bounded bytes");
    return copy;
  });
}

function owner(record: Readonly<Record<string, unknown>>): BrowserActorActionOwnerV1 {
  return {
    scope: scope(record.scope),
    verifiedSurfaceId: text(record.verifiedSurfaceId, "browserActorAction.verifiedSurfaceId"),
    appChannelVersion: appChannelVersion(record.appChannelVersion),
    activationGeneration: generation(record.activationGeneration),
    instanceId: natural(record.instanceId, "browserActorAction.instanceId", 0, 0xffffffff),
    surfaceRevision: natural(record.surfaceRevision, "browserActorAction.surfaceRevision", 1),
    actionSequence: natural(record.actionSequence, "browserActorAction.actionSequence", 1),
  };
}

/** 📬️ Decodes one asynchronous download offer for an already admitted action. */
export function parseBrowserActorClaimedDownloadOfferV1(value: unknown): BrowserActorClaimedDownloadOfferV1 {
  const row = object(value, "browserActorClaimedDownloadOffer", ["kind", "scope", "verifiedSurfaceId", "appChannelVersion", "activationGeneration", "instanceId", "surfaceRevision", "actionSequence", "started", "filename", "mimeType"], ["maximumBytes", "retainedByteRangePlan"]);
  if (row.kind !== "browser-actor-claimed-download-offer") throw new Error("browserActorClaimedDownloadOffer.kind: invalid");
  const started = parseBrowserActorOperationStartV1(row.started);
  const { filename, mimeType, retainedByteRangePlan } = row;
  if (typeof filename !== "string" || filename.length === 0 || typeof mimeType !== "string" || mimeType.length === 0 || new TextEncoder().encode(filename + mimeType).length > 65536) throw new Error("browserActorClaimedDownloadOffer: invalid descriptor");
  const offer = { kind: row.kind, ...owner(row), started, filename, mimeType } as const;
  if ("retainedByteRangePlan" in row) {
    if ("maximumBytes" in row || typeof retainedByteRangePlan !== "string" || started.operationId === "0") throw Error("browserActorClaimedDownloadOffer: invalid retained descriptor");
    decodeRetainedByteRangePlan(retainedByteRangePlan);
    return { ...offer, retainedByteRangePlan };
  }
  downloadOperationId(started.operationId, "browserActorClaimedDownloadOffer.started.operationId");
  return { ...offer, maximumBytes: natural(row.maximumBytes, "browserActorClaimedDownloadOffer.maximumBytes", 1, 65536) };
}

/** 🏁️ Decodes the terminal observation for an authenticated action and operation. */
export function parseBrowserActorOperationCompletionV1(value: unknown): BrowserActorOperationCompletionV1 {
  const row = object(value, "browserActorOperationCompletion", ["kind", "scope", "verifiedSurfaceId", "appChannelVersion", "activationGeneration", "instanceId", "surfaceRevision", "actionSequence", "started"], ["fault", "artifactPublished"]);
  if (row.kind !== "browser-actor-operation-completion") throw new Error("browserActorOperationCompletion.kind: invalid");
  if (row.fault !== undefined && (typeof row.fault !== "string" || [...row.fault].length > 4096)) throw new Error("browserActorOperationCompletion.fault: invalid");
  if (row.artifactPublished !== undefined && row.artifactPublished !== true) throw new Error("browserActorOperationCompletion.artifactPublished: invalid");
  const started = parseBrowserActorOperationStartV1(row.started);
  downloadOperationId(started.operationId, "browserActorOperationCompletion.started.operationId");
  return { kind: row.kind, ...owner(row), started, ...(row.artifactPublished === true ? { artifactPublished: true } : {}), ...(row.fault === undefined ? {} : { fault: row.fault as string }) };
}

/** 🧾️ Decodes an exact renderer publication outcome without granting actor authority. */
export function parseBrowserActorPublicationReceiptV1(value: unknown): BrowserActorPublicationReceiptV1 {
  const row = object(value, "browserActorPublicationReceipt", ["kind", "scope", "verifiedSurfaceId", "appChannelVersion", "activationGeneration", "instanceId", "surfaceRevision", "actionSequence", "status"]);
  if (row.kind !== "browser-actor-publication-receipt" || (row.status !== "applied" && row.status !== "unavailable")) throw new Error("browserActorPublicationReceipt: invalid");
  return { kind: row.kind, ...owner(row), status: row.status };
}

/** 📥️ Decodes one exact, bounded action request without accepting actor or document authority bytes. */
export function parseBrowserActorActionRequestV1(value: unknown): BrowserActorActionRequestV1 {
  const record = object(value, "browserActorAction", ["actionSequence", "activationGeneration", "appChannelVersion", "instanceId", "kind", "payload", "scope", "surfaceRevision", "verifiedSurfaceId"], ["commitWitness", "windowSelectionReceipt", "operationCompletion", "publicationReceipt"]);
  if (record.kind !== "browser-actor-action") throw new Error("browserActorAction.kind: invalid");
  const actionOwner=owner(record);
  const body=payload(record.payload,actionOwner.scope.documentId);
  if(record.commitWitness!==undefined){const witness=object(record.commitWitness,"browserActorAction.commitWitness",["version"]);if(witness.version!==1||body.kind!=="app-command")throw new Error("browserActorAction.commitWitness: invalid");}
  if(record.windowSelectionReceipt!==undefined){const receipt=object(record.windowSelectionReceipt,"browserActorAction.windowSelectionReceipt",["version"]);if(receipt.version!==1||(body.kind!=="ui-intent"&&body.kind!=="app-command"))throw new Error("browserActorAction.windowSelectionReceipt: invalid");}
  if (record.operationCompletion !== undefined && record.operationCompletion !== true) throw new Error("browserActorAction.operationCompletion: invalid");
  if (record.publicationReceipt !== undefined && record.publicationReceipt !== true) throw new Error("browserActorAction.publicationReceipt: invalid");
  return { kind: "browser-actor-action", ...actionOwner, payload: body, ...record.commitWitness===undefined?{}:{commitWitness:{version:1}}, ...record.windowSelectionReceipt===undefined?{}:{windowSelectionReceipt:{version:1}}, ...(record.operationCompletion === true ? {operationCompletion:true} : {}), ...(record.publicationReceipt === true ? {publicationReceipt:true} : {}) };

}

/** 🔁️ Allows the browser to repeat one exact Picker Complete without starting another actor turn. */
export function isReplayableOriginalMediaCompleteV1(request: BrowserActorActionRequestV1): boolean {
  return request.payload.kind === "original-media" && request.payload.frame.phase === "complete" &&
    request.commitWitness === undefined && request.windowSelectionReceipt === undefined &&
    request.operationCompletion === undefined && request.publicationReceipt === undefined;
}

/** 📤️ Decodes the worker's exact action disposition; mutation bodies remain on the ordinary Commands lane. */
export function parseBrowserActorActionResultV1(value: unknown): BrowserActorActionResultV1 {
  const source = object(value, "browserActorActionResult", ["actionSequence", "activationGeneration", "appChannelVersion", "commit", "historyPatches", "hostEffects", "instanceId", "kind", "mutationCount", "outcome", "scope", "surfaceRevision", "verifiedSurfaceId"], ["reason", "downloadChunk", "started", "originalMediaReceipt", "mountedDownloadReceipt", "windowSelectionReceipt", "naturalSourceReceipt", "pickerCustody"]);
  if (source.kind !== "browser-actor-action-result" || (source.outcome !== "guest-applied" && source.outcome !== "rejected")) throw new Error("browserActorActionResult.outcome: invalid");
  if ((source.outcome === "rejected") !== (source.reason !== undefined)) throw new Error("browserActorActionResult.reason: invalid pairing");
  const commit = commitReceipt(source.commit);
  const started = source.started === undefined ? undefined : parseBrowserActorOperationStartV1(source.started);
  if (source.outcome === "rejected" && started !== undefined) throw new Error("browserActorActionResult.started: rejected publication");
  if (source.outcome === "rejected" && commit !== null) throw new Error("browserActorActionResult.commit: rejected publication");
  const hostEffects = parseBrowserActorHostEffectBytesV1(source.hostEffects);
  if (source.outcome === "rejected" && hostEffects.length !== 0) throw new Error("browserActorActionResult.hostEffects: rejected publication");
  const actionOwner = owner(source);
  let pickerCustody: BrowserActorPickerCustodyV1[] | undefined;
  if (source.pickerCustody !== undefined) {
    if (!Array.isArray(source.pickerCustody) || source.pickerCustody.length !== 1 || source.outcome !== "guest-applied") throw new Error("browserActorActionResult.pickerCustody: invalid");
    const entry = object(source.pickerCustody[0], "pickerCustody", ["effectIndex", "issued", "origin"]);
    const effectIndex = natural(entry.effectIndex, "pickerCustody.effectIndex", 0, hostEffects.length - 1);
    const raw = object(entry.origin, "pickerCustody.origin", ["activationGeneration", "actionSequence", "instanceId", "documentId", "surfaceId", "appId", "windowKindId", "windowId", "actionId"]);
    const origin = { activationGeneration: generation(raw.activationGeneration), actionSequence: natural(raw.actionSequence, "pickerCustody.actionSequence", 1, actionOwner.actionSequence), instanceId: natural(raw.instanceId, "pickerCustody.instanceId", 0), documentId: text(raw.documentId, "pickerCustody.documentId"), surfaceId: text(raw.surfaceId, "pickerCustody.surfaceId"), appId: text(raw.appId, "pickerCustody.appId"), windowKindId: text(raw.windowKindId, "pickerCustody.windowKindId"), windowId: text(raw.windowId, "pickerCustody.windowId"), actionId: text(raw.actionId, "pickerCustody.actionId") };
    const issued = parseSignedOriginalMediaLoan(entry.issued, actionOwner.scope.documentId);
    if (origin.activationGeneration !== actionOwner.activationGeneration || origin.instanceId !== actionOwner.instanceId || origin.instanceId !== issued.loan.instanceId || origin.documentId !== actionOwner.scope.documentId || origin.surfaceId !== actionOwner.verifiedSurfaceId) throw new Error("browserActorActionResult.pickerCustody: foreign owner");
    pickerCustody = [{ effectIndex, issued, origin }];
  }
  const historyPatches = parseBrowserActorHistoryPatchBytesV1(source.historyPatches);
  if (source.outcome === "rejected" && historyPatches.length !== 0) throw new Error("browserActorActionResult.historyPatches: rejected publication");
  const mutationCount = natural(source.mutationCount, "browserActorActionResult.mutationCount", 0, BROWSER_ACTOR_ACTION_MUTATION_MAXIMUM);
  const originalMediaReceipt=source.originalMediaReceipt===undefined?undefined:parseSignedOriginalMediaReceipt(source.originalMediaReceipt);
  if (originalMediaReceipt !== undefined && (source.outcome !== "guest-applied" ||
      (originalMediaReceipt.preview !== undefined && (mutationCount !== 0 || commit !== null)))) {
    throw new Error("browserActorActionResult.originalMediaReceipt: rejected publication");
  }
  const mountedDownloadReceipt = source.mountedDownloadReceipt === undefined ? undefined : parseBrowserActorMountedDownloadReceiptV1(source.mountedDownloadReceipt);
  const naturalSourceReceipt = source.naturalSourceReceipt === undefined ? undefined : parseBrowserActorNaturalSourceReceiptV1(source.naturalSourceReceipt);
  if (naturalSourceReceipt !== undefined && source.outcome !== "guest-applied") throw new Error("browserActorActionResult.naturalSourceReceipt: rejected publication");
  const windowSelectionReceipt = source.windowSelectionReceipt === undefined ? undefined : bytes(source.windowSelectionReceipt, "browserActorActionResult.windowSelectionReceipt", 4096);
  if(windowSelectionReceipt!==undefined&&(windowSelectionReceipt.length===0||source.outcome!=="guest-applied"||started===undefined||originalMediaReceipt!==undefined||source.downloadChunk!==undefined||source.mountedDownloadReceipt!==undefined))throw new Error("browserActorActionResult.windowSelectionReceipt: invalid publication");
  if (mountedDownloadReceipt !== undefined && (source.outcome !== "guest-applied" || mutationCount !== 0 || commit !== null || started !== undefined || originalMediaReceipt !== undefined || source.downloadChunk !== undefined || hostEffects.length !== 0 || historyPatches.length !== 0)) throw new Error("browserActorActionResult.mountedDownloadReceipt: invalid publication");
  let downloadChunk: BrowserActorActionResultV1["downloadChunk"];
  if (Object.hasOwn(source, "downloadChunk")) {
    if (source.outcome !== "guest-applied" || mutationCount !== 0 || commit !== null || started !== undefined || originalMediaReceipt !== undefined || hostEffects.length !== 0 || historyPatches.length !== 0) throw new Error("browserActorActionResult.downloadChunk: invalid publication");
    const chunk = object(source.downloadChunk, "browserActorActionResult.downloadChunk", ["operationId", "bytes"]);
    downloadChunk = {
      operationId: downloadOperationId(chunk.operationId, "browserActorActionResult.downloadChunk.operationId"),
      bytes: chunk.bytes === null ? null : bytes(chunk.bytes, "browserActorActionResult.downloadChunk.bytes", SEGMENTED_DOWNLOAD_CONTRACT.chunkBytes),
    };
  }
  return {
    kind: "browser-actor-action-result",
    ...actionOwner,
    outcome: source.outcome,
    mutationCount,
    commit,
    ...(started === undefined ? {} : { started }),
    hostEffects,
    historyPatches,
    ...(pickerCustody === undefined ? {} : { pickerCustody }),
    ...(downloadChunk === undefined ? {} : { downloadChunk }),
    ...(mountedDownloadReceipt === undefined ? {} : { mountedDownloadReceipt }),
    ...(originalMediaReceipt === undefined ? {} : { originalMediaReceipt }),
    ...(naturalSourceReceipt === undefined ? {} : { naturalSourceReceipt }),
    ...(windowSelectionReceipt === undefined ? {} : { windowSelectionReceipt }),
    ...(source.reason === undefined ? {} : { reason: text(source.reason, "browserActorActionResult.reason") }),
  };
}

/** 🪪️ Exact private owner equality; a matching action sequence alone never settles another lifetime. */
export function browserActorActionOwnerMatchesV1(left: BrowserActorActionOwnerV1, right: BrowserActorActionOwnerV1): boolean {
  return (
    left.scope.spaceId === right.scope.spaceId &&
    left.scope.documentId === right.scope.documentId &&
    left.verifiedSurfaceId === right.verifiedSurfaceId &&
    left.appChannelVersion === right.appChannelVersion &&
    left.activationGeneration === right.activationGeneration &&
    left.instanceId === right.instanceId &&
    left.surfaceRevision === right.surfaceRevision &&
    left.actionSequence === right.actionSequence
  );
}

export {parseWitnessExchangeV1,acceptWitnessOfferV1} from "./🧾️commit-witness/🔀️exchange/🟦️.ts";
export type {WitnessOfferV1,WitnessAnswerV1,WitnessCancelV1} from "./🧾️commit-witness/🔀️exchange/🟦️.ts";
