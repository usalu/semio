/** 🛑️ Fixed witness-abandon request and terminal-empty receipt framing. */
export type WitnessAbandonKey = { readonly receiver: number; readonly operationId: string; readonly admissionGeneration: string; readonly requestId: string };
export type WitnessAbandonAction = "request" | "poll" | "ack";
export type WitnessAbandonStatus = "rejected" | "retry" | "pending" | "ready" | "acknowledged";
const requestMagic = new TextEncoder().encode("semio.witness-abandon.v1\0");
const responseMagic = new TextEncoder().encode("semio.witness-abandon-result.v1\0");
const acceptedMagic = new TextEncoder().encode("semio.witness-abandon-accepted.v1\0");
const settledMagic = new TextEncoder().encode("semio.witness-abandon-settle.v1\0");
const releaseMagic = new TextEncoder().encode("semio.witness-abandon-release.v1\0");
const actions: readonly WitnessAbandonAction[] = ["request", "poll", "ack"];
const statuses: readonly WitnessAbandonStatus[] = ["rejected", "retry", "pending", "ready", "acknowledged"];
function decimal(value: string): bigint { if (!/^(0|[1-9][0-9]{0,19})$/.test(value)) throw new Error("witness.abandon.identity"); const number = BigInt(value); if (number > 0xffffffffffffffffn) throw new Error("witness.abandon.identity"); return number; }
function encode<T extends string>(magic: Uint8Array, values: readonly T[], tag: T, action: WitnessAbandonAction, key: WitnessAbandonKey): Uint8Array {
 const code = values.indexOf(tag); if (code < 0 || !Number.isInteger(key.receiver) || key.receiver < 0 || key.receiver > 0xffffffff) throw new Error("witness.abandon.frame");
 const actionCode = actions.indexOf(action); if (actionCode < 0) throw new Error("witness.abandon.frame"); const out = new Uint8Array(magic.length + 30); out.set(magic); const body = new DataView(out.buffer, magic.length, 30); body.setUint8(0, code); body.setUint8(1, actionCode); body.setUint32(2, key.receiver, true); body.setBigUint64(6, decimal(key.operationId), true); body.setBigUint64(14, decimal(key.admissionGeneration), true); body.setBigUint64(22, decimal(key.requestId), true); return out;
}
function decode<T extends string>(magic: Uint8Array, values: readonly T[], bytes: Uint8Array): { readonly tag: T; readonly action: WitnessAbandonAction; readonly key: WitnessAbandonKey } | null {
 if (bytes.length !== magic.length + 30 || !magic.every((value, index) => bytes[index] === value)) return null;
 const body = new DataView(bytes.buffer, bytes.byteOffset + magic.length, 30), tag = values[body.getUint8(0)], action = actions[body.getUint8(1)]; if (tag === undefined || action === undefined) return null;
 return { tag, action, key: { receiver: body.getUint32(2, true), operationId: body.getBigUint64(6, true).toString(), admissionGeneration: body.getBigUint64(14, true).toString(), requestId: body.getBigUint64(22, true).toString() } };
}
/** 📤️ Encodes one bounded, exact-identity request. */
export function encodeWitnessAbandonRequest(action: WitnessAbandonAction, key: WitnessAbandonKey): Uint8Array { return encode(requestMagic, actions, action, action, key); }
/** 📥️ Decodes a closed request without coercing identity. */
export function decodeWitnessAbandonRequest(bytes: Uint8Array) { const result = decode(requestMagic, actions, bytes); return result?.tag === result?.action ? result : null; }
/** 📤️ Encodes one exact terminal-empty response. */
export function encodeWitnessAbandonResponse(status: WitnessAbandonStatus, action: WitnessAbandonAction, key: WitnessAbandonKey): Uint8Array { return encode(responseMagic, statuses, status, action, key); }
/** 📥️ Decodes a closed response without coercing identity. */
export function decodeWitnessAbandonResponse(bytes: Uint8Array) { return decode(responseMagic, statuses, bytes); }
/** ✅️ Confirms the exact action and outcome after the host accepts it. */
export function encodeWitnessAbandonAccepted(status: WitnessAbandonStatus, action: WitnessAbandonAction, key: WitnessAbandonKey): Uint8Array { return encode(acceptedMagic, statuses, status, action, key); }
/** 📥️ Decodes the closed accepted confirmation. */
export function decodeWitnessAbandonAccepted(bytes: Uint8Array) { return decode(acceptedMagic, statuses, bytes); }
/** 🏁️ Emits the exact outcome settled by the guest. */
export function encodeWitnessAbandonSettled(status: WitnessAbandonStatus, action: WitnessAbandonAction, key: WitnessAbandonKey): Uint8Array { return encode(settledMagic, statuses, status, action, key); }
/** 📥️ Decodes the exact guest-settled outcome. */
export function decodeWitnessAbandonSettled(bytes: Uint8Array) { return decode(settledMagic, statuses, bytes); }
/** ♻️ Requests paid release of the final settled exchange. */
export function encodeWitnessAbandonRelease(status: WitnessAbandonStatus, action: WitnessAbandonAction, key: WitnessAbandonKey): Uint8Array { return encode(releaseMagic, statuses, status, action, key); }
/** 📥️ Decodes the exact paid release request. */
export function decodeWitnessAbandonRelease(bytes: Uint8Array) { return decode(releaseMagic, statuses, bytes); }
