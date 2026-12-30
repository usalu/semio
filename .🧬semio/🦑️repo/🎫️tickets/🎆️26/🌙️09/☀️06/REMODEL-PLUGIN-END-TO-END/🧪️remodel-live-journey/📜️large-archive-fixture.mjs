/** 📎️ Produces a portable backup of an independently pinned historical Remodel capture. */
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { stagePortableArchiveBlobV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/📦️portable/🌐️browser/🟦️.ts";
import { BYTE_CONTENT_TREE } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️blob/🌳️closure/🧱️bytes/🟦️.ts";
import fixture from "./🧫️large-archive.json" with { type: "json" };

/** 🧳️ Wraps the exact stored document in the shared portable wire format. */
export async function makeLargeArchiveBackupV1() {
  const canonical = await readFile(join(import.meta.dir, "..", "🗑️generated", fixture.path));
  if (canonical.length !== fixture.bytes || createHash("sha256").update(canonical).digest("hex") !== fixture.sha256) {
    throw Error("The retained large reconstruction differs from its capture");
  }
  const portable = await stagePortableArchiveBlobV1(canonical, [], BYTE_CONTENT_TREE, async () => undefined, {
    signal: AbortSignal.timeout(10_000),
  });
  return { name: "large-reconstruction.semio-archive", mimeType: "application/octet-stream", buffer: Buffer.from(await portable.arrayBuffer()) };
}
