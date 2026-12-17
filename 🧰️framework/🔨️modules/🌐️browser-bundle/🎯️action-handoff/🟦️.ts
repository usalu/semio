/** 🎯️ Strict private Shell-to-browser-actor action handoff. */
import { admitSegmentedDownloadOperationId, SEGMENTED_DOWNLOAD_CONTRACT } from "../../🎭️actor/📮️shard-client/📤️segmented-download/🟦️.ts";
import { decodePackValue } from "../../🎁️packs/🟦️.ts";

export const BROWSER_ACTOR_ACTION_PACK_MAXIMUM_BYTES = 256 * 1024;
export const BROWSER_ACTOR_CLIPBOARD_TEXT_MAXIMUM_BYTES = 1024 * 1024;
/** 📦️ The fragment text, label, four identities, optional byte list (one tag plus f64 per byte), and bounded Pack framing. */
export const BROWSER_ACTOR_CLIPBOARD_EFFECT_MAXIMUM_BYTES = BROWSER_ACTOR_CLIPBOARD_TEXT_MAXIMUM_BYTES + BROWSER_ACTOR_ACTION_PACK_MAXIMUM_BYTES * 9 + BROWSER_ACTOR_ACTION_PACK_MAXIMUM_BYTES + 4 * 256 + 16 * 1024;
export const BROWSER_ACTOR_ACTION_MUTATION_MAXIMUM = 4_096;
export const BROWSER_ACTOR_ACTION_HOST_EFFECT_MAXIMUM = 1;
export const BROWSER_ACTOR_ACTION_HISTORY_PATCH_MAXIMUM = 8;
export const BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION = 25;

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

export type BrowserActorActionPayloadV1 =
  | { readonly kind: "ui-intent"; readonly bytes: readonly number[] }
  | { readonly kind: "app-command"; readonly bytes: readonly number[] }
  | { readonly kind: "segmented-download"; readonly operationId: string };

export type BrowserActorActionRequestV1 = BrowserActorActionOwnerV1 & {
  readonly kind: "browser-actor-action";
  readonly payload: BrowserActorActionPayloadV1;
  readonly commitWitness?: Readonly<{version:1}>;
};

/** 🪪️ The original guest operation admitted for one authenticated action. */
export type BrowserActorOperationStartV1 = Readonly<{ operationId: string; generation: string }>;

/** 🧾️ Exact native operation terminal captured inside the actor-owned action turn. */
export type BrowserActorActionCommitReceiptV1 = Readonly<{ operation: string; revision: string }>;

export type BrowserActorActionResultV1 = BrowserActorActionOwnerV1 & {
  readonly kind: "browser-actor-action-result";
  readonly outcome: "guest-applied" | "rejected";
  readonly mutationCount: number;
  readonly commit: BrowserActorActionCommitReceiptV1 | null;
  readonly started?: BrowserActorOperationStartV1;
  readonly hostEffects: readonly (readonly number[])[];
  readonly historyPatches: readonly (readonly number[])[];
  readonly downloadChunk?: { readonly operationId: string; readonly bytes: readonly number[] | null };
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

function payload(value: unknown): BrowserActorActionPayloadV1 {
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

/** 📥️ Decodes one exact, bounded action request without accepting actor or document authority bytes. */
export function parseBrowserActorActionRequestV1(value: unknown): BrowserActorActionRequestV1 {
  const record = object(value, "browserActorAction", ["actionSequence", "activationGeneration", "appChannelVersion", "instanceId", "kind", "payload", "scope", "surfaceRevision", "verifiedSurfaceId"], ["commitWitness"]);
  if (record.kind !== "browser-actor-action") throw new Error("browserActorAction.kind: invalid");
  const body=payload(record.payload);
  if(record.commitWitness!==undefined){const witness=object(record.commitWitness,"browserActorAction.commitWitness",["version"]);if(witness.version!==1||body.kind!=="app-command")throw new Error("browserActorAction.commitWitness: invalid");}
  return { kind: "browser-actor-action", ...owner(record), payload: body, ...record.commitWitness===undefined?{}:{commitWitness:{version:1}} };

}

/** 📤️ Decodes the worker's exact action disposition; mutation bodies remain on the ordinary Commands lane. */
export function parseBrowserActorActionResultV1(value: unknown): BrowserActorActionResultV1 {
  const source = object(value, "browserActorActionResult", ["actionSequence", "activationGeneration", "appChannelVersion", "commit", "historyPatches", "hostEffects", "instanceId", "kind", "mutationCount", "outcome", "scope", "surfaceRevision", "verifiedSurfaceId"], ["reason", "downloadChunk", "started"]);
  if (source.kind !== "browser-actor-action-result" || (source.outcome !== "guest-applied" && source.outcome !== "rejected")) throw new Error("browserActorActionResult.outcome: invalid");
  if ((source.outcome === "rejected") !== (source.reason !== undefined)) throw new Error("browserActorActionResult.reason: invalid pairing");
  const commit = commitReceipt(source.commit);
  const started = source.started === undefined ? undefined : parseBrowserActorOperationStartV1(source.started);
  if (source.outcome === "rejected" && started !== undefined) throw new Error("browserActorActionResult.started: rejected publication");
  if (source.outcome === "rejected" && commit !== null) throw new Error("browserActorActionResult.commit: rejected publication");
  const hostEffects = parseBrowserActorHostEffectBytesV1(source.hostEffects);
  if (source.outcome === "rejected" && hostEffects.length !== 0) throw new Error("browserActorActionResult.hostEffects: rejected publication");
  const historyPatches = parseBrowserActorHistoryPatchBytesV1(source.historyPatches);
  if (source.outcome === "rejected" && historyPatches.length !== 0) throw new Error("browserActorActionResult.historyPatches: rejected publication");
  const mutationCount = natural(source.mutationCount, "browserActorActionResult.mutationCount", 0, BROWSER_ACTOR_ACTION_MUTATION_MAXIMUM);
  let downloadChunk: BrowserActorActionResultV1["downloadChunk"];
  if (Object.hasOwn(source, "downloadChunk")) {
    if (source.outcome !== "guest-applied" || mutationCount !== 0 || commit !== null || started !== undefined || hostEffects.length !== 0 || historyPatches.length !== 0) throw new Error("browserActorActionResult.downloadChunk: invalid publication");
    const chunk = object(source.downloadChunk, "browserActorActionResult.downloadChunk", ["operationId", "bytes"]);
    downloadChunk = {
      operationId: downloadOperationId(chunk.operationId, "browserActorActionResult.downloadChunk.operationId"),
      bytes: chunk.bytes === null ? null : bytes(chunk.bytes, "browserActorActionResult.downloadChunk.bytes", SEGMENTED_DOWNLOAD_CONTRACT.chunkBytes),
    };
  }
  return {
    kind: "browser-actor-action-result",
    ...owner(source),
    outcome: source.outcome,
    mutationCount,
    commit,
    ...(started === undefined ? {} : { started }),
    hostEffects,
    historyPatches,
    ...(downloadChunk === undefined ? {} : { downloadChunk }),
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
