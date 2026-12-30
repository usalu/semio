/** 🗄️ File open import: slicing one opened file into wire chunks and the exact argument envelope each chunk is dispatched with.
 *
 * 🧱️ Child module of `🎠️kernel`; importers import this module directly, and the kernel package entry {@link ../📦️packages/🟦️typescript/🟦️.ts} lists its public names.
 */

import { GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES } from "../../⏱️trace/🧮️memory/🟦️.ts";

// #region 🎠️Kernel
//#region InvocationResponse
//#region 📤️FileOpenImport
/** 📥️ Bytes ONE import chunk may carry to the guest — TS twin of Rust `kernel::IMPORT_CHUNK_BYTES`.
 *
 * 🧊️ Derived from the guest's per-request contiguous ceiling, never a literal: an import's `payload`
 * crosses as ONE string and every guest hop that carries it asks for one contiguous block, so a whole
 * document sent as a single invocation asks the fixed guest heap for a block several times that
 * ceiling. Half the ceiling leaves the other half for the invocation envelope the chunk rides in. */
export const IMPORT_CHUNK_BYTES = GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES / 2;

/** 🔤️ The argument names one import chunk is dispatched with — TS twins of Rust
 * `kernel::IMPORT_ARGUMENT_*`. Declared beside the effect so no shell invents a second spelling of
 * the same envelope: the wgpu shell used to send `{json, payload}` in one unchunked invocation while
 * React sent `{payload, name, chunk, chunkCount}` per chunk, and a plugin could satisfy only one
 * (ticket 26/09/09/PROCEDURAL-3D-END-TO-END). */
export const IMPORT_ARGUMENT_PAYLOAD = "payload";
export const IMPORT_ARGUMENT_NAME = "name";
export const IMPORT_ARGUMENT_CHUNK = "chunk";
export const IMPORT_ARGUMENT_CHUNK_COUNT = "chunkCount";
export const IMPORT_ARGUMENT_INDEX = "index";
export const IMPORT_ARGUMENT_TOTAL = "total";

/** 🪪️ The framework-owned run field and control actions for reserved import chunks. */
export const IMPORT_ARGUMENT_RUN = "importRun";
export const BEGIN_FILE_IMPORT_STAGING_ACTION_ID = "beginFileImportStaging";
export const CANCEL_FILE_IMPORT_STAGING_ACTION_ID = "cancelFileImportStaging";

/** 📄️ One chunk of one opened file, positioned in its own run — TS twin of Rust `kernel::ImportChunk`. */
export type ImportChunk = { readonly payload: string; readonly chunk: number; readonly chunkCount: number };

/** 🧭️ UTF-8 chunk boundaries over the unchanged source string. */
export type ImportPayloadPlan = { readonly chunkCount: number; chunkAt(index: number): ImportChunk };

const IMPORT_SCAN_CODE_UNITS = 16 * IMPORT_CHUNK_BYTES;
const NON_ASCII = /[^\x00-\x7f]/u;

function surrogatePairAt(payload: string, index: number): boolean {
  const high = payload.charCodeAt(index);
  const low = payload.charCodeAt(index + 1);
  return high >= 0xd800 && high <= 0xdbff && low >= 0xdc00 && low <= 0xdfff;
}

/** 🍕️ Plans UTF-8 wire chunks in bounded scans without slicing out their payloads. An empty file still has one chunk. */
export function* planImportPayloadChunks(payload: string): Generator<void, ImportPayloadPlan, void> {
  const offsets = [0];
  let pageBytes = 0;
  let start = 0;
  while (payload.length > IMPORT_CHUNK_BYTES / 3 && start < payload.length) {
    let end = Math.min(start + IMPORT_SCAN_CODE_UNITS, payload.length);
    if (surrogatePairAt(payload, end - 1)) end++;

    if (!NON_ASCII.test(payload.slice(start, end))) {
      const firstBoundary = start + IMPORT_CHUNK_BYTES - pageBytes;
      for (let boundary = firstBoundary; boundary < end; boundary += IMPORT_CHUNK_BYTES) offsets.push(boundary);
      pageBytes = firstBoundary < end ? end - offsets[offsets.length - 1]! : pageBytes + end - start;
    } else {
      for (let index = start; index < end;) {
        const unit = payload.charCodeAt(index);
        const pair = unit >= 0xd800 && unit <= 0xdbff && surrogatePairAt(payload, index);
        const width = pair ? 4 : unit < 0x80 ? 1 : unit < 0x800 ? 2 : 3;
        if (pageBytes + width > IMPORT_CHUNK_BYTES) {
          offsets.push(index);
          pageBytes = 0;
        }
        pageBytes += width;
        index += pair ? 2 : 1;
      }
    }
    start = end;
    if (start < payload.length) yield;
  }

  return {
    chunkCount: offsets.length,
    chunkAt(index) {
      const start = offsets[index];
      if (start === undefined) throw new RangeError("Import chunk index is out of range");
      return { payload: payload.slice(start, offsets[index + 1]), chunk: index, chunkCount: offsets.length };
    },
  };
}

