import { completeDrawingScan, runDrawingWork, type DrawingWork } from "../📖️drawing/🟦️.ts";

type DataUrlContents = Readonly<{ mimeType: string; bytes: Uint8Array }>;
type ByteProgress = (completed: number, total: number) => void;
const SOURCE_BATCH = 64 * 1024;

function* decodeBase64(payload: string, progress?: ByteProgress): Generator<void, Uint8Array> {
  const bytes = new Uint8Array(Math.floor(payload.length * 3 / 4));
  let remainder = "";
  let padded = false;
  let written = 0;
  for (let offset = 0; offset < payload.length;) {
    const end = Math.min(offset + SOURCE_BATCH, payload.length);
    const chunk = remainder + payload.slice(offset, end).replace(/[\t\n\f\r ]/g, "");
    const aligned = end === payload.length ? chunk.length : chunk.length - chunk.length % 4;
    if (aligned > 0) {
      if (padded) throw new DOMException("Invalid Base64 padding", "InvalidCharacterError");
      const encoded = chunk.slice(0, aligned);
      padded = encoded.endsWith("=");
      const decoded = atob(encoded);
      for (let index = 0; index < decoded.length; index++) bytes[written++] = decoded.charCodeAt(index);
    }
    remainder = chunk.slice(aligned);
    offset = end;
    progress?.(end, payload.length);
    yield;
  }
  return bytes.subarray(0, written);
}

function codePointEnd(source: string, end: number): number {
  if (end === source.length) return end;
  const previous = source.charCodeAt(end - 1);
  return previous >= 0xd800 && previous <= 0xdbff ? end - 1 : end;
}

function uriChunkEnd(payload: string, end: number): number {
  if (end === payload.length) return end;
  if (payload[end - 1] === "%") end--;
  else if (payload[end - 2] === "%") end -= 2;
  for (let trailing = 0; trailing < 3 && payload[end - 3] === "%" && /^%[89ab]/i.test(payload.slice(end, end + 2)); trailing++) end -= 3;
  return end;
}

function* encodeText(source: string, decodeUri: boolean, progress?: ByteProgress): Generator<void, Uint8Array> {
  const encoder = new TextEncoder();
  const encode = (chunk: string) => encoder.encode(decodeUri ? decodeURIComponent(chunk) : chunk);
  if (source.length <= SOURCE_BATCH) {
    const bytes = encode(source);
    if (source.length) progress?.(source.length, source.length);
    return bytes;
  }
  const parts: { bytes: Uint8Array; end: number }[] = [];
  let length = 0;
  const total = source.length * 2;
  for (let offset = 0; offset < source.length;) {
    const limit = Math.min(offset + SOURCE_BATCH, source.length);
    const end = codePointEnd(source, decodeUri ? uriChunkEnd(source, limit) : limit);
    const bytes = encode(source.slice(offset, end));
    parts.push({ bytes, end });
    length += bytes.length;
    offset = end;
    progress?.(end, total);
    yield;
  }
  const bytes = new Uint8Array(length);
  let written = 0;
  for (const part of parts) {
    bytes.set(part.bytes, written);
    written += part.bytes.length;
    progress?.(source.length + part.end, total);
    yield;
  }
  return bytes;
}

function* readDataUrl(dataUrl: string, progress?: ByteProgress): Generator<void, DataUrlContents> {
  const match = /^data:([^;,]*)((?:;[^;,]*)*),/.exec(dataUrl);
  if (!match) throw new Error("Image export did not produce a data URL");
  const payload = dataUrl.slice(match[0].length);
  const base64 = match[2]!.split(";").includes("base64");
  const bytes = yield* (base64 ? decodeBase64(payload, progress) : encodeText(payload, true, progress));
  return { mimeType: match[1]!, bytes };
}

/** 🔡️ Decodes the bytes and media type of a data URL. */
export function dataUrlBytes(dataUrl: string): DataUrlContents {
  return completeDrawingScan(readDataUrl(dataUrl));
}

/** 📦️ Decodes a large image without retaining an entire decoded string or blocking cancellation. */
export function dataUrlBytesCooperatively(dataUrl: string, work: DrawingWork, progress?: ByteProgress): Promise<DataUrlContents> {
  return runDrawingWork(readDataUrl(dataUrl, progress), work, 8);
}

/** 🖋️ Encodes original markup in bounded batches without splitting Unicode pairs. */
export function svgExportBytesCooperatively(svgMarkup: string, work: DrawingWork, progress?: ByteProgress): Promise<Uint8Array> {
  return runDrawingWork(encodeText(svgMarkup, false, progress), work, 8);
}
