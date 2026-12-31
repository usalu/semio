/** 📇️ TypeScript twin of the history head reader: finds the head a saved `.spr` currently carries without decoding any event. */

/** 🔏️ A BLAKE3 digest, supplied by the caller. */
export type HistoryHeadHash = (bytes: Uint8Array) => Uint8Array;

/** 📇️ What the last head record of a log is worth. A current one covers the first `edits` edits and `transitions` transitions. */
export type HistoryHead = { outcome: "absent" | "stale" | "corrupt" } | { outcome: "current"; state: Uint8Array; edits: number; transitions: number; laterEdits: number; laterTransitions: number };

export const HISTORY_HEADER_BYTES = 32;
export const HEAD_PREAMBLE_BYTES = 81;
export const REC_DOC = 0x01;
export const REC_COMMIT = 0x0c;
export const REC_EDIT = 0x04;
export const REC_COMPOSITION = 0x41;
export const REC_CONFLICT = 0x42;
export const REC_TRANSITION = 0x43;
export const REC_VIEWER = 0x45;
export const REC_HEAD = 0x46;

/** 🧮️ Advances an unfinalized CRC-32C state over one borrowed byte span. */
export function crc32cUpdate(crc: number, bytes: Uint8Array): number {
  for (const byte of bytes) {
    crc ^= byte;
    for (let bit = 0; bit < 8; bit++) crc = (crc >>> 1) ^ (crc & 1 ? 0x82f63b78 : 0);
  }
  return crc >>> 0;
}

/** 🧮️ CRC-32C of a frame's kind, flags and stored bytes. */
export function crc32c(bytes: Uint8Array): number {
  return (crc32cUpdate(0xffffffff, bytes) ^ 0xffffffff) >>> 0;
}

const equal = (left: Uint8Array, right: Uint8Array) => left.length === right.length && left.every((byte, index) => byte === right[index]);

const joined = (parts: Uint8Array[]) => {
  const out = new Uint8Array(parts.reduce((length, part) => length + part.length, 0));
  let offset = 0;
  for (const part of parts) {
    out.set(part, offset);
    offset += part.length;
  }
  return out;
};

/** 🎞️ One frame: `body length varint | kind | flags | payload | crc32c | back length`. */
function frameAt(bytes: Uint8Array, start: number): { kind: number; payload: Uint8Array; end: number } {
  let length = 0;
  let position = start;
  for (let scale = 1; ; scale *= 128) {
    if (position >= bytes.length) throw new Error("truncated history frame");
    const byte = bytes[position++]!;
    length += (byte & 127) * scale;
    if (byte < 128) break;
  }
  const end = position + length + 8;
  if (length < 2 || end > bytes.length) throw new Error("truncated history frame");
  const stored = new DataView(bytes.buffer, bytes.byteOffset + position + length, 4).getUint32(0, true);
  if (stored !== crc32c(bytes.subarray(position, position + length))) throw new Error("damaged history frame");
  return { kind: bytes[position]!, payload: bytes.subarray(position + 2, position + length), end };
}

/** 📇️ A head stays current while the records it covers are unchanged and no composition, conflict or viewer record follows it. */
export function historyHead(bytes: Uint8Array, hash: HistoryHeadHash): HistoryHead {
  if (bytes.length < HISTORY_HEADER_BYTES) return { outcome: "absent" };
  const frames: { start: number; kind: number; payload: Uint8Array; end: number }[] = [];
  for (let position = HISTORY_HEADER_BYTES; position < bytes.length; position = frames.at(-1)!.end) frames.push({ start: position, ...frameAt(bytes, position) });
  const found = frames.findLastIndex((frame) => frame.kind === REC_HEAD);
  if (found < 0) return { outcome: "absent" };
  const payload = frames[found]!.payload;
  const state = payload.subarray(HEAD_PREAMBLE_BYTES);
  if (payload.length < HEAD_PREAMBLE_BYTES || payload[0] !== 1 || !equal(payload.subarray(49, HEAD_PREAMBLE_BYTES), hash(state))) return { outcome: "corrupt" };
  const view = new DataView(payload.buffer, payload.byteOffset, HEAD_PREAMBLE_BYTES);
  const edits = Number(view.getBigUint64(1, true));
  const transitions = Number(view.getBigUint64(9, true));
  let chain = hash(bytes.subarray(0, HISTORY_HEADER_BYTES));
  let pending = [chain];
  const prefixes: Uint8Array[] = [];
  const covered: Uint8Array[] = [];
  const others: Uint8Array[] = [];
  let editCount = 0;
  let followed = false;
  for (const [index, frame] of frames.entries()) {
    if (frame.kind === REC_COMMIT) {
      chain = hash(joined(pending));
      pending = [chain];
      continue;
    }
    pending.push(hash(bytes.subarray(frame.start, frame.end)));
    if (frame.kind === REC_DOC) prefixes[0] = hash(joined(pending));
    else if (frame.kind === REC_EDIT) {
      editCount++;
      if (prefixes.length) prefixes[editCount] = hash(joined(pending));
    } else if (frame.kind === REC_TRANSITION) covered.push(hash(frame.payload));
    else if (frame.kind === REC_COMPOSITION || frame.kind === REC_CONFLICT || frame.kind === REC_VIEWER) {
      if (index > found) followed = true;
      else others.push(hash(frame.payload));
    }
  }
  const prefix = prefixes[edits];
  if (followed || !prefix || transitions > covered.length || !equal(payload.subarray(17, 49), hash(joined([prefix, ...covered.slice(0, transitions), ...others])))) return { outcome: "stale" };
  return { outcome: "current", state: state.slice(), edits, transitions, laterEdits: editCount - edits, laterTransitions: covered.length - transitions };
}

/** 📇️ The state of a current head: `fold version (u32 LE) | through (u64 LE) | revision [32] | position length (u64 LE) | position JSON | snapshot pack`. */
export function decodeHistoryHeadState(state: Uint8Array): { foldVersion: number; through: number; revision: Uint8Array; position: unknown; snapshot: Uint8Array } | null {
  if (state.length < 52) return null;
  const view = new DataView(state.buffer, state.byteOffset, 52);
  const length = view.getBigUint64(44, true);
  if (length > BigInt(state.length - 52)) return null;
  const end = 52 + Number(length);
  try {
    return { foldVersion: view.getUint32(0, true), through: Number(view.getBigUint64(4, true)), revision: state.slice(12, 44), position: JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(state.subarray(52, end))), snapshot: state.slice(end) };
  } catch {
    return null;
  }
}
