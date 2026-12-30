import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, resolve, join } from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";
import { assertFigurePhoto, assertFigureCapture, selectedViewerTexture } from "./🧪️viewer-photo-oracle.mjs";
test("the oracle accepts resized figure pixels and rejects another frame", async () => {
  const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../..");
  const samples = join(root, "✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🎁️samples");
  const manifest = JSON.parse(await readFile(join(samples, "🔣️.json"), "utf8"));
  const files = manifest.samples.find(sample => sample.id === "figure-photos").files;
  assert.equal(files.length, 24);
  const originals = await Promise.all(files.map(file => readFile(join(samples, "🖼️assets", file.path))));
  const reduced = await sharp(originals[5]).resize(128, 96).png().toBuffer();
  await assertFigurePhoto(reduced, originals, 5);
  await assert.rejects(() => assertFigurePhoto(reduced, originals, 6), /expected 6/);
});

test("the fixture identity rejects mismatched capture labels and opaque unrelated IDs", () => {
  assert.equal(assertFigureCapture("cam-5#picture", 5), 5);
  assert.throws(() => assertFigureCapture("cam-5#picture", 6), /capture label/);
  assert.throws(() => assertFigureCapture("cam-other#picture", 5), /figure/);
});

test("the selected picture is resolved through its own mesh content", () => {
  const attrs = {
    "data-instances-json": JSON.stringify([{ id: "cam-2#picture", selected: false, meshId: "other" }, { id: "cam-5#picture", selected: true, meshId: "right" }]),
    "data-meshes-json": JSON.stringify([{ id: "right", content: "payload" }]),
  };
  const host = { getAttribute: name => attrs[name], "__reactFiber$test": { return: { memoizedProps: { node: { world3d: { meshContent: new Map([["payload", { paintTextureBase64: "pixels" }]]) } } } } } };
  assert.deepEqual(selectedViewerTexture(host), { id: "cam-5#picture", texture: "pixels" });
  host["__reactFiber$test"].return.memoizedProps.node.world3d.meshContent.clear();
  assert.equal(selectedViewerTexture(host), null);
});
