/** 🧾️ Captured immutable text encoded lazily into the original media page interface. */
import type { OriginalMediaSource } from "./original-media-sender.ts";

export type OriginalTextSource = Readonly<{ kind: "text"; name: string; type: string; text: string }>;

const TEXT_CHUNK_UNITS = 2048;
const YIELD_CHUNKS = 16;

function chunkEnd(text: string, start: number): number {
  let end = Math.min(text.length, start + TEXT_CHUNK_UNITS);
  const last = text.charCodeAt(end - 1), next = text.charCodeAt(end);
  if (end < text.length && last >= 0xd800 && last <= 0xdbff && next >= 0xdc00 && next <= 0xdfff) end--;
  return end;
}

/** 📏️ Measures bounded UTF-8 chunks, then lends sequential byte pages without a full encoded copy. */
export async function openOriginalTextSource(
  input: OriginalTextSource, maximum: number, check: () => void,
): Promise<OriginalMediaSource> {
  const { name, type, text } = input;
  if (typeof text !== "string") throw Error("The original text source is invalid");
  if (text.length > maximum) throw Error("The selected media exceeds its admitted source extent");
  const encoder = new TextEncoder();
  let size = 0, count = 0;
  for (let start = 0; start < text.length;) {
    check();
    const end = chunkEnd(text, start);
    size += encoder.encode(text.slice(start, end)).length;
    if (size > maximum) throw Error("The selected media exceeds its admitted source extent");
    start = end;
    if (++count % YIELD_CHUNKS === 0) { await new Promise<void>(resolve => setTimeout(resolve, 0)); check(); }
  }
  check();
  let offset = 0, position = 0, pending = new Uint8Array(0), pendingOffset = 0, reading = false;
  return Object.freeze({ name, type, size, slice(start: number, end: number) {
    return { async arrayBuffer() {
      check();
      if (reading || start !== offset || !Number.isSafeInteger(end) || end < start || end > size || end - start > 4096) throw Error("The original text source read is not sequential and bounded");
      reading = true;
      try {
        const output = new Uint8Array(end - start);
        let written = 0;
        while (written < output.length) {
          check();
          if (pendingOffset === pending.length) {
            const next = chunkEnd(text, position);
            pending = encoder.encode(text.slice(position, next));
            pendingOffset = 0;
            position = next;
          }
          const count = Math.min(output.length - written, pending.length - pendingOffset);
          if (count === 0) throw Error("The original text source ended early");
          output.set(pending.subarray(pendingOffset, pendingOffset + count), written);
          written += count;
          pendingOffset += count;
        }
        offset = end;
        return output.buffer;
      } finally { reading = false; }
    } };
  } });
}
