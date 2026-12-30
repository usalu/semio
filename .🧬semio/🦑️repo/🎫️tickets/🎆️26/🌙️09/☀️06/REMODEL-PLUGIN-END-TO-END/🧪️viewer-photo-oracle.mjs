import assert from "node:assert/strict";
import sharp from "sharp";
const pixels = bytes => sharp(bytes).resize(32, 24, { fit: "fill" }).removeAlpha().raw().toBuffer();
const distance = (a, b) => a.reduce((sum, value, index) => sum + Math.abs(value - b[index]), 0) / a.length;
/** 🖼️ Independently checks a rendered figure thumbnail against its labelled source and all alternatives. */
export async function assertFigurePhoto(texture, originals, index) {
  assert.ok(Number.isInteger(index) && index >= 0 && index < originals.length, "invalid figure frame index");
  const actual = await pixels(texture);
  const reference = await Promise.all(originals.map(pixels));
  const scores = reference.map(image => distance(actual, image));
  const nearest = scores.indexOf(Math.min(...scores));
  assert.equal(nearest, index, "rendered photo matches frame " + nearest + ", expected " + index + " (error " + scores[index].toFixed(2) + ")");
  assert.ok(scores[index] < 5, "rendered frame " + index + " differs from original (error " + scores[index].toFixed(2) + ")");
  return { frame: index, meanAbsoluteError: scores[index] };
}

/** 🧭️ Checks the controlled single-stream solver fixture identity independently of the Viewer label. */
export function assertFigureCapture(pictureId, labelledFrame) {
  const match = /^cam-(0|[1-9][0-9]*)#picture$/.exec(pictureId);
  assert.ok(match, "the cold oracle requires a figure single-stream camera ID");
  const frame = Number(match[1]);
  assert.ok(Number.isSafeInteger(frame) && frame < 24, "figure camera index is out of range");
  assert.equal(labelledFrame, frame, "Viewer capture label differs from the controlled solver identity");
  return frame;
}
/** 🧵️ Reads the selected picture from the mounted renderer's assembled mesh-content map. */
export function selectedViewerTexture(host) {
  const nodes = JSON.parse(host.getAttribute("data-instances-json") || "[]");
  const meshes = JSON.parse(host.getAttribute("data-meshes-json") || "[]");
  const picture = nodes.find(node => node.selected && node.id?.endsWith("#picture"));
  const mesh = picture && meshes.find(item => item.id === picture.meshId);
  const fiberKey = Object.keys(host).find(key => key.startsWith("__reactFiber$"));
  let fiber = fiberKey && host[fiberKey];
  for (let depth = 0; fiber && depth < 80; depth++, fiber = fiber.return) {
    const content = fiber.memoizedProps?.node?.world3d?.meshContent;
    if (content instanceof Map && mesh?.content) {
      const body = content.get(mesh.content);
      const texture = body?.paintTextureBase64 ?? body?.data?.paintTextureBase64;
      if (typeof texture === "string") return { id: picture.id, texture };
    }
  }
  return null;
}
