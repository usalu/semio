import { test } from "node:test";
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { inspectTexturedObj, verifyObjTexturePair } from "./📜️obj-texture-gate.mjs";
const load = createRequire(import.meta.url), { zipSync, strToU8 } = load("fflate"), sharp = load("sharp");
const obj = "mtllib model.mtl\nv 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n";
async function fixture(edge, geometry = obj, material = "newmtl m\nmap_Kd texture.png\n") {
  const png = await sharp({ create: { width: edge, height: edge, channels: 3, background: "red" } }).png().toBuffer();
  return zipSync({ "model.obj": strToU8(geometry), "model.mtl": strToU8(material), "texture.png": new Uint8Array(png) });
}
test("OBJ archive and real PNG dimensions are checked against independent geometry", async () => {
  const original = await inspectTexturedObj(await fixture(2048));
  const resized = await inspectTexturedObj(await fixture(1024));
  assert.deepEqual(verifyObjTexturePair(original, resized, 1).resized, [1024, 1024]);
  assert.throws(() => verifyObjTexturePair(original, original, 1));
  assert.throws(() => verifyObjTexturePair(original, resized, 2));
  const changed = await inspectTexturedObj(await fixture(1024, obj.replace("v 1 0 0", "v 2 0 0")));
  assert.throws(() => verifyObjTexturePair(original, changed, 1));
  await assert.rejects(inspectTexturedObj(await fixture(1024, obj, "map_Kd missing.png\n")));
});
