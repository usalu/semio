import archiveEventSchema from "../📨️worker-messages/📬️archive-event.schema.json" with { type: "json" };
import archiveReceiptSchema from "../📨️worker-messages/📬️archive-receipt.schema.json" with { type: "json" };
import { validateJsonSchemaSubset } from "../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { parseBrowserDocumentQuery } from "../../🌐️browser-bundle/🔍️document-query/🟦️.ts";
/** 🧱️ Backbone worker wire: the framed request and response encoders and decoders of the backbone worker protocol. */

import { parseRetainedCloneGrant } from "../../🌱️value/📦️packages/🟦️typescript/🧬️retained-clone/🌐️wire/🟦️.ts";
import { canonicalDirectoryCommandV1, parseDirectoryEventV1 } from "../../📇️directory/🚪️io/📝️text/🟦️.ts";
import { parseInstalledServiceContributionsV1, parseInstalledServiceOperationV1, parseInstalledServiceStatusV1, parseInstalledServiceHistoryStatusV1 } from "../../💡️inference/🔌️service/🟦️.ts";
import { documentCheckInStatusFromValueV1 } from "../../📄️document/📌️check-in/🟦️.ts";
import { parseInferencePortClosedV1, parseInferencePortOpeningResultV1 } from "../../💡️inference/🚪️opening/🟦️.ts";
import { DIRECTORY_EVENT_PAGE_MAX_RAW_ROWS } from "../../📇️directory/🧬️schema/📄️event-page/🟦️.ts";
import { parseBrowserActorUiPatchOfferV1, parseBrowserActorUiPatchResultV1 } from "../../🌐️browser-bundle/🩹️patch-handoff/🟦️.ts";
import { parseBrowserActorActionRequestV1, parseBrowserActorPublicationReceiptV1, parseBrowserActorActionResultV1, parseBrowserActorClaimedDownloadOfferV1, parseBrowserActorOperationCompletionV1 } from "../../🌐️browser-bundle/🎯️action-handoff/🟦️.ts";
import { parseBrowserActorViewStateRequest } from "../../🌐️browser-bundle/🪟️view-context/🟦️.ts";
import { decodePackValue, encodePackValue } from "../../🎁️packs/🟦️.ts";
import { parseArtifactActorMsg, parseArtifactEvent, wireArtifactActorMsg, wireArtifactEvent } from "../🎭️artifact-actor/🟦️.ts";
import { parseDirectoryAdministrationWorkerRequestV1, parseSpaceArtifactCreationCatalogRefreshRequiredV1, parseSpaceArtifactCreationCatalogStatusV1, parseSpaceArtifactCreationCatalogV1, parseSpaceArtifactCreationStatusV1, parseSpaceArtifactCreationWorkerRequestV1, workerWireArtifactFrontierV1, workerWireClientInstanceIdV1, workerWireCreationIdentityV1, workerWireCreationRequestIdV1, workerWireIdV1, workerWireScopeV1, workerWireSha256V1 } from "../🔬️worker-parsers/🟦️.ts";
import { base64StandardDecodeControlled, base64StandardEncodeControlled } from "../../🚪️io/🔤️base64/🟦️.ts";
import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES } from "../../🪢️wire-contracts/🟦️.ts";
import { parseSignedOriginalMediaWorkerRequest, parseSignedOriginalMediaWorkerReply } from "./📥️signed-original-media/🟦️.ts";
import { parseWitnessExchangeV1 } from "../../🌐️browser-bundle/🎯️action-handoff/🧾️commit-witness/🔀️exchange/🟦️.ts";
import type { BackboneWorkerRequest, BackboneWorkerResponse } from "../📨️worker-messages/🟦️.ts";

//#region 🔖️BackboneWorkerProtocol
//#region 🔖️EnvelopeCodec
/** 📤️ Main thread → `🏪️store/👷️worker/🟦️.ts` — `bytes` is a UTF-8 worker wire payload (see {@link encodeBackboneWorkerRequest}). */
export type BackboneWorkerWireMessage = { readonly wire: Uint8Array };

/** 🧵️ Worker wire magic — must match `store_sync::backbone_worker_wire::MAGIC`. */
export const BACKBONE_WORKER_WIRE_MAGIC = 0x01;

function parseBackboneWorkerWire<T>(wire: Uint8Array, decode: (value: unknown) => T): T {
  if (wire.length === 0 || wire[0] !== BACKBONE_WORKER_WIRE_MAGIC) {
    throw new Error("backbone worker wire: unknown or empty payload");
  }
  return decode(decodePackValue(wire.subarray(1)));
}

