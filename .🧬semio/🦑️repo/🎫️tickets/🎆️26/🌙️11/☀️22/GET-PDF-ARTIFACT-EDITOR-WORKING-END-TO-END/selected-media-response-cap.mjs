import assert from "node:assert/strict";
import fs from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const { encodeAppFrame, decodeAppFrame } = await import(pathToFileURL(resolve(
  "🧰️framework/🔨️modules/🧾️app-channel/🎞️frame-codec/🟦️.ts"
)));
const rows = JSON.parse(await fs.readFile(new URL("🗑️generated/selected-media/descriptor.json", import.meta.url), "utf8"));
const maximum = (1n << 64n) - 1n;
const parent = "響".repeat(1365) + "a";
assert.equal(Buffer.byteLength(parent), 4096);
const handle = { app_instance_id: 4294967295, parent_document_id: parent, operation_id: maximum, base_revision: maximum, generation: maximum };
const samples = [];
for (const row of rows) {
  const descriptor = Array.from(Buffer.from(row.hex, "hex"));
  const body = {
    in_reply_to: BigInt(Number.MAX_SAFE_INTEGER),
    handle,
    state: "complete",
    applied_progress: BigInt(row.total),
    checkpoint_available: false,
    mime_type: "application/" + "x".repeat(116),
    total_bytes: BigInt(row.total),
    detail: "",
    descriptor,
  };
  const expected = { MediaExportStatus: body };
  const bytes = encodeAppFrame(expected);
  assert.deepEqual(decodeAppFrame(bytes), expected);
  assert.throws(() => decodeAppFrame(Uint8Array.from([...bytes, 0])));
  assert.ok(bytes.length <= 16_384, row.name);
  const expanded = Buffer.byteLength(JSON.stringify({ kind: "browser-actor-action-result", selectedMediaFrame: Array.from(bytes) }));
  assert.ok(expanded < 65_536, row.name);
  samples.push({ name: row.name, descriptor: descriptor.length, raw: bytes.length, json: expanded });
}
const maximumStatus = samples.at(-2);
assert.equal(maximumStatus?.name, "maximum-fields");
assert.equal(maximumStatus?.descriptor, 8229);
console.log(JSON.stringify({ roundTrips: samples.length, trailingRejections: samples.length, maximumStatus }));
