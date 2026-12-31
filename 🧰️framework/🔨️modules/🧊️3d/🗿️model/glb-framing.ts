type Range = Readonly<{ from: number; to: number }>;

function* glbFraming(length: number): Generator<Range, boolean, Uint8Array> {
  if (!Number.isSafeInteger(length) || length < 24 || length > 0xffffffff) return false;
  const header = yield { from: 0, to: 20 };
  if (header.length !== 20) return false;
  let view = new DataView(header.buffer, header.byteOffset, header.byteLength);
  const json = 0x4e4f534a, bin = 0x004e4942;
  if (view.getUint32(0, true) !== 0x46546c67 || view.getUint32(4, true) !== 2 ||
      view.getUint32(8, true) !== length || view.getUint32(16, true) !== json) return false;
  const jsonSize = view.getUint32(12, true);
  if (!jsonSize || jsonSize % 4 !== 0 || jsonSize > length - 20) return false;
  let offset = 20 + jsonSize;
  let first = true;
  while (offset < length) {
    if (length - offset < 8) return false;
    const chunk = yield { from: offset, to: offset + 8 };
    if (chunk.length !== 8) return false;
    view = new DataView(chunk.buffer, chunk.byteOffset, chunk.byteLength);
    const size = view.getUint32(0, true), type = view.getUint32(4, true);
    if (size % 4 !== 0 || size > length - offset - 8 || type === json || (type === bin && !first)) return false;
    offset += size + 8;
    first = false;
  }
  return true;
}

/** 🧊️ Verifies GLB v2 container framing without decoding the model. */
export function hasGlbFraming(bytes: Uint8Array): boolean {
  const framing = glbFraming(bytes.length);
  let step = framing.next();
  while (!step.done) step = framing.next(bytes.subarray(step.value.from, step.value.to));
  return step.value;
}

/** 📖️ Verifies GLB v2 framing using small read windows around the headers. */
export async function hasGlbRangeFraming(length: number, read: (from: number, to: number) => Promise<Uint8Array>): Promise<boolean> {
  const framing = glbFraming(length);
  let step = framing.next(), offset = 0;
  let window: Uint8Array = new Uint8Array(0);
  while (!step.done) {
    const { from, to } = step.value;
    if (from < offset || to > offset + window.length) {
      offset = from;
      window = await read(from, Math.min(from + 4096, length));
    }
    step = framing.next(window.subarray(from - offset, to - offset));
  }
  return step.value;
}

/** 🧵️ Checks GLB headers while a contiguous stream passes, retaining at most one header. */
export function createGlbStreamFraming(length: number) {
  const framing = glbFraming(length);
  const header = new Uint8Array(20);
  let step = framing.next(), position = 0, filled = 0;
  return {
    append(bytes: Uint8Array) {
      const end = position + bytes.length;
      while (!step.done && step.value.from + filled < end) {
        const { from, to } = step.value;
        const start = from + filled;
        const count = Math.min(end, to) - start;
        header.set(bytes.subarray(start - position, start - position + count), filled);
        filled += count;
        if (from + filled === to) {
          step = framing.next(header.subarray(0, filled));
          filled = 0;
        }
      }
      position = end;
    },
    valid: () => position === length && step.done && step.value,
  };
}
