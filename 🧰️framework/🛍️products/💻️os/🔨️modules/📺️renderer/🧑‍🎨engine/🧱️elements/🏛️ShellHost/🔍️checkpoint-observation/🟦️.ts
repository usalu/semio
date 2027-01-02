import { sameBrowserDocumentQuery } from "@semio-tech/framework/browser-bundle/document-query";
import { directorySessionAuthorityIsCurrentV1 } from "@semio-tech/framework/directory/session-refresh";
import type { DirectorySessionAuthorityV1 } from "@semio-tech/framework/directory/schema/session-authority-v1";
import type { DocumentScope } from "@semio-tech/framework/document/scope";
import { browserDocumentActorIdentityV1 } from "../🛫️spawned-session/🟢️request-service-operation/🪪️owner/🟦️.ts";
import type { OpenDocumentSession, RetainedBrowserActorUiV1 } from "../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";

const capability = "semio.document.checkpoint-observe.v1";
const fields = ["spaceId", "documentId", "checkpointId", "descriptorDigestV1", "head", "aggregateSha256"].sort().join(",");
type Snapshot = Readonly<{ entry: OpenDocumentSession | undefined; retained: RetainedBrowserActorUiV1 | undefined; worker: Worker | null; authority: DirectorySessionAuthorityV1 | null; identityUserId: string | undefined; retired: boolean }>;
export type RendererCheckpointEvidenceV1 = Readonly<{ spaceId: string; documentId: string; checkpointId: string; descriptorDigestV1: string; head: number; aggregateSha256: string }>;

/** 🔍️ Queries one current mounted document owner and accepts only its bounded checkpoint evidence. */
export async function observeRendererCheckpointV1(scope: DocumentScope, snapshot: () => Snapshot, signal: AbortSignal): Promise<RendererCheckpointEvidenceV1> {
  signal.throwIfAborted();
  const held = snapshot(), entry = held.entry, actor = held.retained, authority = held.authority, worker = held.worker;
  if (!entry || !actor || !held.worker || held.retired || !authority || held.identityUserId !== authority.userId || !directorySessionAuthorityIsCurrentV1(authority, authority)) throw Error("checkpoint-observation.unavailable");
  const identity = browserDocumentActorIdentityV1(entry, actor);
  if (!identity || actor.scope.spaceId !== scope.spaceId || actor.scope.documentId !== scope.documentId) throw Error("checkpoint-observation.scope");
  const store = actor.windows.get(identity.windowKindId);
  if (!store) throw Error("checkpoint-observation.unavailable");
  const owner = { spaceId: scope.spaceId, documentId: scope.documentId, clientInstanceId: actor.clientInstanceId, verifiedSurfaceId: actor.verifiedSurfaceId, activationGeneration: actor.activationGeneration, surfaceKey: identity.windowKindId, surfaceRevision: store.getRevisionSnapshot() };
  const current = () => {
    signal.throwIfAborted();
    const live = snapshot();
    if (live.entry !== entry || live.retained !== actor || live.worker !== worker || live.retired || live.identityUserId !== authority.userId || !directorySessionAuthorityIsCurrentV1(authority, live.authority) || browserDocumentActorIdentityV1(entry, actor) !== identity || actor.windows.get(identity.windowKindId) !== store || store.getRevisionSnapshot() !== owner.surfaceRevision) throw Error("checkpoint-observation.retired");
  };
  current();
  const result = await actor.queries.query(owner, capability, "{}", signal);
  current();
  if (!result || result.outcome !== "answered" || typeof result.answer !== "string" || !sameBrowserDocumentQuery(owner, result.owner) || new TextEncoder().encode(result.answer).length > 2048) throw Error("checkpoint-observation.refused");
  const value: unknown = JSON.parse(result.answer);
  if (!value || typeof value !== "object" || Array.isArray(value) || Object.keys(value).sort().join(",") !== fields) throw Error("checkpoint-observation.fields");
  const evidence = value as Record<string, unknown>;
  if (evidence.spaceId !== scope.spaceId || evidence.documentId !== scope.documentId || typeof evidence.head !== "number" || !Number.isSafeInteger(evidence.head) || evidence.head < 0 || [evidence.checkpointId, evidence.descriptorDigestV1, evidence.aggregateSha256].some(v => typeof v !== "string" || !/^[0-9a-f]{64}$/u.test(v))) throw Error("checkpoint-observation.evidence");
  return value as RendererCheckpointEvidenceV1;
}
