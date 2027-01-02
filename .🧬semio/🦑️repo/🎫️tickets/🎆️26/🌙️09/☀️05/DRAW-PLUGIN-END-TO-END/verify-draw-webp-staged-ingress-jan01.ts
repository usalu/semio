import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import Ajv from "ajv";
import sharp from "sharp";

const [stage, commandPath, picturePixels, fixturePath] = process.argv.slice(2);
const staged = resolve(stage!, "tree", commandPath!);
const liveModel = resolve(picturePixels!);
Bun.plugin({
  name: "draw-staged-command-model",
  setup(builder) {
    builder.onResolve({ filter: /🖼️picture-pixels\/🟦️\.ts$/u }, ({ importer }) => importer === staged ? { path: liveModel } : undefined);
  },
});
const { DrawingImageImportJob, imageContentMime, imageImportSource } = await import(staged);
const schemaPath = resolve(staged, "../🧬️schema/🔣️.json");
const validate = new Ajv().compile(JSON.parse(await readFile(schemaPath, "utf8")));
const { rows } = JSON.parse(await readFile(fixturePath!, "utf8"));
for (const row of rows) {
  const encoded = Buffer.from(row.data);
  const payload = "data:image/webp;base64," + encoded.toString("base64");
  assert(validate({ payload }), JSON.stringify(validate.errors));
  assert.equal(imageContentMime(encoded.subarray(0, 12)), "image/webp");
  assert.equal(imageImportSource({ payload }).mime, "image/webp");
  const job = new DrawingImageImportJob({ payload });
  let prior = 0;
  let completed = false;
  for (let turn = 0; turn < 16; turn++) {
    const progress = job.advance();
    assert(progress.completed >= prior);
    prior = progress.completed;
    if (progress.done) {
      completed = true;
      break;
    }
  }
  assert(completed);
  const asset = job.result();
  assert(asset);
  assert.equal(asset.mediaType, "image/webp");
  assert.deepEqual([asset.width, asset.height], [row.width, row.height]);
  const normalized = await sharp(Buffer.from(asset.source.data, "base64")).autoOrient().ensureAlpha().raw().toBuffer();
  assert.deepEqual([...normalized], row.rgba);
  assert.throws(() => imageImportSource({ payload: "data:image/webp;base64," + encoded.subarray(0, 12).toString("base64") }));
}
assert.equal(imageContentMime(Buffer.from("RIFF\x1a\0\0\0WAVE", "binary")), undefined);
assert.equal(imageContentMime(Buffer.from([0xff, 0xd8, 0xff])), "image/jpeg");
assert.equal(imageContentMime(Buffer.from([0x89, 80, 78, 71, 13, 10, 26, 10])), "image/png");
assert.equal(validate({ payload: "data:image/gif;base64,R0lGODlhAQABAAAAACw=" }), false);
console.log("Staged Draw WebP ingress: 2 Sharp image cases, progress, schema, MIME and truncated input passed.");
