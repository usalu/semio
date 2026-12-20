/** 📤️ The signed guest upload retains the session’s existing Store and socket authority. */
import { originalUploadRequest, type OriginalUploadReplySink } from "../../📤️original-upload/🟦️.ts";
import type { ReservationHub } from "../🧩️hub/🟦️.ts";
import type { ReservationSession } from "../🗃️state/🟦️.ts";
import type { BrowserActorChildValue } from "@semio-tech/framework-plugin/browser-bundle/child";
import type { BackboneWorkerResponse } from "@semio-tech/framework/backbone";

type Reply = Extract<BackboneWorkerResponse, { kind: "original-upload-reply" }>;
type Entry = { owner: bigint; operationId: string; clientInstanceId: string; documentId: string; bindingGeneration: bigint; child: object; latest: Reply | null; sink: OriginalUploadReplySink };
let nextOwner = 0n;
const object = (v: unknown): Record<string, unknown> | null => v !== null && typeof v === "object" && !Array.isArray(v) ? v as Record<string, unknown> : null;
const natural = (v: unknown): number | null => { const n = typeof v === "bigint" ? Number(v) : v; return typeof n === "number" && Number.isSafeInteger(n) && n >= 0 ? n : null; };
const ownerValue = (v: unknown): bigint | null => typeof v === "bigint" && v >= 0n && v <= 0xffffffffffffffffn ? v : typeof v === "number" && Number.isSafeInteger(v) && v >= 0 ? BigInt(v) : null;
function receipt(owner: bigint, reply: Reply | null): Uint8Array {
 if (reply?.status === "failed") return Uint8Array.of(5, 2);
 const result = new Uint8Array(reply?.status === "committed" ? 49 : reply?.status === "accepted" ? 17 : 9), view = new DataView(result.buffer);
 result[0] = reply === null ? 0 : reply.status === "opened" ? 1 : reply.status === "accepted" ? 2 : reply.status === "committed" ? 3 : 4;
 view.setBigUint64(1, owner, true);
 if (reply?.status === "accepted") view.setBigUint64(9, BigInt(reply.nextOffset), true);
 if (reply?.status === "committed") { view.setBigUint64(9, BigInt(reply.length), true); result.set(reply.hash, 17); }
 return result;
}
const failure = (code: number) => Uint8Array.of(5, code);

declare module "../🧩️hub/🟦️.ts" { interface ReservationCollaborators { uploads: ReservationOriginalUploads } }
/** 🧵️ Completes each guest Host request using one exact actor-owned upload slot. */
export class ReservationOriginalUploads {
 private readonly session: ReservationSession; private entry: Entry | null = null;
 private readonly hub: ReservationHub;
 constructor(hub: ReservationHub) {this.hub=hub; this.session = hub.session; this.session.abort.signal.addEventListener("abort", () => this.cancel(), { once: true }); }
 private sameBinding(entry: Entry): boolean { return this.session.child === entry.child && this.session.documentBindingGeneration === entry.bindingGeneration && this.session.artifact.openClientInstanceId === entry.clientInstanceId && this.session.scope.documentId === entry.documentId; }
 private valid(entry: Entry): boolean { return !this.session.closed && !this.session.abort.signal.aborted && this.sameBinding(entry); }
 private scope(entry: Entry) { return { ...this.session.scope, clientInstanceId: entry.clientInstanceId, operationId: entry.operationId }; }
 private cancel(): void { const entry = this.entry; if (!entry) return; this.entry = null; originalUploadRequest({ kind: "original-upload-cancel", ...this.scope(entry) }, entry.sink); }
 async handle(raw: BrowserActorChildValue, retiring = false): Promise<BrowserActorChildValue | null> {
  const effect = object(raw); if (!effect || typeof effect.tag !== "string" || !effect.tag.startsWith("document-original-upload-")) return null;
  const data = object(effect.val), req = ownerValue(data?.req); if (!data || req === null) throw new Error("signed-original-upload.invalid-request");
  if (retiring && effect.tag !== "document-original-upload-poll" && effect.tag !== "document-original-upload-cancel") throw new Error("signed-original-upload.retirement-refused");
  if (!retiring) {
   this.hub.backbone.assertDocumentOwnerCurrent();
   if (this.session.documentBinding === null || !this.session.documentBackboneReady) throw new Error("signed-original-upload.document-unavailable");
  }
  let result: Uint8Array;
  if (effect.tag === "document-original-upload-open") {
   const length = natural(data.length), clientInstanceId = this.session.artifact.openClientInstanceId, child = this.session.child;
   if (this.entry || !clientInstanceId || !child || data.documentId !== this.session.scope.documentId || length === null || length < 1 || typeof data.mediaType !== "string" || nextOwner === 0xffffffffffffffffn) result = failure(5);
   else {
    const owner = ++nextOwner, operationId = "signed-original-" + owner.toString(), entry: Entry = { owner, operationId, clientInstanceId, documentId: this.session.scope.documentId, child, bindingGeneration: this.session.documentBindingGeneration, latest: null, sink: () => {} };
    entry.sink = response => { if (this.entry === entry) entry.latest = response; }; this.entry = entry;
    originalUploadRequest({ kind: "original-upload-open", ...this.scope(entry), length, mediaType: data.mediaType }, entry.sink); result = receipt(owner, entry.latest);
    if (entry.latest?.status === "failed") this.entry = null;
   }
  } else {
   const entry = this.entry, id = ownerValue(data.owner);
   if (!entry || !(retiring ? this.sameBinding(entry) : this.valid(entry)) || id !== entry.owner) result = failure(5);
   else {
    const latest = entry.latest;
    if (effect.tag === "document-original-upload-poll") {
     if (latest === null) await new Promise<void>(resolve => setTimeout(resolve, 20));
     result = receipt(entry.owner, entry.latest);
     if (entry.latest?.status === "failed" || entry.latest?.status === "closed" || entry.latest?.status === "committed") this.entry = null;
    } else if (latest === null && effect.tag !== "document-original-upload-cancel") result = failure(6);
    else if (latest?.status === "failed" || latest?.status === "closed" || latest?.status === "committed") { result = receipt(entry.owner, latest); this.entry = null; }
    else if (effect.tag === "document-original-upload-page") {
     const offset = natural(data.offset), bytes = data.bytes instanceof Uint8Array ? data.bytes : Array.isArray(data.bytes) && data.bytes.every(v => Number.isInteger(v) && v >= 0 && v <= 255) ? Uint8Array.from(data.bytes) : null;
     if (offset === null || !bytes || bytes.length < 1 || bytes.length > 16384) result = failure(8);
     else { entry.latest = null; originalUploadRequest({ kind: "original-upload-page", ...this.scope(entry), offset, bytes: Array.from(bytes) }, entry.sink); result = receipt(entry.owner, entry.latest); }
    } else if (effect.tag === "document-original-upload-commit" || effect.tag === "document-original-upload-cancel") {
     entry.latest = null; originalUploadRequest({ kind: effect.tag === "document-original-upload-commit" ? "original-upload-commit" : "original-upload-cancel", ...this.scope(entry) }, entry.sink); result = receipt(entry.owner, entry.latest);
    } else throw new Error("signed-original-upload.invalid-effect");
   }
  }
  if (this.entry?.latest && (this.entry.latest.status === "committed" || this.entry.latest.status === "closed" || this.entry.latest.status === "failed") && (result[0] === 3 || result[0] === 4 || result[0] === 5)) this.entry = null;
  return { tag: "document-original-completed", val: { req, outcome: { tag: "ok", val: result } } } as BrowserActorChildValue;
 }
}
