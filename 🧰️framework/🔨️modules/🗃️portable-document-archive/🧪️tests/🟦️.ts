import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { decodePortableDocumentArchive, encodePortableDocumentArchiveParts } from "../🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("./📦️fixture.json", import.meta.url), "utf8"));
const bytes = (blob: Blob) => blob.arrayBuffer().then((value) => new Uint8Array(value));
test("portable carrier matches the independent little-endian fixture", async () => {
  const encoded = encodePortableDocumentArchiveParts(Uint8Array.from(fixture.archive), [{ reference: fixture.reference, bytes: new Blob([Uint8Array.from(fixture.payload)]) }]);
  const blob = new Blob(encoded.parts);
  assert.equal(blob.size, encoded.byteLength);
  assert.equal(Buffer.from(await bytes(blob)).toString("hex"), fixture.hex);
  const decoded = await decodePortableDocumentArchive(blob);
  assert.deepEqual([...decoded.archive], fixture.archive);
  assert.equal(decoded.files[0]?.reference, fixture.reference);
  assert.deepEqual([...(await bytes(decoded.files[0]!.bytes))], fixture.payload);
});
test("portable carrier rejects malformed extents, duplicate references and cancellation", async () => {
  const file = { reference: fixture.reference, bytes: new Blob([Uint8Array.from(fixture.payload)]) };
  assert.throws(() => encodePortableDocumentArchiveParts(Uint8Array.from(fixture.archive), [file, file]));
  assert.throws(() => encodePortableDocumentArchiveParts(Uint8Array.from(fixture.archive), [{ ...file, bytes: new Blob(["x"]) }]));
  const data = Buffer.from(fixture.hex, "hex");
  await assert.rejects(decodePortableDocumentArchive(new Blob([data.subarray(0, data.length - 1)])));
  await assert.rejects(decodePortableDocumentArchive(new Blob([data, new Uint8Array([0])])));
  const controller = new AbortController(); controller.abort();
  await assert.rejects(decodePortableDocumentArchive(new Blob([data]), { signal: controller.signal }));
});

test("empty carriers and reference aliases obey the schema", async () => {
  const archive = Uint8Array.from(fixture.archive);
  const empty = encodePortableDocumentArchiveParts(archive, []);
  assert.deepEqual((await decodePortableDocumentArchive(new Blob(empty.parts))).files, []);
  const file = { reference: fixture.reference, bytes: new Blob([Uint8Array.from(fixture.payload)]) };
  assert.throws(() => encodePortableDocumentArchiveParts(archive, [file, { reference: fixture.reference.replace(":3b", ":4b"), bytes: new Blob(["1234"]) }]));
  assert.throws(() => encodePortableDocumentArchiveParts(archive, [{ ...file, reference: fixture.reference.replace(":3b", ":03b") }]));
});

test("nested archive reads report chunks and stop before the next chunk on cancellation", async () => {
  const archive = new Uint8Array(2 * 1024 * 1024 + 19); archive[0] = 1; archive[archive.length - 1] = 239;
  const framed = encodePortableDocumentArchiveParts(archive, []);
  const blob = new Blob(framed.parts);
  const seen: number[] = [];
  const decoded = await decodePortableDocumentArchive(blob, { progress: (completed) => seen.push(completed) });
  assert.deepEqual(decoded.archive, archive);
  assert.ok(seen.filter((completed) => completed > 13 && completed < 13 + archive.length).length >= 2);
  const controller = new AbortController(); const interrupted: number[] = [];
  await assert.rejects(decodePortableDocumentArchive(blob, { signal: controller.signal, progress: (completed) => {
    interrupted.push(completed); if (completed > 13) controller.abort();
  } }));
  assert.equal(interrupted.filter((completed) => completed > 13).length, 1);
});

test("oversized declared file extent is rejected before slicing", async () => {
  const data = Uint8Array.from(Buffer.from(fixture.hex, "hex"));
  new DataView(data.buffer).setUint32(data.length - 7, 128 * 1024 * 1024 + 1, true);
  await assert.rejects(decodePortableDocumentArchive(new Blob([data])));
});

test("portable carrier rejects a BOM-prefixed reference", async () => {
  await assert.rejects(decodePortableDocumentArchive(new Blob([Buffer.from(fixture.bomHex, "hex")])));
});
