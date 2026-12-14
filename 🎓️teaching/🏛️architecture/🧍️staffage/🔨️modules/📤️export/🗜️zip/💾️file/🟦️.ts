/** 💾️ Streams a ZIP archive to a file (Node only): the bytes of `writeZip` of `../🟦️.ts`, one member in memory at a time.
 *
 * @see ../🟦️.ts — the in-memory writer, shared with the browser
 */
import { createHash } from "node:crypto";
import { open } from "node:fs/promises";
import { type ZipEntry, zipEnding, zipRecord } from "../🟦️.ts";

/** 🌊️ Streams the same archive as {@link writeZip} to `path`, one member in memory at a time, and returns its length and sha-256; `entries` may produce each member (and drop its source) when it is asked for. */
export async function writeZipFile(path: string, entries: AsyncIterable<ZipEntry>, comment = ""): Promise<{ readonly bytes: number; readonly sha256: string }> {
  const handle = await open(path, "w");
  const hash = createHash("sha256");
  const central: Uint8Array[] = [];
  let offset = 0;
  let count = 0;
  const put = async (part: Uint8Array): Promise<void> => {
    await handle.write(part);
    hash.update(part);
    offset += part.length;
  };
  try {
    for await (const entry of entries) {
      const { local, directory } = zipRecord(entry, offset);
      await put(local);
      await put(entry.bytes);
      central.push(directory);
      count += 1;
    }
    const start = offset;
    for (const part of central) await put(part);
    await put(zipEnding(count, offset - start, start, comment));
  } finally {
    await handle.close();
  }
  return { bytes: offset, sha256: hash.digest("hex") };
}