/** 📇️ The most events one `directory-space-events` message carries: one sealed directory page's raw rows. */
export const DIRECTORY_SPACE_EVENTS_MAX_PER_MESSAGE = DIRECTORY_EVENT_PAGE_MAX_RAW_ROWS;

export const DOCUMENT_ARCHIVE_WORKER_PAGE_BYTES_V1 = 64 * 1024;

/** 🧾️ Checks whether a complete list of verified local edit identities fits one archive receipt. */
export function archiveReceiptAcceptsEditIdsV1(ids: unknown): ids is readonly string[] {
  return validateJsonSchemaSubset(archiveReceiptSchema.properties.coveredLocalEditIds, ids).length === 0;
}

function workerDocumentTransferOwner(parsed: Readonly<Record<string, unknown>>, fields: string) {
  const documentId = typeof parsed.scope === "object" && parsed.scope !== null ? workerWireIdV1((parsed.scope as Record<string, unknown>).documentId) : null;
  const scope = documentId === null ? null : workerWireScopeV1(parsed.scope, documentId);
  const clientInstanceId = workerWireClientInstanceIdV1(parsed.clientInstanceId);
  const requestId = workerWireCreationRequestIdV1(parsed.requestId);
  if (Object.keys(parsed).sort().join(",") !== fields || scope === null || clientInstanceId === null || requestId === null) throw new Error("backbone worker: invalid document transfer owner");
  return { scope, clientInstanceId, requestId };
}

/** 🎯️ Extracts only a valid archive-page owner from a bounded malformed wire; payload validity is not implied. */
export function inspectArchivePageOwnerV1(wire: Uint8Array): { scope: NonNullable<ReturnType<typeof workerWireScopeV1>>; clientInstanceId: string; requestId: string } | null {
  if (!(wire instanceof Uint8Array) || wire.byteLength > 128 * 1024) return null;
  try {
    const parsed = parseBackboneWorkerWire(wire, value => value as Record<string, unknown>);
    if (parsed === null || typeof parsed !== "object" || parsed.kind !== "document-archive-page") return null;
    const documentId = typeof parsed.scope === "object" && parsed.scope !== null ? workerWireIdV1((parsed.scope as Record<string, unknown>).documentId) : null;
    const scope = documentId === null ? null : workerWireScopeV1(parsed.scope, documentId);
    const clientInstanceId = workerWireClientInstanceIdV1(parsed.clientInstanceId), requestId = workerWireCreationRequestIdV1(parsed.requestId);
    return scope === null || clientInstanceId === null || requestId === null ? null : { scope, clientInstanceId, requestId };
  } catch { return null; }
}

/** 🧵️ Encodes a {@link BackboneWorkerRequest} for the wasm `store_worker` (`handleRequestBytes`). */
/** 🧵️ Prefixes the magic byte with one exactly sized copy; a spread of a large pack would overflow the argument limit. */
function withWireMagic(packed: Uint8Array): Uint8Array<ArrayBuffer> {
  const wire = new Uint8Array(packed.length + 1);
  wire[0] = BACKBONE_WORKER_WIRE_MAGIC;
  wire.set(packed, 1);
  return wire;
}

export function encodeBackboneWorkerRequest(request: BackboneWorkerRequest): Uint8Array {
  const wire =
    request.kind === "send"
      ? { ...request, message: wireArtifactActorMsg(request.message) }
      : request;
  const packed = encodePackValue(wire);
  return withWireMagic(packed);
}

/** 📮️ Transfers a freshly encoded request without detaching its source data. */
export function postBackboneWorkerRequest(worker: Readonly<{ postMessage(message: { wire: Uint8Array }, transfer: ArrayBuffer[]): void }>, request: BackboneWorkerRequest): void {
  const wire = encodeBackboneWorkerRequest(request);
  worker.postMessage({ wire }, [wire.buffer as ArrayBuffer]);
}

