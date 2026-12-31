/** 💾️ Proves that the same authored mobile drawing survives a pinned reload. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";

function frameFingerprint({ width, height, rgba }) {
  assert(Number.isSafeInteger(width) && width > 0 && Number.isSafeInteger(height) && height > 0, "A rendered PNG needs positive dimensions");
  assert(rgba.byteLength === width * height * 4, "The PNG decoder must provide RGBA pixels");
  return { width, height, sha256: createHash("sha256").update(rgba).digest("hex") };
}

export async function verifyTouchPersistenceV1(draw, expectedLayers, { settle, reload }) {
  const before = frameFingerprint(await draw.exportPngFrame("touch-before-reload.png"));
  await settle();
  await reload();
  await draw.counts(expectedLayers.length);
  const reopened = JSON.parse(await draw.saved()).layers;
  assert.deepEqual(reopened, expectedLayers, "Reload must restore the exact authored touch geometry");
  const after = frameFingerprint(await draw.exportPngFrame("touch-after-reload.png"));
  assert.deepEqual(after, before, "Reload must preserve the exported touch drawing pixels and dimensions");
  return { layers: reopened.length, export: after };
}
