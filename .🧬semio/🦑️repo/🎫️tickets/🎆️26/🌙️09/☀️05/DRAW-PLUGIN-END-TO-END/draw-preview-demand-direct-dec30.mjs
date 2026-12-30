import { readFile } from "node:fs/promises";
import { stripTypeScriptTypes } from "node:module";
import { runInNewContext } from "node:vm";
import assert from "node:assert/strict";
import test from "node:test";

const source = await readFile(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts", import.meta.url), "utf8");
const rows = JSON.parse(await readFile(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🖼️original-cap/🔣️preview-demand.json", import.meta.url), "utf8"));
const method = source.match(/  private outgrowsPreview\(layer: CanvasLayerRecord\): boolean \{[\s\S]*?\n  \}/)?.[0];
assert.ok(method, "production preview method present");
const javascript = stripTypeScriptTypes(method.replace("  private outgrowsPreview", "function outgrowsPreview"), { mode: "strip" });
const sideMethod = source.match(/  private neededSide\(layer: CanvasLayerRecord\): number \{[\s\S]*?\n  \}/)?.[0];
assert.ok(sideMethod, "production side method present");
const side = runInNewContext(`(${stripTypeScriptTypes(sideMethod.replace("  private neededSide", "function neededSide"), { mode: "strip" })})`);
const outgrows = runInNewContext(`(${javascript})`, { isDecodedImage: image => Boolean(image?.complete) && image.naturalWidth > 0 });
for (const row of rows) test(row.name, () => {
  const layer = { image: { src: "preview", width: row.width, height: row.height, crop: row.crop, originalWindow: row.originalWindow }, transform: row.transform };
  const context = { imageCache: new Map([["preview", { complete: true, naturalWidth: row.preview[0], naturalHeight: row.preview[1] }]]), failedImageSources: new Set(), camera: { zoom: 1 }, dpr: row.dpr ?? 1 };
  assert.equal(outgrows.call(context, layer), row.expectRead);
  if (row.expectedOriginalSide !== undefined) assert.equal(side.call(context, layer), row.expectedOriginalSide);
});
