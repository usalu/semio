/** 📦️ Streams a retained base64 data source through bounded worker pages. */
export interface InlineSource {
  readonly length: number;
  read(offset: number, length: number): Uint8Array;
}

export interface InlineDataInfo {
  readonly bodyOffset: number;
  readonly outputBytes: number;
}

const SOURCE_PAGE_BYTES = Math.ceil(16_384 / 3) * 4;
const ascii = new TextDecoder("utf-8", { fatal: true });

function read(source: InlineSource, offset: number, length: number): Uint8Array {
  const bytes = source.read(offset, length);
  if (bytes.length !== length) throw new Error("inline-source-short-read");
  return bytes;
}

/** 📏️ Reads only the bounded header and trailing padding before admission. */
export function inlineDataInfo(source: InlineSource, maximumBytes: number): InlineDataInfo {
  if (!Number.isSafeInteger(source.length) || source.length < 0) throw new Error("inline-source-length");
  const head = ascii.decode(read(source, 0, Math.min(source.length, 257)));
  const comma = head.indexOf(",");
  if (comma < 5 || !head.startsWith("data:") || !head.slice(5, comma).endsWith(";base64")) throw new Error("inline-source-header");
  const bodyOffset = comma + 1;
  const bodyLength = source.length - bodyOffset;
  if (bodyLength % 4 !== 0) throw new Error("inline-base64-length");
  const tail = bodyLength ? ascii.decode(read(source, source.length - 2, 2)) : "";
  const padding = Number(tail.endsWith("=")) + Number(tail.endsWith("=="));
  const outputBytes = bodyLength / 4 * 3 - padding;
  if (!Number.isSafeInteger(outputBytes) || outputBytes < 0 || outputBytes > maximumBytes) throw new Error("inline-source-capacity");
  return { bodyOffset, outputBytes };
}

/** 📄️ Yields validated pages; stopping iteration abandons only this consumer. */
export function* inlineDataPages(source: InlineSource, info: InlineDataInfo, pageBytes: number): Generator<Uint8Array<ArrayBuffer>> {
  if (pageBytes < 3) throw new Error("inline-page-capacity");
  let produced = 0;
  let carry = new Uint8Array(0);
  for (let offset = info.bodyOffset; offset < source.length;) {
    const encodedPage = Math.min(SOURCE_PAGE_BYTES, Math.ceil((pageBytes - carry.length) / 3) * 4);
    const length = Math.min(encodedPage, source.length - offset);
    const encoded = ascii.decode(read(source, offset, length));
    const last = offset + length === source.length;
    if (!last && encoded.includes("=")) throw new Error("inline-base64-padding");
    const decoded = atob(encoded);
    if (btoa(decoded) !== encoded) throw new Error("inline-base64-canonical");
    const combined = new Uint8Array(carry.length + decoded.length);
    combined.set(carry);
    for (let index = 0; index < decoded.length; index++) combined[carry.length + index] = decoded.charCodeAt(index);
    offset += length;
    if (combined.length >= pageBytes) {
      const page = combined.slice(0, pageBytes);
      carry = combined.slice(pageBytes);
      produced += page.length;
      yield page;
    } else carry = combined;
  }
  if (carry.length) { produced += carry.length; yield carry; }
  if (produced !== info.outputBytes) throw new Error("inline-source-length");
}
