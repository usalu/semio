import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, readdir } from "node:fs/promises";
import test from "node:test";
import pngjs from "pngjs";
import fixture from "./pages-photo-preview.json" with { type: "json" };

const plugin = new URL("../../../../../../../✏️s/🔌️plugins/🪵️sourcing/", import.meta.url);
const assets = new URL("🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🎬️demo/🔣️.json", plugin);
const catalogue = new URL("🧩️extensions/", plugin);
const { objects } = JSON.parse(await readFile(assets, "utf8"));
const definitions = await readdir(catalogue);

for (const sample of [fixture.keyboard, fixture.pointer]) test(sample.sample + " matches authored stock, photo and camera", async () => {
  const [presetId, photoId] = sample.sample.split("/");
  const object = objects.find(row => row.presetId === presetId);
  assert.ok(object);
  const photo = object.images.find(row => row.id === photoId);
  assert.ok(photo);
  assert.equal(photo.caption, sample.caption);
  assert.deepEqual(photo.camera.position, sample.position);
  if (sample.referenceId) assert.equal(photo.id, sample.referenceId);
  const [directory] = definitions.filter(path => path.endsWith(object.moduleId));
  assert.ok(directory);
  const definition = JSON.parse(await readFile(new URL(directory + "/🧬️typology/🔣️.json", catalogue), "utf8"));
  const { label } = definition.presets.find(row => row.id === presetId);
  assert.deepEqual(sample.stock, { "en-US": label.en, "de-DE": label.de });

  const prefix = "data:image/png;base64,";
  assert.ok(photo.media.uri.startsWith(prefix));
  const png = Buffer.from(photo.media.uri.slice(prefix.length), "base64");
  assert.equal(png.byteLength, photo.media.byteLength);
  assert.equal(createHash("sha256").update(png).digest("hex"), photo.media.sha256);
  const { width, height } = pngjs.PNG.sync.read(png);
  assert.deepEqual([width, height], [photo.width, photo.height]);
});
