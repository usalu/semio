import {lstatSync, readdirSync} from "node:fs";
import {join} from "node:path";
import configuration from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🔣️.json" with {type: "json"};

/** 📐️ Applies the static-site size policy to the projected Pages checkout. */
export function pagesPayloadSize(sizes: Iterable<number>) {
  let bytes = 0;
  for (const size of sizes) bytes += size;
  return {bytes, limit: configuration.limits.siteBytes, withinLimit: bytes < configuration.limits.siteBytes};
}

/** 📦️ Requires the complete payload to fit the published Pages limit. */
export function verifyPagesPayload(sizes: Iterable<number>): number {
  const {bytes, limit, withinLimit} = pagesPayloadSize(sizes);
  if (!withinLimit) throw Error(`The Pages checkout would contain ${bytes} bytes. The static-site size limit is ${limit} bytes.`);
  return bytes;
}

/** 📂️ Walks one release path, omitting only the specified immediate entries. */
export function* pagesPayloadFiles(path: string, omitEntries?: ReadonlySet<string>): IterableIterator<number> {
  const entry = lstatSync(path);
  if (entry.isFile()) {
    yield entry.size;
    return;
  }
  if (!entry.isDirectory()) throw Error(`The Pages payload contains a nonregular entry ${path}`);
  for (const child of readdirSync(path)) {
    if (child !== ".git" && child !== ".DS_Store" && !omitEntries?.has(child)) yield* pagesPayloadFiles(join(path, child));
  }
}
