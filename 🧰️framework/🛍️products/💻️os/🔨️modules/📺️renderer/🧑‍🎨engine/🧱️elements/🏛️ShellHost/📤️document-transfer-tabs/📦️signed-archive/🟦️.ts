import { decodeBackboneWorkerResponse, encodeBackboneWorkerRequest, type BackboneWorkerResponse } from "@semio-tech/framework/backbone";
import type { DocumentScope } from "@semio-tech/framework/document/scope";

type ArchiveRead = [worker: Worker, scope: DocumentScope, clientInstanceId: string, current: () => boolean,
  signal: AbortSignal, progress: (completed: number, total: number | null) => void];

/** 📦️ Collect ordered pages from the mounted actor. */
export async function readSignedDocumentArchiveV1(...args: ArchiveRead): Promise<Uint8Array> {
  return (await collect(false, ...args)).bytes;
}

/** 🪪️ A replacement save requires a single verified revision across the entire transfer. */
export async function readSignedDocumentArchiveSnapshotV1(...args: ArchiveRead) {
  const { bytes, revision } = await collect(true, ...args);
  if (revision === undefined) throw new Error("document-archive.invalid-page");
  return { bytes, revision: BigInt(revision) };
}

async function collect(snapshot: boolean, ...[worker, scope, clientInstanceId, current, signal, progress]: ArchiveRead) {
  signal.throwIfAborted();
  if (!current()) throw new Error("document-archive.owner-retired");
  const owner = { scope, clientInstanceId, requestId: crypto.randomUUID().replaceAll("-", "") };
  return new Promise<{ bytes: Uint8Array; revision?: string }>((resolve, reject) => {
    let archive: Uint8Array | undefined;
    let received = 0;
    let revision: string | undefined;
    let settled = false;
    const matches = (page: Partial<typeof owner>) => page.requestId === owner.requestId && page.clientInstanceId === clientInstanceId &&
      page.scope?.spaceId === scope.spaceId && page.scope?.documentId === scope.documentId;
    const dispose = (): void => {
      settled = true;
      clearTimeout(deadline);
      clearInterval(guard);
      signal.removeEventListener("abort", cancel);
      worker.removeEventListener("message", receive);
    };
    const fail = (error: unknown): void => {
      if (settled) return;
      dispose();
      try {
        worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "document-archive-read-cancel", ...owner }) });
      } finally {
        reject(error);
      }
    };
    const cancel = (): void => fail(signal.reason);
    const receive = (event: MessageEvent<BackboneWorkerResponse | { readonly wire: Uint8Array }>): void => {
      if (settled || !event.data || typeof event.data !== "object") return;
      let message: BackboneWorkerResponse;
      try {
        message = "wire" in event.data ? decodeBackboneWorkerResponse(event.data.wire) : event.data;
      } catch (error) {
        const page = error instanceof Error ? error.cause as Partial<typeof owner> & { kind?: string } | undefined : undefined;
        if (page?.kind === "document-archive-page" && matches(page)) fail(new Error("document-archive.invalid-page"));
        return;
      }
      if (message.kind !== "document-archive-page" || !matches(message)) return;
      if (!current() || message.revision === null || !Number.isSafeInteger(message.total) || message.total <= 0 || message.offset !== received ||
        message.bytes.length === 0 || received + message.bytes.length > message.total ||
        (archive && message.total !== archive.byteLength) ||
        (snapshot && (message.revision === undefined || (revision !== undefined && message.revision !== revision)))) {
        fail(new Error("document-archive.invalid-page"));
        return;
      }
      revision = message.revision;
      archive ??= new Uint8Array(message.total);
      archive.set(message.bytes, received);
      received += message.bytes.length;
      clearTimeout(deadline);
      deadline = stall();
      progress(received, archive.byteLength);
      if (received === archive.byteLength) {
        dispose();
        resolve({ bytes: archive, revision });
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
