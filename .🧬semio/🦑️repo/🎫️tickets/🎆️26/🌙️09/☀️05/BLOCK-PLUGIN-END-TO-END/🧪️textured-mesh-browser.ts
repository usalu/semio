import { meshSurfaceTexturesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🧊️mesh-parts/🖼️texture-pixels.ts";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🧊️mesh-parts/🧪️tests/png-texture.json";

async function exportFixture() {
  const { width, height, pixels } = fixture;
  const canvas = new OffscreenCanvas(width, height);
  const context = canvas.getContext("2d");
  if (!context) throw Error("fixture image context unavailable");
  context.putImageData(new ImageData(Uint8ClampedArray.from(pixels), width, height), 0, 0);
  const png = await canvas.convertToBlob({ type: "image/png" });
  const image = new Uint8Array(await png.arrayBuffer());
  const source = meshSurfaceTexturesV1(new AbortController().signal)({
    document: {
      bufferViews: [{ buffer: 0, byteLength: image.length }],
      images: [{ bufferView: 0, mimeType: "image/png" }],
      textures: [{ source: 0, sampler: 0 }],
      samplers: [{ magFilter: 9728 }],
    },
    buffers: [image],
  });
  const texture = await source({ pbrMetallicRoughness: { baseColorTexture: { index: 0 } } });
  if (!texture) throw Error("missing authored texture");
  const sampled = new Float32Array(3);
  const rgba: number[] = [];
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
    texture.sample((x + 0.5) / width, (y + 0.5) / height, sampled);
    rgba.push(...[...sampled].map(value => value * 255), 255);
  }
  return rgba;
}
Object.assign(globalThis, { exportFixture });
