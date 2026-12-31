/** 🔐️ Routes one session's correlated folder capture through its original worker owner. */
import { encodeBackboneWorkerRequest, type BackboneWorkerRequest } from "@semio-tech/framework/backbone";
import { DOCUMENT_BACKBONE_RETENTION_LIMITS } from "@semio-tech/framework-replication";
import { artifactState, post, type ArtifactState } from "../../🧾️document-state/🟦️.ts";
import { archiveBinding } from "../../🚦️document-status/🟦️.ts";
import { afterFolderCaptureRetirementV1, createFolderArchiveCustodyV1, FolderArchiveCaptureBusyV1 } from "../✍️write/🟦️.ts";

type RequestV1 = Extract<BackboneWorkerRequest, { kind: "folder-capture-prepare" | "folder-capture-cancel" | "folder-capture-submit" }>;
type PrepareV1 = Extract<RequestV1, { kind: "folder-capture-prepare" }>;
type OperationV1 = { request: PrepareV1; state: ArtifactState | null; abort: AbortController; permit?: string; submitted: boolean; cancelled: boolean; retired: boolean; done: Promise<void>; finish: () => void };
const operations = new Map<string, OperationV1>();
let retainedBytes = 0;

function admitRetainedRouteV1(bytes: number): boolean {
  const limits = DOCUMENT_BACKBONE_RETENTION_LIMITS;
  if (bytes > limits.maximumBytes) return false;
  const fits = () => operations.size < limits.maximumMessages && bytes <= limits.maximumBytes - retainedBytes;
  if (fits()) return true;
  for (const entry of operations.values()) {
    if (entry.state !== null) continue;
    entry.finish();
    if (fits()) return true;
  }
  return false;
}

const keyOf = (request: RequestV1): string => JSON.stringify([request.spaceId ?? null, request.documentId, request.clientInstanceId, request.requestId]);
/** 🔎️ Finds the original admitted route even after the current document owner changes. */
export function hasFolderCaptureOperationV1(request: RequestV1): boolean { return operations.has(keyOf(request)); }
const ownerOf = (request: RequestV1) => ({ documentId: request.documentId, clientInstanceId: request.clientInstanceId, requestId: request.requestId, ...(request.spaceId === undefined ? {} : { spaceId: request.spaceId }) });

/** 📨️ Replies unavailable without granting custody for an absent or unsupported owner. */
export function unavailableFolderCaptureV1(request: RequestV1): void {
  const owner = ownerOf(request);
  if (request.kind === "folder-capture-prepare") post({ kind: "folder-capture-prepared", ...owner, outcome: "unavailable" });
  else if (request.kind === "folder-capture-cancel") post({ kind: "folder-capture-cancelled", ...owner, outcome: "unavailable" });
  else post({ kind: "folder-capture-terminal", ...owner, permitId: request.permitId, result: { kind: "unavailable" } });
}

