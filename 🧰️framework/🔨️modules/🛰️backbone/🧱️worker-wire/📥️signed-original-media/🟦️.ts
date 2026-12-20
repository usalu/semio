/** 🎟️ Exact scoped worker requests for a signed guest media loan. */
import { parseSignedOriginalMediaLoan, type SignedOriginalMediaLoan } from "../../../🌐️browser-bundle/🎯️action-handoff/original-media.ts";

export type SignedOriginalMediaWorkerFrame =
 | Readonly<{ kind: "begin"; name: string; mediaType: string; byteLength: number }>
 | Readonly<{ kind: "page"; index: number; bytes: readonly number[] }>
 | Readonly<{ kind: "complete" | "cancel" }>;
type SignedOriginalMediaWorkerOwner = Readonly<{ spaceId: string; documentId: string; clientInstanceId: string; requestId: string; issued: SignedOriginalMediaLoan }>;
export type SignedOriginalMediaWorkerRequest = SignedOriginalMediaWorkerOwner & (
 | Readonly<{ kind: "signed-original-media-open" | "signed-original-media-cancel" | "signed-original-media-cross"; frame?: SignedOriginalMediaWorkerFrame }>
 | Readonly<{ kind: "signed-original-media-applied" }>
);
export type SignedOriginalMediaWorkerReply = Readonly<{ kind: "signed-original-media-reply"; spaceId: string; documentId: string; clientInstanceId: string; requestId: string; status: "opened" | "cancel-pending" | "accepted" | "refused"; mutationCount: number; hostEffects: readonly (readonly number[])[]; historyPatches: readonly (readonly number[])[] }>;
const object = (v: unknown): Record<string, unknown> | null => v !== null && typeof v === "object" && !Array.isArray(v) ? v as Record<string, unknown> : null;
const fields = (v: Record<string, unknown>, keys: readonly string[]) => Object.keys(v).length === keys.length && keys.every(k => Object.hasOwn(v, k));
const text = (v: unknown): v is string => typeof v === "string" && v.length > 0 && [...v].length <= 256;
const bytes = (v: unknown, maximum: number): v is number[] => Array.isArray(v) && v.length > 0 && v.length <= maximum && v.every(x => Number.isInteger(x) && x >= 0 && x <= 255);
export function parseSignedOriginalMediaWorkerRequest(value: unknown): SignedOriginalMediaWorkerRequest {
 const r = object(value);
 if (!r || (r.kind !== "signed-original-media-open" && r.kind !== "signed-original-media-cancel" && r.kind !== "signed-original-media-cross" && r.kind !== "signed-original-media-applied") || !fields(r,["kind","spaceId","documentId","clientInstanceId","requestId","issued",...(r.kind === "signed-original-media-cross" ? ["frame"] : [])]) || !text(r.spaceId) || !text(r.documentId) || !text(r.clientInstanceId) || !text(r.requestId)) throw new Error("signed-original-media.worker-request");
 const issued = parseSignedOriginalMediaLoan(r.issued, r.documentId);
 const owner = { kind:r.kind, spaceId:r.spaceId, documentId:r.documentId, clientInstanceId:r.clientInstanceId, requestId:r.requestId, issued };
 if (r.kind === "signed-original-media-applied") return { ...owner, kind: r.kind };
 if (r.kind !== "signed-original-media-cross") return { ...owner, kind: r.kind };
 const frame = object(r.frame);
 if (frame?.kind === "begin" && fields(frame,["kind","name","mediaType","byteLength"]) && typeof frame.name === "string" && frame.name.length > 0 && frame.name.length <= 1024 && text(frame.mediaType) && typeof frame.byteLength === "number" && Number.isSafeInteger(frame.byteLength) && frame.byteLength > 0 && frame.byteLength <= issued.maximumFileBytes) return { ...owner, kind: "signed-original-media-cross", frame: { kind: "begin", name: frame.name, mediaType: frame.mediaType, byteLength: frame.byteLength } };
 if (frame?.kind === "page" && fields(frame,["kind","index","bytes"]) && typeof frame.index === "number" && Number.isSafeInteger(frame.index) && frame.index >= 0 && frame.index < Math.ceil(issued.maximumFileBytes / 4096) && bytes(frame.bytes,4096)) return { ...owner, kind: "signed-original-media-cross", frame: { kind: "page", index: frame.index, bytes: [...frame.bytes] } };
 if ((frame?.kind === "complete" || frame?.kind === "cancel") && fields(frame,["kind"])) return { ...owner, kind: "signed-original-media-cross", frame: { kind:frame.kind } };
 throw new Error("signed-original-media.worker-request");
}
export function parseSignedOriginalMediaWorkerReply(value: unknown): SignedOriginalMediaWorkerReply {
 const r=object(value); if(!r || !fields(r,["kind","spaceId","documentId","clientInstanceId","requestId","status","mutationCount","hostEffects","historyPatches"]) || r.kind!=="signed-original-media-reply" || !text(r.spaceId) || !text(r.documentId) || !text(r.clientInstanceId) || !text(r.requestId) || (r.status!=="opened" && r.status!=="cancel-pending" && r.status!=="accepted" && r.status!=="refused") || typeof r.mutationCount!=="number" || !Number.isInteger(r.mutationCount) || r.mutationCount<0 || r.mutationCount>4096 || !Array.isArray(r.hostEffects) || r.hostEffects.length>1 || !r.hostEffects.every(x=>bytes(x,3687424)) || !Array.isArray(r.historyPatches) || r.historyPatches.length>8 || !r.historyPatches.every(x=>bytes(x,262144))) throw new Error("signed-original-media.worker-reply");
 return {kind:r.kind,spaceId:r.spaceId,documentId:r.documentId,clientInstanceId:r.clientInstanceId,requestId:r.requestId,status:r.status,mutationCount:r.mutationCount,hostEffects:r.hostEffects,historyPatches:r.historyPatches};
}