/** 🧵️ Decodes a {@link BackboneWorkerRequest} from the wasm actor or structured-clone twin. */
export function decodeBackboneWorkerRequest(wire: Uint8Array): BackboneWorkerRequest {
  const parsed = parseBackboneWorkerWire(wire, (value) => value as Record<string, unknown>);
  if (parsed.kind === "prepareClose" || parsed.kind === "cancelClose" || parsed.kind === "commitClose") return parseCloseWireV1(parsed) as ClosePreparationV1;
  if (typeof parsed.kind === "string" && parsed.kind.startsWith("signed-original-media-")) return parseSignedOriginalMediaWorkerRequest(parsed);
  if (parsed.kind === "browser-actor-witness-answer" || parsed.kind === "browser-actor-witness-cancel") return parseWitnessExchangeV1(parsed) as Extract<BackboneWorkerRequest, { kind: "browser-actor-witness-answer" | "browser-actor-witness-cancel" }>;
  if (parsed.kind === "service-contributions") return parseInstalledServiceContributionsV1(parsed);
  if (parsed.kind === "service-operation") return parseInstalledServiceOperationV1(parsed);
  if (typeof parsed.kind === "string" && parsed.kind.startsWith("directory-administration-")) return parseDirectoryAdministrationWorkerRequestV1(parsed);
  if (parsed.kind === "browser-actor-document-query" || parsed.kind === "browser-actor-document-query-cancel") return parseBrowserDocumentQuery(parsed) as Extract<BackboneWorkerRequest, { kind: "browser-actor-document-query" | "browser-actor-document-query-cancel" }>;
  if (parsed.kind === "browser-actor-publication-receipt") {
    const clientInstanceId = workerWireClientInstanceIdV1(parsed.clientInstanceId);
    if (clientInstanceId === null) throw new Error("backbone worker request: invalid client instance id");
    const { clientInstanceId: _client, ...receipt } = parsed;
    return { ...parseBrowserActorPublicationReceiptV1(receipt), clientInstanceId };
  }
  if (parsed.kind === "browser-actor-action") {
    const clientInstanceId = workerWireClientInstanceIdV1(parsed.clientInstanceId);
    if (clientInstanceId === null) throw new Error("backbone worker request: invalid client instance id");
    const { clientInstanceId: _client, ...request } = parsed;
    return { ...parseBrowserActorActionRequestV1(request), clientInstanceId };
  }
  if (parsed.kind === "browser-actor-view-state") return parseBrowserActorViewStateRequest(parsed);
  if (parsed.kind === "space-artifact-create" || parsed.kind === "space-artifact-create-cancel") {
    return parseSpaceArtifactCreationWorkerRequestV1(parsed);
  }
  if (parsed.kind === "document-archive-application-receipt") {
    if (validateJsonSchemaSubset(archiveReceiptSchema, parsed).length || workerWireIdV1(parsed.documentId) === null || workerWireClientInstanceIdV1(parsed.clientInstanceId) === null || (parsed.spaceId !== undefined && workerWireIdV1(parsed.spaceId) === null)) throw new Error("backbone worker: invalid archive application receipt");
    return parsed as Extract<BackboneWorkerRequest, { kind: "document-archive-application-receipt" }>;
  }
  if (parsed.kind === "document-archive-read" && Object.hasOwn(parsed, "snapshot")) {
    if (parsed.snapshot !== true) throw new Error("backbone worker: invalid archive snapshot request");
    return { kind: parsed.kind, ...workerDocumentTransferOwner(parsed, "clientInstanceId,kind,requestId,scope,snapshot"), snapshot: true };
  }
  if (parsed.kind === "document-settle" || parsed.kind === "document-archive-read" || parsed.kind === "document-archive-read-cancel") return { kind: parsed.kind, ...workerDocumentTransferOwner(parsed, "clientInstanceId,kind,requestId,scope") };
  if (parsed.kind === "document-check-in" || parsed.kind === "document-check-in-cancel") {
    const start = parsed.kind === "document-check-in";
    if (Object.keys(parsed).sort().join(",") !== (start ? "clientInstanceId,kind,requestId,scope" : "kind,requestId,scope")) throw new Error("backbone worker request: invalid check-in fields");
    const requestId = workerWireCreationRequestIdV1(parsed.requestId);
    const documentId = typeof parsed.scope === "object" && parsed.scope !== null ? workerWireIdV1((parsed.scope as Record<string, unknown>).documentId) : null;
    const scope = documentId === null ? null : workerWireScopeV1(parsed.scope, documentId);
    if (requestId === null || scope === null) throw new Error("backbone worker request: invalid check-in owner");
    if (!start) return { kind: "document-check-in-cancel", requestId, scope };
    const clientInstanceId = workerWireClientInstanceIdV1(parsed.clientInstanceId);
    if (clientInstanceId === null) throw new Error("backbone worker request: invalid check-in client instance id");
    return { kind: "document-check-in", requestId, clientInstanceId, scope };
  }
  if (parsed.kind === "directory-space-open" || parsed.kind === "directory-space-close") {
    const open = parsed.kind === "directory-space-open";
    const hasClient = Object.hasOwn(parsed, "clientInstanceId");
    const fields = [...(open ? ["baseUrl"] : []), ...(hasClient ? ["clientInstanceId"] : []), "kind", "spaceId"];
    if (Object.keys(parsed).sort().join(",") !== fields.join(",")) throw new Error("backbone worker request: invalid space directory fields");
    const spaceId = workerWireCreationIdentityV1(parsed.spaceId);
    const clientInstanceId = hasClient ? workerWireClientInstanceIdV1(parsed.clientInstanceId) : undefined;
    if (spaceId === null || clientInstanceId === null || (open && (typeof parsed.baseUrl !== "string" || parsed.baseUrl.length === 0 || parsed.baseUrl.length > 2048))) throw new Error("backbone worker request: invalid space directory owner");
    const owner = clientInstanceId === undefined ? { spaceId } : { spaceId, clientInstanceId };
    return open ? { kind: "directory-space-open", baseUrl: parsed.baseUrl as string, ...owner } : { kind: "directory-space-close", ...owner };
  }
  if (parsed.kind === "space-artifact-creation-catalog-open") {
    if (Object.keys(parsed).sort().join(",") !== "clientInstanceId,kind,spaceId") throw new Error("backbone worker request: invalid creation catalog fields");
    const spaceId = workerWireCreationIdentityV1(parsed.spaceId),
      clientInstanceId = workerWireClientInstanceIdV1(parsed.clientInstanceId);
    if (spaceId === null || clientInstanceId === null) throw new Error("backbone worker request: invalid creation catalog scope");
    return { kind: "space-artifact-creation-catalog-open", clientInstanceId, spaceId };
  }
  if (parsed.kind === "browser-actor-ui-patch-result") {
    const clientInstanceId = workerWireClientInstanceIdV1(parsed.clientInstanceId);
    if (clientInstanceId === null) throw new Error("backbone worker request: invalid client instance id");
    const { clientInstanceId: _clientInstanceId, ...result } = parsed;
    return { ...parseBrowserActorUiPatchResultV1(result), clientInstanceId };
  }
  if (parsed.kind === "send" && typeof parsed.message === "object" && parsed.message !== null) {
    const clientInstanceId = parsed.clientInstanceId === undefined ? undefined : workerWireClientInstanceIdV1(parsed.clientInstanceId);
    if (clientInstanceId === null) throw new Error("backbone worker request: invalid client instance id");
    const message = parseArtifactActorMsg(parsed.message as Record<string, unknown>);
    if (message.kind === "documentBackbone") {
      const fields = ["kind", "documentId", "clientInstanceId", "message", ...(parsed.spaceId === undefined ? [] : ["spaceId"])];
      const documentId = workerWireIdV1(parsed.documentId);
      const spaceId = parsed.spaceId === undefined ? undefined : workerWireIdV1(parsed.spaceId);
      if (Object.keys(parsed).sort().join(",") !== fields.sort().join(",") || documentId === null || clientInstanceId === undefined || spaceId === null) throw new Error("backbone worker request: invalid document backbone owner");
      return { kind: "send", documentId, clientInstanceId, ...(spaceId === undefined ? {} : { spaceId }), message };
    }
    return {
      kind: "send",
      documentId: String(parsed.documentId),
      ...(typeof parsed.spaceId === "string" ? { spaceId: parsed.spaceId } : {}),
      ...(clientInstanceId === undefined ? {} : { clientInstanceId }),
      message,
    };
  }
  if (parsed.kind === "open" || parsed.kind === "close") {
    if(parsed.kind === "open")parseRetainedCloneGrant(parsed.actorIdentityGrant);
    const clientInstanceId = parsed.clientInstanceId === undefined ? undefined : workerWireClientInstanceIdV1(parsed.clientInstanceId);
    if (parsed.clientInstanceId !== undefined && clientInstanceId === null) throw new Error("backbone worker request: invalid client instance id");
  }
  if (parsed.kind === "directory-command") {
    if (Object.keys(parsed).sort().join(",") !== "command,kind,requestId") throw new Error("backbone worker request: invalid directory command fields");
    const requestId = workerWireCreationRequestIdV1(parsed.requestId);
    if (requestId === null) throw new Error("backbone worker request: invalid directory command request id");
    return { kind: "directory-command", requestId, command: canonicalDirectoryCommandV1(parsed.command) };
  }

  return parsed as BackboneWorkerRequest;
}

