import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { join } from "node:path";
import { readLatestArchive } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🗄️backbone-storage/📜️event-log/🟦️.ts";
import { decodeDocumentArchiveBytes, encodeDocumentArchiveBytes } from "../../../../../../../🧰️framework/🔨️modules/🪢️wire-contracts/🟦️.ts";

const [eventLog, documentId, name] = process.argv.slice(2);
assert.ok(eventLog);
assert.match(documentId ?? "", /^[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}$/iu);
assert.match(name ?? "", /^[a-z0-9-]+$/u);
const bytes = readLatestArchive(eventLog, documentId!);
assert.ok(bytes && bytes.byteLength > 0);
const archive = decodeDocumentArchiveBytes(bytes);
assert.deepEqual(encodeDocumentArchiveBytes(archive), bytes);
const path = join(import.meta.dir, "🗑️generated", `${name}.semio-archive`);
await Bun.write(path, bytes);
console.log(JSON.stringify({ documentId, path, sha256: createHash("sha256").update(bytes).digest("hex"), bytes: bytes.byteLength, pack: archive.parent_pack.length, spr: archive.parent_spr.length, members: archive.members.length }));
