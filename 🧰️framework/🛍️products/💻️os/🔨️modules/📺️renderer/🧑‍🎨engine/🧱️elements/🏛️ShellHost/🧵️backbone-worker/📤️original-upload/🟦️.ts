import type { Effect } from "@semio-tech/framework";
import type { DocumentOriginalKeeper } from "../../../🛠️ShellHelpers/🗄️document-originals/🟦️.ts";
import { decodeBackboneWorkerResponse, encodeBackboneWorkerRequest, type BackboneWorkerRequest, type BackboneWorkerResponse } from "@semio-tech/framework/backbone";

type Request = Extract<BackboneWorkerRequest, { kind: "original-upload-open" | "original-upload-page" | "original-upload-commit" | "original-upload-cancel" }>;
type Reply = Extract<BackboneWorkerResponse, { kind: "original-upload-reply" }>;
type Scope = Pick<Request, "spaceId" | "documentId" | "clientInstanceId">;
type Action = { kind: "poll" | "commit" | "cancel" } | { kind: "page"; offset: number; bytes: readonly number[] };
type UploadEffect = { kind: "open"; req: number; documentId: string; length: number; mediaType: string }
  | (Action & { req: number; owner: number });

/** 📨️ Extracts the typed original upload request from a retained turn. */
export function documentOriginalUploadEffect(effect: Exclude<Effect, "requestSync">): UploadEffect | null {
  if ("documentOriginalUploadOpen" in effect) return { kind: "open", ...effect.documentOriginalUploadOpen };
  if ("documentOriginalUploadPoll" in effect) return { kind: "poll", ...effect.documentOriginalUploadPoll };
  if ("documentOriginalUploadPage" in effect) return { kind: "page", ...effect.documentOriginalUploadPage };
  if ("documentOriginalUploadCommit" in effect) return { kind: "commit", ...effect.documentOriginalUploadCommit };
  if ("documentOriginalUploadCancel" in effect) return { kind: "cancel", ...effect.documentOriginalUploadCancel };
  return null;
}

type Entry = {
  worker: Worker; scope: Scope; operationId: string; current: () => boolean;
  latest: Reply | null; receive: (event: MessageEvent) => void; workerFailed: () => void; wake?: () => void;
};

let sequence = 0;
const sameScope = (left: Scope, right: Scope) => left.spaceId === right.spaceId && left.documentId === right.documentId && left.clientInstanceId === right.clientInstanceId;
const terminal = (reply: Reply | null) => reply?.status === "committed" || reply?.status === "closed" || reply?.status === "failed";

export function uploadFailure(code: 0 | 2 | 5 | 6 | 8): Uint8Array { return Uint8Array.of(5, code); }

/** 📦️ Frames a browser worker receipt for the same retained guest Host request. */
export function encodeUploadReceipt(owner: number, reply: Reply | null): Uint8Array {
  if (reply?.status === "failed") return uploadFailure(2);
  const extended = reply?.status === "accepted" || reply?.status === "committed";
  const bytes = new Uint8Array(reply?.status === "committed" ? 49 : extended ? 17 : 9);
  const view = new DataView(bytes.buffer);
  bytes[0] = reply === null ? 0 : reply.status === "opened" ? 1 : reply.status === "accepted" ? 2 : reply.status === "committed" ? 3 : 4;
  view.setBigUint64(1, BigInt(owner), true);
  if (reply?.status === "accepted") view.setBigUint64(9, BigInt(reply.nextOffset), true);
  if (reply?.status === "committed") {
    view.setBigUint64(9, BigInt(reply.length), true);
    bytes.set(reply.hash, 17);
  }
  return bytes;
}

/** 🛂️ One bounded upload per mounted document on the existing Store worker. */
export class ShellOriginalUploads {
  private readonly entries = new Map<number, Entry>();

  open(worker: Worker, scope: Scope, length: number, mediaType: string, current: () => boolean): Uint8Array {
    if (!current()) return uploadFailure(5);
    for (const [owner, active] of this.entries) if (!active.current()) this.retire(owner, active);
    if (this.entries.size >= 16 || [...this.entries.values()].some(entry => entry.worker === worker && sameScope(entry.scope, scope))) return uploadFailure(6);
    if (sequence >= Number.MAX_SAFE_INTEGER) return uploadFailure(2);
    const owner = ++sequence;
    const operationId = "document-original-" + owner;
    const workerFailed = () => {
      entry.latest = { kind: "original-upload-reply", documentId: scope.documentId, clientInstanceId: scope.clientInstanceId, operationId, status: "failed" };
      entry.wake?.();
    };
    const receive = (event: MessageEvent) => {
      let response: BackboneWorkerResponse;
      const wire = event.data?.wire;
      if (!(wire instanceof Uint8Array)) return;
      try { response = decodeBackboneWorkerResponse(wire); } catch { return; }
      if (response.kind !== "original-upload-reply" || response.documentId !== scope.documentId
        || response.clientInstanceId !== scope.clientInstanceId || response.operationId !== operationId) return;
      if (!current()) { this.retire(owner, entry); return; }
      entry.latest = response;
      entry.wake?.();
    };
    const entry: Entry = { worker, scope, operationId, current, latest: null, receive, workerFailed };
    this.entries.set(owner, entry);
    worker.addEventListener("message", receive);
    worker.addEventListener("error", workerFailed);
    if (!this.send(entry, { kind: "original-upload-open", ...scope, operationId, length, mediaType })) {
      this.retire(owner, entry);
      return uploadFailure(2);
    }
    return encodeUploadReceipt(owner, null);
  }