/** 🧵️ Encodes a {@link BackboneWorkerResponse} from the wasm actor / TS fallback. */
export function encodeBackboneWorkerResponse(response: BackboneWorkerResponse): Uint8Array<ArrayBuffer> {
  const wire =
    response.kind === "event" ? { ...response, event: wireArtifactEvent(response.event) }
      : response.kind === "document-archive-page" ? { ...response, bytes: base64StandardEncodeControlled(response.bytes, {
        maximumOutputBytes: Math.ceil(DOCUMENT_ARCHIVE_WORKER_PAGE_BYTES_V1 / 3) * 4,
        progress: () => true,
      }) } : response;
  const packed = encodePackValue(wire);
  return withWireMagic(packed);
}

/** 🧵️ Decodes a worker response/event wire payload from the wasm actor. */
export function decodeBackboneWorkerResponse(wire: Uint8Array): BackboneWorkerResponse {
  const parsed = parseBackboneWorkerWire(wire, (value) => value as Record<string, unknown>);
  if (parsed.kind === "closeReceipt") return parseCloseWireV1(parsed) as Extract<BackboneWorkerResponse, { kind: "closeReceipt" }>;
  if (parsed.kind === "browser-actor-document-query-result") return parseBrowserDocumentQuery(parsed) as Extract<BackboneWorkerResponse, { kind: "browser-actor-document-query-result" }>;
  if (parsed.kind === "signed-original-media-reply") return parseSignedOriginalMediaWorkerReply(parsed);
  if (parsed.kind === "browser-actor-witness-offer") return parseWitnessExchangeV1(parsed) as Extract<BackboneWorkerResponse, { kind: "browser-actor-witness-offer" }>;
  if (parsed.kind === "browser-actor-action-result" || parsed.kind === "browser-actor-claimed-download-offer" || parsed.kind === "browser-actor-operation-completion") {
    const clientInstanceId = workerWireClientInstanceIdV1(parsed.clientInstanceId);
    if (clientInstanceId === null) throw new Error("backbone worker response: invalid client instance id");
    const { clientInstanceId: _client, ...response } = parsed;
    if (parsed.kind === "browser-actor-action-result") return { ...parseBrowserActorActionResultV1(response), clientInstanceId };
    if (parsed.kind === "browser-actor-claimed-download-offer") return { ...parseBrowserActorClaimedDownloadOfferV1(response), clientInstanceId };
    return { ...parseBrowserActorOperationCompletionV1(response), clientInstanceId };
  }
  if (parsed.kind === "space-artifact-creation-status") return parseSpaceArtifactCreationStatusV1(parsed);
  if (parsed.kind === "directory-space-events" || parsed.kind === "directory-space-history-ready") {
    const ready = parsed.kind === "directory-space-history-ready";
    const hasClient = ready || Object.hasOwn(parsed, "clientInstanceId");
    const fields = [...(hasClient ? ["clientInstanceId"] : []), ...(ready ? [] : ["events"]), "kind", "spaceId"];
    if (Object.keys(parsed).sort().join(",") !== fields.join(",")) throw new Error("backbone worker response: invalid space directory fields");
    const spaceId = workerWireCreationIdentityV1(parsed.spaceId);
    const clientInstanceId = hasClient ? workerWireClientInstanceIdV1(parsed.clientInstanceId) : undefined;
    if (spaceId === null || clientInstanceId === null) throw new Error("backbone worker response: invalid space directory owner");
    if (ready && clientInstanceId !== undefined) return { kind: "directory-space-history-ready", spaceId, clientInstanceId };
    if (!Array.isArray(parsed.events) || parsed.events.length === 0 || parsed.events.length > DIRECTORY_SPACE_EVENTS_MAX_PER_MESSAGE) throw new Error("backbone worker response: invalid space directory events");
    const events = parsed.events.map((value) => parseDirectoryEventV1(value));
    if (events.some((event, index) => event.spaceId !== spaceId || (index > 0 && events[index - 1]!.seq >= event.seq))) throw new Error("backbone worker response: invalid space directory events");
    return { kind: "directory-space-events", spaceId, events, ...(clientInstanceId === undefined ? {} : { clientInstanceId }) };
  }
  if (parsed.kind === "document-archive-page") {
    const snapshot = Object.hasOwn(parsed, "revision");
    const owner = workerDocumentTransferOwner(parsed, snapshot ? "bytes,clientInstanceId,kind,offset,requestId,revision,scope,total" : "bytes,clientInstanceId,kind,offset,requestId,scope,total");
    try {
      const { offset, total, bytes, revision } = parsed;
      if (snapshot && !(revision === null && total === 0) && !(typeof revision === "string" && /^(0|[1-9][0-9]{0,19})$/.test(revision) && BigInt(revision) <= 18446744073709551615n && total !== 0)) throw new Error("backbone worker: invalid archive revision");
      if (typeof offset !== "number" || !Number.isSafeInteger(offset) || offset < 0 || offset % DOCUMENT_ARCHIVE_WORKER_PAGE_BYTES_V1 !== 0
        || typeof total !== "number" || !Number.isSafeInteger(total) || total < 0 || total > DOCUMENT_ARCHIVE_MAXIMUM_BYTES || offset > total
        || (offset === total && total !== 0) || typeof bytes !== "string") {
        throw new Error("backbone worker: invalid archive page extent");
      }
      const expected = Math.min(total - offset, DOCUMENT_ARCHIVE_WORKER_PAGE_BYTES_V1);
      if (bytes.length !== Math.ceil(expected / 3) * 4) throw new Error("backbone worker: invalid archive payload extent");
      const decoded = expected === 0 ? new Uint8Array() : base64StandardDecodeControlled(bytes, { maximumOutputBytes: expected, progress: () => true });
      if (decoded.byteLength !== expected) throw new Error("backbone worker: invalid archive payload extent");
      return { kind: parsed.kind, ...owner, offset, total, bytes: decoded, ...(snapshot ? { revision: revision as string | null } : {}) };
    } catch (error) {
      throw new Error(error instanceof Error ? error.message : "backbone worker: invalid archive page", { cause: { kind: parsed.kind, ...owner } });
    }
  }
  if (parsed.kind === "document-settled") {
    if (typeof parsed.settled !== "boolean") throw new Error("backbone worker: invalid document settle receipt");
    return { kind: parsed.kind, ...workerDocumentTransferOwner(parsed, "clientInstanceId,kind,requestId,scope,settled"), settled: parsed.settled };
  }
  if (parsed.kind === "document-check-in-status") {
    if (Object.keys(parsed).sort().join(",") !== "clientInstanceId,kind,scope,status") throw new Error("backbone worker response: invalid check-in status fields");
    const clientInstanceId = workerWireClientInstanceIdV1(parsed.clientInstanceId);
    const documentId = typeof parsed.scope === "object" && parsed.scope !== null ? workerWireIdV1((parsed.scope as Record<string, unknown>).documentId) : null;
    const scope = documentId === null ? null : workerWireScopeV1(parsed.scope, documentId);
    const status = documentCheckInStatusFromValueV1(parsed.status);
    if (clientInstanceId === null || scope === null || status === null) throw new Error("backbone worker response: invalid check-in status");
    return { kind: "document-check-in-status", clientInstanceId, scope, status };
  }
  if (parsed.kind === "space-artifact-creation-catalog-refresh-required") return parseSpaceArtifactCreationCatalogRefreshRequiredV1(parsed);
  if (parsed.kind === "space-artifact-creation-catalog") return parseSpaceArtifactCreationCatalogV1(parsed);
  if (parsed.kind === "space-artifact-creation-catalog-status") return parseSpaceArtifactCreationCatalogStatusV1(parsed);
  if (parsed.kind === "browser-actor-ui-patch") {
    const clientInstanceId = workerWireClientInstanceIdV1(parsed.clientInstanceId);
    if (clientInstanceId === null) throw new Error("backbone worker response: invalid client instance id");
    const { clientInstanceId: _clientInstanceId, ...offer } = parsed;
    return { ...parseBrowserActorUiPatchOfferV1(offer), clientInstanceId };
  }
  if (parsed.kind === "browser-actor-ui-mounted") {
    const fields = ["activationGeneration", "activeCheckpointId", "browserActorSha256", "catalogGenerationId", "clientInstanceId", "componentSha256", "descriptorDigestV1", "descriptorSha256", "frontier", "instanceId", "kind", "scope", "uiRevision", "verifiedSurfaceId", "windowKindId"];
    if (Object.keys(parsed).sort().join(",") !== fields.sort().join(",")) throw new Error("backbone worker response: invalid mounted UI fields");
    const scopeRow = parsed.scope as Record<string, unknown> | undefined;
    const documentId = scopeRow === undefined ? null : workerWireIdV1(scopeRow.documentId);
    const scope = documentId === null ? null : workerWireScopeV1(parsed.scope, documentId);
    const clientInstanceId = workerWireClientInstanceIdV1(parsed.clientInstanceId);
    const verifiedSurfaceId = workerWireIdV1(parsed.verifiedSurfaceId);
    const windowKindId = workerWireIdV1(parsed.windowKindId);
    const activationGeneration = typeof parsed.activationGeneration === "string" && /^[1-9][0-9]{0,19}$/u.test(parsed.activationGeneration) && BigInt(parsed.activationGeneration) <= 0xffffffffffffffffn ? parsed.activationGeneration : null;
    if (scope === null || clientInstanceId === null || verifiedSurfaceId === null || windowKindId === null || activationGeneration === null || !Number.isSafeInteger(parsed.instanceId) || (parsed.instanceId as number) < 0 || !Number.isSafeInteger(parsed.uiRevision) || (parsed.uiRevision as number) < 1) throw new Error("backbone worker response: invalid mounted UI owner");
    const catalogGenerationId = workerWireSha256V1(parsed.catalogGenerationId),
      componentSha256 = workerWireSha256V1(parsed.componentSha256),
      descriptorSha256 = workerWireSha256V1(parsed.descriptorSha256),
      browserActorSha256 = workerWireSha256V1(parsed.browserActorSha256),
      activeCheckpointId = workerWireSha256V1(parsed.activeCheckpointId),
      descriptorDigestV1 = workerWireSha256V1(parsed.descriptorDigestV1),
      frontier = workerWireArtifactFrontierV1(parsed.frontier, scope);
    if (catalogGenerationId === null || componentSha256 === null || descriptorSha256 === null || browserActorSha256 === null || activeCheckpointId === null || descriptorDigestV1 === null || frontier === null) throw new Error("backbone worker response: invalid mounted UI identity");
    return { kind: "browser-actor-ui-mounted", scope, clientInstanceId, activationGeneration, instanceId: parsed.instanceId as number, verifiedSurfaceId, windowKindId, catalogGenerationId, componentSha256, descriptorSha256, browserActorSha256, activeCheckpointId, descriptorDigestV1, frontier, uiRevision: parsed.uiRevision as number };
  }
  if (parsed.kind === "event" && typeof parsed.event === "object" && parsed.event !== null) {
    const documentId = workerWireIdV1(parsed.documentId);
    if (documentId === null) throw new Error("backbone worker response: invalid document id");
    const clientInstanceId = workerWireClientInstanceIdV1(parsed.clientInstanceId);
    if (clientInstanceId === null) throw new Error("backbone worker response: invalid client instance id");
    const event = parseArtifactEvent(parsed.event as Record<string, unknown>);
    const scope = workerWireScopeV1(parsed.scope, documentId);
    if (parsed.archiveReceiptId !== undefined) {
      if (validateJsonSchemaSubset(archiveEventSchema,parsed).length || event.kind !== "documentArchiveReplaced" || (parsed.scope !== undefined && scope === null)) throw new Error("backbone worker response: invalid archive application owner");
      return { kind: "event", documentId, clientInstanceId, event, archiveReceiptId: parsed.archiveReceiptId as number, ...(parsed.archiveNeedsEditProof === true ? {archiveNeedsEditProof:true as const} : {}), ...(scope === null ? {} : { scope }) };
    }
    if (parsed.archiveNeedsEditProof !== undefined) throw new Error("backbone worker response: invalid archive proof demand");
    if (event.kind === "documentEditsStored" || event.kind === "documentEditGroup") {
      if (Object.keys(parsed).sort().join(",") !== "clientInstanceId,documentId,event,kind") throw new Error("backbone worker response: invalid durable edit owner");
      return { kind: "event", documentId, clientInstanceId, event };
    }
    if (event.kind === "documentBackbone") {
      const fields = ["clientInstanceId", "documentId", "event", "kind", ...(parsed.scope === undefined ? [] : ["scope"])];
      if (Object.keys(parsed).sort().join(",") !== fields.sort().join(",") || parsed.verifiedSurfaceId !== undefined || (parsed.scope !== undefined && scope === null)) throw new Error("backbone worker response: invalid document backbone owner");
      return { kind: "event", documentId, clientInstanceId, event, ...(scope === null ? {} : { scope }) };
    }
    if (event.kind !== "presence") return { kind: "event", documentId, clientInstanceId, event, ...(scope === null ? {} : { scope }) };
    const verifiedSurfaceId = workerWireIdV1(parsed.verifiedSurfaceId);
    if (scope === null || verifiedSurfaceId === null) return { kind: "event", documentId, clientInstanceId, event: { kind: "presence", peers: [] }, ...(scope === null ? {} : { scope }) };
    return { kind: "event", documentId, clientInstanceId, scope, verifiedSurfaceId, event };
  }
  if (
    parsed.kind === "socket-actor"
    || parsed.kind === "socket-actor-failed"
    || parsed.kind === "artifact-bootstrap-progress"
    || parsed.kind === "artifact-bootstrap-failed"
    || parsed.kind === "artifact-rebootstrap-required"
    || parsed.kind === "execution-target-status"
  ) {
    const documentId = workerWireIdV1(parsed.documentId);
    if (documentId === null) throw new Error("backbone worker response: invalid document id");
    const clientInstanceId = workerWireClientInstanceIdV1(parsed.clientInstanceId);
    if (clientInstanceId === null) throw new Error("backbone worker response: invalid client instance id");
    let scope = workerWireScopeV1(parsed.scope, documentId);
    if (parsed.kind === "execution-target-status" && scope !== null && parsed.spaceId !== scope.spaceId) scope = null;
    const { documentId: _documentId, clientInstanceId: _clientInstanceId, scope: _scope, ...rest } = parsed;
    return { ...rest, documentId, clientInstanceId, ...(scope === null ? {} : { scope }) } as BackboneWorkerResponse;
  }
  if (parsed.kind === "inference-port-status") {
    if (!Number.isSafeInteger(parsed.operationEpoch) || (parsed.operationEpoch as number) < 0 || typeof parsed.scope !== "object" || parsed.scope === null || Array.isArray(parsed.scope)) throw new Error("backbone worker response: invalid inference owner");
    const scopeRow = parsed.scope as Record<string, unknown>;
    const documentId = workerWireIdV1(scopeRow.documentId);
    if (documentId === null) throw new Error("backbone worker response: invalid inference document id");
    const scope = workerWireScopeV1(parsed.scope, documentId);
    if (scope === null) throw new Error("backbone worker response: invalid inference scope");
    return { kind: "inference-port-status", operationEpoch: parsed.operationEpoch as number, scope, status: parseInstalledServiceStatusV1(parsed.status) };
  }
  if (parsed.kind === "inference-port-opened") return parseInferencePortOpeningResultV1(parsed);
  if (parsed.kind === "inference-port-closed") return parseInferencePortClosedV1(parsed);
  if (parsed.kind === "inference-history-status") {
    const clientInstanceId = workerWireClientInstanceIdV1(parsed.clientInstanceId);
    if (clientInstanceId === null || !Number.isSafeInteger(parsed.historyEpoch) || (parsed.historyEpoch as number) < 1) throw new Error("backbone worker response: invalid inference history owner");
    if (typeof parsed.scope !== "object" || parsed.scope === null || Array.isArray(parsed.scope)) throw new Error("backbone worker response: invalid inference history scope");
    const documentId = workerWireIdV1((parsed.scope as Record<string, unknown>).documentId);
    const scope = documentId === null ? null : workerWireScopeV1(parsed.scope, documentId);
    if (scope === null) throw new Error("backbone worker response: invalid inference history scope");
    return { owner: typeof parsed.owner === "string" ? parsed.owner : (() => { throw new Error("service history: owner required"); })(), serviceId: typeof parsed.serviceId === "string" ? parsed.serviceId : (() => { throw new Error("service history: service required"); })(), kind: "inference-history-status", historyEpoch: parsed.historyEpoch as number, clientInstanceId, scope, status: parseInstalledServiceHistoryStatusV1(parsed.status) };
  }
  return parsed as BackboneWorkerResponse;
}
//#endregion 🔖️EnvelopeCodec
//#endregion 🔖️BackboneWorkerProtocol
import { parseCloseWireV1, type ClosePreparationV1 } from "../📨️worker-messages/🛑️close-receipt/🟦️.ts";
