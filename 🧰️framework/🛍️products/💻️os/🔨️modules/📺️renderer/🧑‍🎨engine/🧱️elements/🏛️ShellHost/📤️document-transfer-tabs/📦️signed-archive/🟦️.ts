import { decodeBackboneWorkerResponse, inspectArchivePageOwnerV1, encodeBackboneWorkerRequest, type BackboneWorkerResponse } from "@semio-tech/framework/backbone";
import type { DocumentScope } from "@semio-tech/framework/document/scope";

/** 📦️ Collects ordered archive pages returned by one exact mounted browser actor. */
export async function readSignedDocumentArchiveV1(worker: Worker, scope: DocumentScope, clientInstanceId: string, current: () => boolean,
  signal: AbortSignal, progress: (completed: number, total: number | null) => void): Promise<Uint8Array> {
  return (await readArchive(worker, scope, clientInstanceId, current, signal, progress, false)).bytes;
}

/** 🪪️ Returns the checked actor revision together with its exact archive. */
export async function readSignedDocumentArchiveSnapshotV1(worker: Worker, scope: DocumentScope, clientInstanceId: string, current: () => boolean,
  signal: AbortSignal, progress: (completed: number, total: number | null) => void): Promise<{ bytes: Uint8Array; revision: bigint }> {
  const result = await readArchive(worker, scope, clientInstanceId, current, signal, progress, true);
  if (result.revision === undefined) throw new Error("document-archive.missing-revision");
  return { bytes: result.bytes, revision: result.revision };
}

async function readArchive(worker: Worker, scope: DocumentScope, clientInstanceId: string, current: () => boolean,
  signal: AbortSignal, progress: (completed: number, total: number | null) => void, snapshot: boolean): Promise<{ bytes: Uint8Array; revision?: bigint }> {
  signal.throwIfAborted();
  if (!current()) throw new Error("document-archive.owner-retired");
  const owner = { scope, clientInstanceId, requestId: crypto.randomUUID().replaceAll("-", "") };
  return await new Promise<{ bytes: Uint8Array; revision?: bigint }>((resolve, reject) => {
    let archive: Uint8Array | undefined;
    let received = 0;
    let revision: string | undefined;
    const dispose = (): void => {
      clearTimeout(deadline);
      clearInterval(guard);
      signal.removeEventListener("abort", cancel);
      worker.removeEventListener("message", receive);
    };
    const fail = (error: unknown): void => {
      dispose();
      try {
        worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "document-archive-read-cancel", ...owner }) });
      } finally {
        reject(error);
      }
    };
    const cancel = (): void => fail(signal.reason);
    const receive = (event: MessageEvent<BackboneWorkerResponse | { readonly wire: Uint8Array }>): void => {
      if (event.data === null || typeof event.data !== "object") return;
      let message: BackboneWorkerResponse;
      if ("wire" in event.data) {
        try { message = decodeBackboneWorkerResponse(event.data.wire); }
        catch {
          const identified = inspectArchivePageOwnerV1(event.data.wire);
          if (identified?.requestId === owner.requestId && identified.clientInstanceId === clientInstanceId
            && identified.scope.spaceId === scope.spaceId && identified.scope.documentId === scope.documentId) fail(new Error("document-archive.invalid-page"));
          return;
        }
      } else message = event.data;
      if (message.kind !== "document-archive-page" || message.requestId !== owner.requestId || message.clientInstanceId !== clientInstanceId
        || message.scope.spaceId !== scope.spaceId || message.scope.documentId !== scope.documentId) return;
      if (!current() || message.total === 0 || message.offset !== received || (archive !== undefined && message.total !== archive.byteLength)
        || (snapshot && (typeof message.revision !== "string" || (revision !== undefined && message.revision !== revision)))) {
        fail(new Error("document-archive.invalid-page"));
        return;
      }
      if (snapshot) revision = message.revision as string;
      archive ??= new Uint8Array(message.total);
      archive.set(message.bytes, received);
      received += message.bytes.length;
      clearTimeout(deadline);
      deadline = stall();
      progress(received, archive.byteLength);
      if (received === archive.byteLength) {
        dispose();
        resolve({ bytes: archive, ...(revision === undefined ? {} : { revision: BigInt(revision) }) });
      }
    };
    const guard = setInterval(() => { if (!current()) fail(new Error("document-archive.owner-retired")); }, 100);
    const stall = (): ReturnType<typeof setTimeout> => setTimeout(() => fail(new Error("document-archive.timeout")), 120_000);
    let deadline = stall();
    signal.addEventListener("abort", cancel, { once: true });
    worker.addEventListener("message", receive);
    try {
      worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "document-archive-read", ...owner, ...(snapshot ? { snapshot: true as const } : {}) }) });
    } catch (error) {
      dispose();
      reject(error);
    }
  });
}
