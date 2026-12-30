import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";

export async function readLargeBrepCarrier() {
  const law = JSON.parse(await readFile(new URL("./🔣️large-brep-source.json", import.meta.url), "utf8"));
  const largePack = await readFile("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧪️tests/🧫️fixtures/🧊️mutate-semio-brep/🎒️.pack.semio");
  assert.equal(largePack.length, law.packBytes);
  assert.equal(createHash("sha256").update(largePack).digest("hex"), law.packSha256);
  const claim = Buffer.from(law.sourceId, "utf8");
  const largeHeader = Buffer.alloc(13);
  largeHeader.write("SBRP"); largeHeader.set([1, 1, 2], 4);
  largeHeader.writeUInt16LE(claim.length, 7); largeHeader.writeUInt32LE(largePack.length, 9);
  const carrier = Buffer.concat([largeHeader, claim, largePack]);
  assert.equal(carrier.length, law.carrierBytes);
  assert.equal(createHash("sha256").update(carrier).digest("hex"), law.carrierSha256);
  return { carrier, hash: law.carrierSha256 as string };
}