/** 🧵️ Carries the issued permit until its exact submit or acknowledged cancellation finishes. */
export async function handleFolderCaptureV1(request: RequestV1): Promise<void> {
  const key = keyOf(request), prior = operations.get(key), owner = ownerOf(request);
  if (request.kind !== "folder-capture-prepare" && prior?.state === null) {
    if (request.kind === "folder-capture-submit" && prior.permit !== request.permitId) return unavailableFolderCaptureV1(request);
    prior.finish();
    if (request.kind === "folder-capture-cancel") post({ kind: "folder-capture-cancelled", ...owner, outcome: "cancelled" });
    else post({ kind: "folder-capture-terminal", ...owner, permitId: request.permitId, result: { kind: "closed" } });
    return;
  }
  const state = request.kind === "folder-capture-prepare" ? artifactState(request.documentId, request.spaceId) : prior?.state;
  if (!state || (request.kind === "folder-capture-prepare" && (state.closed || state.openClientInstanceId !== request.clientInstanceId || archiveBinding(state.config) === null))) return unavailableFolderCaptureV1(request);
  const current = () => !state.closed && artifactState(request.documentId, request.spaceId) === state && state.openClientInstanceId === request.clientInstanceId;
  if (request.kind === "folder-capture-prepare") {
    if (prior || [...operations.values()].some(entry => entry.state === state && entry.request.source === request.source)) {
      post({ kind: "folder-capture-prepared", ...owner, outcome: "busy" });
      return;
    }
    const bytes = encodeBackboneWorkerRequest(request).byteLength;
    if (!admitRetainedRouteV1(bytes)) return post({ kind: "folder-capture-prepared", ...owner, outcome: "busy" });
    let settle!: () => void;
    const done = new Promise<void>(resolve => { settle = resolve; });
    const entry: OperationV1 = { request, state, abort: new AbortController(), submitted: false, cancelled: false, retired: false, done, finish: () => { if (operations.get(key) === entry) { operations.delete(key); retainedBytes -= bytes; } settle(); } };
    retainedBytes += bytes;
    operations.set(key, entry);
    try {
      const custody = createFolderArchiveCustodyV1(state);
      const permit = await custody.prepare(request.source, entry.abort.signal);
      entry.permit = permit;
      afterFolderCaptureRetirementV1(state, () => {
        entry.retired = true;
        if (!entry.submitted) entry.state = null;
      });
      if (entry.cancelled || !current()) {
        if (entry.retired || await custody.cancel(permit)) {
          entry.finish();
          if (!entry.cancelled) post({ kind: "folder-capture-prepared", ...owner, outcome: "unavailable" });
        }
        return;
      }
      post({ kind: "folder-capture-prepared", ...owner, outcome: "ready", permitId: permit });
    } catch (error) {
      let retired = entry.permit === undefined;
      if (entry.permit !== undefined) {
        try { retired = entry.retired || await createFolderArchiveCustodyV1(state).cancel(entry.permit); } catch {}
      }
      if (retired) {
        entry.finish();
        if (!entry.cancelled) post({ kind: "folder-capture-prepared", ...owner, outcome: error instanceof FolderArchiveCaptureBusyV1 ? "busy" : "unavailable" });
      }
    }
    return;
  }
  const entry = prior;
  if (!entry) return unavailableFolderCaptureV1(request);
  const custody = createFolderArchiveCustodyV1(state);
  if (request.kind === "folder-capture-cancel") {
    entry.cancelled = true;
    entry.abort.abort();
    if (entry.permit !== undefined && !entry.submitted) {
      try { if (entry.retired || await custody.cancel(entry.permit)) entry.finish(); else return post({ kind: "folder-capture-cancelled", ...owner, outcome: "retained" }); }
      catch { return post({ kind: "folder-capture-cancelled", ...owner, outcome: "retained" }); }
    }
    await entry.done;
    post({ kind: "folder-capture-cancelled", ...owner, outcome: "cancelled" });
    return;
  }
  if (entry.permit === request.permitId && entry.submitted) return;
  if (entry.cancelled || entry.permit !== request.permitId) return post({ kind: "folder-capture-terminal", ...owner, permitId: request.permitId, result: { kind: "unavailable" } });
  if (entry.retired) { entry.finish(); return post({ kind: "folder-capture-terminal", ...owner, permitId: request.permitId, result: { kind: "closed" } }); }
  entry.submitted = true;
  try {
    const binding = archiveBinding(state.config);
    if (!binding) throw new Error("folder capture binding unavailable");
    const result = await custody.submit(request.permitId, binding, request.archive);
    entry.finish();
    post({ kind: "folder-capture-terminal", ...owner, permitId: request.permitId, result });
  } catch {
    entry.submitted = false;
    let retired: boolean = entry.retired;
    try { if (!retired) retired = await custody.cancel(request.permitId); if (retired) entry.finish(); } catch {}
    if (retired) post({ kind: "folder-capture-terminal", ...owner, permitId: request.permitId, result: { kind: "unavailable" } });
  }
}