/** 📦️ Materializes the planned chunks for callers that need the complete list. */
export function importPayloadChunks(payload: string): readonly ImportChunk[] {
  const steps = planImportPayloadChunks(payload);
  let next = steps.next();
  while (!next.done) next = steps.next();
  const plan = next.value;
  return Array.from({ length: plan.chunkCount }, (_, index) => plan.chunkAt(index));
}

/** 🎒️ The arguments ONE import chunk is dispatched with — `fanOut` is present only when the picker
 * was opened with `multiple`, so a single-file pick's args stay byte-for-byte the pre-fan-out shape.
 * Twin of Rust `kernel::import_chunk_arguments`.
 *
 * 🔢️ `chunk`/`chunkCount`/`index`/`total` are exact integers: the guest decodes them as `u32` and
 * `FromValue`'s unsigned arm refuses a float outright. */
export function importChunkArguments(name: string, chunk: ImportChunk, fanOut?: { readonly index: number; readonly total: number }): Record<string, string | number> {
  const args: Record<string, string | number> = {
    [IMPORT_ARGUMENT_PAYLOAD]: chunk.payload,
    [IMPORT_ARGUMENT_NAME]: name,
    [IMPORT_ARGUMENT_CHUNK]: chunk.chunk,
    [IMPORT_ARGUMENT_CHUNK_COUNT]: chunk.chunkCount,
  };
  if (fanOut) {
    args[IMPORT_ARGUMENT_INDEX] = fanOut.index;
    args[IMPORT_ARGUMENT_TOTAL] = fanOut.total;
  }
  return args;
}

/** 🔢️ Carries the file-open envelope's natural numbers, a file answer's `size` included, into the guest's exact unsigned fields. */
export function importChunkWithIntegerCarriers(args: Readonly<Record<string, unknown>>, unsigned: (value: bigint) => unknown): Readonly<Record<string, unknown>> {
  if (typeof args[IMPORT_ARGUMENT_NAME] !== "string" || typeof args[IMPORT_ARGUMENT_PAYLOAD] !== "string" || !(IMPORT_ARGUMENT_CHUNK in args) || !(IMPORT_ARGUMENT_CHUNK_COUNT in args)) return args;
  const positions = [IMPORT_ARGUMENT_CHUNK, IMPORT_ARGUMENT_CHUNK_COUNT, IMPORT_ARGUMENT_INDEX, IMPORT_ARGUMENT_TOTAL, ...(typeof args.mediaType === "string" ? ["size"] : [])];
  const result = { ...args };
  for (const field of positions) {
    const value = result[field];
    if (typeof value === "number" && Number.isSafeInteger(value) && value >= 0) result[field] = unsigned(BigInt(value));
  }
  return result;
}
//#endregion 📤️FileOpenImport
//#endregion InvocationResponse
// #endregion 🎠️Kernel

/** 🪪️ The pick identity carried by begin, file, finish and abort actions. */
export const IMPORT_ARGUMENT_PICK_SEQUENCE = "pickSequence";
/** 🟢️ Begins a newly ordered pick for the owner. */
export const BEGIN_IMPORT_PICK_ACTION_ID = "importPickBegin";
/** 🏁️ Retires the matching completed pick. */
export const FINISH_IMPORT_PICK_ACTION_ID = "importPickFinish";

/** 🪪️ Owner-scoped admission for ordered picks and their late callbacks. */
export class PickLifecycle {
  private latest: bigint | undefined;
  private active = false;
  apply(kind: string, sequence: string): boolean {
    if (!/^(0|[1-9][0-9]{0,18})$/.test(sequence)) return false;
    const value = BigInt(sequence);
    if (kind === "begin" && (this.latest === undefined || value > this.latest)) { this.latest = value; this.active = true; return true; }
    if (this.active && this.latest === value) {
      if (kind === "file") return true;
      if (kind === "finish" || kind === "abort") { this.active = false; return true; }
    }
    return false;
  }
}
