/** 🏷️ PNG text-chunk embedding, beside the framework's ZIP writer that staffage archives use. No Node import: the browser downloads load this file; `./💾️file/🟦️.ts` streams the same bytes to a file.
 *
 * @see https://www.w3.org/TR/png/#11tEXt — PNG textual information
 */

import { crc32 } from "../../../../../../🧰️framework/🔨️modules/🗜️deflate/🎒️zip/🟦️.ts";

export { crc32, writeZip, zipEnding, zipRecord, type ZipEntry } from "../../../../../../🧰️framework/🔨️modules/🗜️deflate/🎒️zip/🟦️.ts";

const latin1 = (text: string): Uint8Array => Uint8Array.from(text, (c) => c.charCodeAt(0) & 0xff);

/** 🏷️ Inserts `tEXt` chunks (Latin-1 keyword and text, non-Latin characters degrade to `?`) after the IHDR chunk of a PNG. */
export function withPngText(png: Uint8Array, entries: Readonly<Record<string, string>>): Uint8Array {
  const chunks = Object.entries(entries).map(([keyword, text]) => {
    const body = new Uint8Array([...latin1(keyword), 0, ...latin1(text.replace(/[^\x20-\xff]/gu, "?"))]);
    const chunk = new Uint8Array(12 + body.length);
    const view = new DataView(chunk.buffer);
    view.setUint32(0, body.length);
    chunk.set(latin1("tEXt"), 4);
    chunk.set(body, 8);
    view.setUint32(8 + body.length, crc32(chunk.subarray(4, 8 + body.length)));
    return chunk;
  });
  const afterIhdr = 8 + 12 + new DataView(png.buffer, png.byteOffset).getUint32(8);
  const out = new Uint8Array(png.length + chunks.reduce((sum, chunk) => sum + chunk.length, 0));
  out.set(png.subarray(0, afterIhdr), 0);
  let at = afterIhdr;
  for (const chunk of chunks) {
    out.set(chunk, at);
    at += chunk.length;
  }
  out.set(png.subarray(afterIhdr), at);
  return out;
}
