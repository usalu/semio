import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { decodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";

for (const path of process.argv.slice(2)) {
  const archive = decodeDocumentArchiveBytes(readFileSync(path));
  const fields = Object.fromEntries(Object.entries({pack: archive.parent_pack, spr: archive.parent_spr}).map(([key, value]) => {
    const bytes = Buffer.from(value);
    return [key, {bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex"), kindMarker: bytes.indexOf("handle-kind-6")}];
  }));
  assert.ok(archive.parent_pack.length > 0);
  console.log(JSON.stringify({ path, ...fields, members: archive.members.length }));
}
