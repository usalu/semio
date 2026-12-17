import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import Ajv from "ajv";
import sharp from "sharp";

const schema = JSON.parse(await readFile(join(import.meta.dir, "system-png-clipboard.schema.json"), "utf8"));
const fixture = JSON.parse(await readFile(join(import.meta.dir, "system-png-clipboard.fixture.json"), "utf8"));
const valid = new Ajv().compile(schema);
assert(valid(fixture.valid.fragment), JSON.stringify(valid.errors));
for (const row of fixture.refusals.filter((row: { id: string }) => row.id !== "truncated")) {
  assert(!valid({ ...fixture.valid.fragment, ...row.changes }), row.id);
}
const png = Buffer.from(fixture.valid.fragment.packBytes);
const decoded = await sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
assert.equal(decoded.info.width, fixture.valid.width);
assert.equal(decoded.info.height, fixture.valid.height);
assert.deepEqual([...decoded.data], fixture.valid.rgba);
await assert.rejects(() => sharp(Buffer.from(fixture.refusals.find((row: { id: string }) => row.id === "truncated").changes.packBytes)).raw().toBuffer());
console.log(`Schema and Sharp oracle passed: ${decoded.info.width}x${decoded.info.height}, ${png.length} PNG bytes`);
