import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { unzipSync } from "fflate";
import { readCrbx, writeCrbx } from "../../../../../../../✏️s/🔌️plugins/📑️tender/formats/sia-archive.ts";
import { extractAttachment, listAttachments, repackAttachments } from "../../../../../../../✏️s/🔌️plugins/📑️tender/formats/sia-attachments.ts";
import { preserveSia } from "../../../../../../../✏️s/🔌️plugins/📑️tender/formats/preserve-sia.ts";

const exchange = new URL("../../../../../../../✏️s/🔌️plugins/📑️tender/🗿️artifacts/", import.meta.url);
const fixture = JSON.parse(readFileSync(new URL("sia/🧪️tests/position-attachments.json", exchange)));
const tender = JSON.parse(readFileSync(new URL("🧪️exchange/sia-basic.expected.json", exchange)));
const row = tender.items.filter(({ kind }) => kind === "item")[fixture.position];
Object.assign(row, { id: fixture.id, code: fixture.code });
const directory = process.argv[3];
const edit = { quantity: fixture.editedQuantity, price: fixture.editedPrice };
const expected = { ...tender, items: tender.items.map((item) => item === row ? { ...item, ...edit } : item) };
const contents = Uint8Array.from(fixture.bytes);

function checkZip(bytes) {
  const members = unzipSync(bytes);
  const primary = Object.keys(members).find((key) => /\.e1s$/iu.test(key));
  const sha256 = (value) => createHash("sha256").update(value).digest("hex");
  const metadata = JSON.parse(new TextDecoder().decode(members[fixture.member]));
  assert.deepEqual(metadata, {
    schema: fixture.schema,
    e1s: sha256(members[primary]),
    links: [{ name: fixture.attachment, id: fixture.id, code: fixture.code, sha256: sha256(contents) }],
  });
  assert.deepEqual(members[fixture.attachment], contents);
  return metadata;
}

function rawMember(bytes, name) {
  let footer = bytes.length - 22;
  while (footer >= 0 && (bytes.readUInt32LE(footer) !== 0x06054b50 || footer + 22 + bytes.readUInt16LE(footer + 20) !== bytes.length)) footer--;
  assert.ok(footer >= 0, "ZIP footer");
  for (let offset = bytes.readUInt32LE(footer + 16); offset < footer;) {
    const nameEnd = offset + 46 + bytes.readUInt16LE(offset + 28);
    const end = nameEnd + bytes.readUInt16LE(offset + 30) + bytes.readUInt16LE(offset + 32);
    if (bytes.toString("utf8", offset + 46, nameEnd) === name) {
      const start = bytes.readUInt32LE(offset + 42);
      const content = start + 30 + bytes.readUInt16LE(start + 26) + bytes.readUInt16LE(start + 28);
      const local = bytes.subarray(start, content + bytes.readUInt32LE(offset + 20));
      const central = Buffer.from(bytes.subarray(offset, end));
      central.writeUInt32LE(0, 42);
      return { local, central };
    }
    offset = end;
  }
  assert.fail("missing raw ZIP member " + name);
}

if (process.argv[2] === "prepare") {
  const input = await repackAttachments(writeCrbx(tender), [], [{ name: fixture.attachment, bytes: contents, position: fixture.position }]);
  checkZip(input);
  writeFileSync(join(directory, "browser.crbx"), input);
} else {
  assert.equal(process.argv[2], "verify");
  const original = readFileSync(join(directory, "browser.crbx"));
  const previous = checkZip(original);
  const browserEdited = readFileSync(join(directory, "browser-edited.crbx"));
  assert.deepEqual(rawMember(browserEdited, fixture.attachment), rawMember(original, fixture.attachment));
  for (const name of ["browser-edited.crbx", "rust-edited.crbx"]) {
    const bytes = readFileSync(join(directory, name));
    const updated = checkZip(bytes);
    assert.notEqual(updated.e1s, previous.e1s);
    assert.deepEqual(updated.links, previous.links);
    const document = await readCrbx(bytes);
    assert.deepEqual(document, expected);
    assert.deepEqual(await listAttachments(bytes), [
      { name: fixture.attachment, size: contents.length, codes: [fixture.code], context: fixture.code + " · " + row.title },
    ]);
    assert.deepEqual(await extractAttachment(bytes, fixture.attachment), contents);
    const nextEdit = { ...document, items: document.items.map((item) => item.id === fixture.id ? { ...item, price: 99.95 } : item) };
    const published = await preserveSia(bytes, nextEdit);
    assert.deepEqual(await readCrbx(published), nextEdit);
    assert.deepEqual(checkZip(published).links, previous.links);
    assert.deepEqual(await listAttachments(published), await listAttachments(bytes));
  }
}