  step(worker: Worker, scope: Scope, owner: number, action: Action): Uint8Array {
    const entry = this.entries.get(owner);
    if (!entry || entry.worker !== worker || !sameScope(entry.scope, scope)) return uploadFailure(5);
    if (!entry.current()) { this.retire(owner, entry); return uploadFailure(5); }
    if (action.kind === "poll" || terminal(entry.latest)) {
      const receipt = encodeUploadReceipt(owner, entry.latest);
      if (terminal(entry.latest)) this.retire(owner, entry);
      return receipt;
    }
    if (entry.latest === null && action.kind !== "cancel") return uploadFailure(6);
    entry.latest = null;
    const base = { ...entry.scope, operationId: entry.operationId };
    const request: Request = action.kind === "page" ? { kind: "original-upload-page", ...base, offset: action.offset, bytes: action.bytes }
      : { kind: action.kind === "cancel" ? "original-upload-cancel" : "original-upload-commit", ...base };
    if (!this.send(entry, request)) { this.retire(owner, entry); return uploadFailure(2); }
    return encodeUploadReceipt(owner, null);
  }

  async poll(worker: Worker, scope: Scope, owner: number): Promise<Uint8Array> {
    const entry = this.entries.get(owner);
    if (entry?.worker === worker && sameScope(entry.scope, scope) && entry.latest === null && entry.current() && !entry.wake) {
      await new Promise<void>(resolve => {
        const finish = () => { clearTimeout(timer); entry.wake = undefined; resolve(); };
        const timer = setTimeout(finish, 250);
        entry.wake = finish;
      });
    }
    return this.step(worker, scope, owner, { kind: "poll" });
  }

  dispose(): void { for (const [owner, entry] of this.entries) this.retire(owner, entry); }

  private send(entry: Entry, request: Request): boolean {
    try { entry.worker.postMessage({ wire: encodeBackboneWorkerRequest(request) }); return true; } catch { return false; }
  }

  private retire(owner: number, entry: Entry): void {
    this.entries.delete(owner);
    entry.wake?.();
    entry.worker.removeEventListener("message", entry.receive);
    entry.worker.removeEventListener("error", entry.workerFailed);
    if (!terminal(entry.latest)) this.send(entry, { kind: "original-upload-cancel", ...entry.scope, operationId: entry.operationId });
  }
}

/** 🗄️ Keeps an original on the hub of one mounted document, over the same upload a guest asks for. */
export function hubDocumentOriginalKeeper(worker: Worker, scope: Scope, current: () => boolean): DocumentOriginalKeeper {
  return {
    async keep(file, mediaType, { signal, progress }) {
      const uploads = new ShellOriginalUploads();
      try {
        const opening = uploads.open(worker, scope, file.size, mediaType, current);
        if (opening[0] === 5) throw new Error("document-original.upload-refused");
        const owner = Number(new DataView(opening.buffer, opening.byteOffset).getBigUint64(1, true));
        const settled = async (tag: number): Promise<Uint8Array> => {
          for (;;) {
            signal.throwIfAborted();
            const receipt = await uploads.poll(worker, scope, owner);
            if (receipt[0] === tag) return receipt;
            if (receipt[0] !== 0) throw new Error("document-original.upload-refused");
          }
        };
        await settled(1);
        for (let offset = 0; offset < file.size; offset += 16_384) {
          const bytes = Array.from(new Uint8Array(await file.slice(offset, offset + 16_384).arrayBuffer()));
          uploads.step(worker, scope, owner, { kind: "page", offset, bytes });
          await settled(2);
          progress(offset + bytes.length, file.size);
        }
        uploads.step(worker, scope, owner, { kind: "commit" });
        const committed = await settled(3);
        return Array.from(committed.subarray(17, 49), (byte) => byte.toString(16).padStart(2, "0")).join("");
      } finally {
        uploads.dispose();
      }
    },
  };
}
