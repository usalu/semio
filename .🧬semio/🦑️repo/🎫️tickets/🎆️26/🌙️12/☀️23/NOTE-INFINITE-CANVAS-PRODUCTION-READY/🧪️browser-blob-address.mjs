/** 🧱️ Checks the local blob backend against independent BLAKE3 content addresses. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";
import { blake3 } from "@noble/hashes/blake3.js";

const read = async name => JSON.parse(await readFile(new URL(name, import.meta.url), "utf8"));
const fixtures = await read("./🧫️browser-blob-address.json");
const validate = new Ajv().compile(await read("./🧬️browser-blob-address.schema.json"));
assert.ok(validate(fixtures), JSON.stringify(validate.errors));
const defaultSource = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";
const { createBrowserFolderEndpointV1, memoryBrowserFolderStoreV1 } = await import(pathToFileURL(resolve(process.argv[2] ?? defaultSource)));
const digest = value => Buffer.from(blake3(value)).toString("hex");
const requestPath = value => "/semio-blob?mediaType=application/octet-stream" + (value === undefined ? "" : "&hash=" + encodeURIComponent(value));
const original = Uint8Array.from(fixtures.original);
const alternate = Uint8Array.from(fixtures.alternate);
const errors = [];
for (const row of fixtures.cases) {
  try {
    const endpoint = createBrowserFolderEndpointV1(memoryBrowserFolderStoreV1(), () => {});
    const originalKey = digest(original);
    const bytes = row.payload === "original" ? original : row.payload === "alternate" ? alternate : new Uint8Array();
    const actualKey = digest(bytes);
    if (row.prefill) {
      assert.equal((await endpoint(requestPath(originalKey), { method: "PUT", body: original })).status, 200);
    }
    const supplied = { omitted: undefined, exact: actualKey, previous: originalKey, malformed: "" }[row.supplied];
    const reply = await endpoint(requestPath(supplied), { method: "PUT", body: bytes });
    const readback = await endpoint("/semio-blob/" + (row.prefill || row.supplied === "previous" ? originalKey : actualKey));
    const observed = { write: reply.status, addressed: reply.ok ? (await reply.json()).hash : null, read: readback.status,
      bytes: readback.ok ? [...new Uint8Array(await readback.arrayBuffer())] : [] };
    const expected = { write: row.write, addressed: row.write === 200 ? actualKey : null,
      read: row.read, bytes: row.read === 200 ? [...(row.prefill ? original : bytes)] : [] };
    assert.deepEqual(observed, expected, row.name);
  } catch (error) { errors.push(error); }
}
if (errors.length) throw new AggregateError(errors, "Browser blob content-addressing traces failed.");
console.log(fixtures.cases.length + " browser blob traces passed the independent BLAKE3 oracle.");
