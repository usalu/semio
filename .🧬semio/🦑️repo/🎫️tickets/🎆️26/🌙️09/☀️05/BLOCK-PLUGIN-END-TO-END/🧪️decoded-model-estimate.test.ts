import { expect, test } from "bun:test";
import { BufferAttribute, BufferGeometry, DataTexture, Group, InterleavedBuffer, InterleavedBufferAttribute, Mesh, MeshStandardMaterial, ShaderMaterial, Texture } from "three";
import fixture from "./🔣️decoded-model-estimate.json";
import { estimateModelBytes } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/📦️model-cache/🧊️estimate/🟦️.ts";
import { Slices } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/⏱️slices/🟦️.ts";

function scene() {
  const vertices = new InterleavedBuffer(new Float32Array(fixture.vertexBufferBytes / Float32Array.BYTES_PER_ELEMENT), 6);
  const index = new Uint16Array(fixture.indexBufferBytes / Uint16Array.BYTES_PER_ELEMENT);
  const geometry = new BufferGeometry()
    .setAttribute("position", new InterleavedBufferAttribute(vertices, 3, 0))
    .setAttribute("normal", new InterleavedBufferAttribute(vertices, 3, 3))
    .setIndex(new BufferAttribute(index, 1));
  const map = new Texture({ width: fixture.textureSide, height: fixture.textureSide });
  const material = new MeshStandardMaterial({ map, roughnessMap: map });
  const root = new Group().add(new Mesh(geometry, material), new Mesh(geometry, material));
  return { root, geometry, material, map, measuredBuffers: vertices.array.buffer.byteLength + index.buffer.byteLength };
}

test("shares scene geometry, views and used texture within the estimate", async () => {
  const { root, measuredBuffers, map } = scene();
  const pixelBytes = map.image.width * map.image.height * fixture.bytesPerDecodedPixel;
  const expected = fixture.assembledObjectCount * fixture.objectCredit + fixture.geometryCredit + fixture.materialCredit
    + fixture.textureCredit + measuredBuffers + pixelBytes + fixture.generatedMipPixels * fixture.bytesPerDecodedPixel;
  await expect(estimateModelBytes([root, root], expected, new Slices())).resolves.toBe(expected);
  await expect(estimateModelBytes([root], expected - 1, new Slices())).resolves.toBe(Infinity);
});

test("reserves each actual mip level for a one-pixel-high texture", async () => {
  const { root, measuredBuffers, map } = scene();
  map.image = fixture.strip;
  const expected = fixture.assembledObjectCount * fixture.objectCredit + fixture.geometryCredit + fixture.materialCredit
    + fixture.textureCredit + measuredBuffers + (fixture.strip.width * fixture.strip.height + fixture.strip.generatedMipPixels) * fixture.bytesPerDecodedPixel;
  await expect(estimateModelBytes([root], expected, new Slices())).resolves.toBe(expected);
  await expect(estimateModelBytes([root], expected - 1, new Slices())).resolves.toBe(Infinity);
});

test("counts full shared backing storage and a separate mip exactly once", async () => {
  const { root, material, measuredBuffers } = scene();
  const backing = new Uint8Array(fixture.sharedPixelBufferBytes);
  const base = new DataTexture(backing.subarray(0, 64), 4, 4);
  const alternate = new DataTexture(backing.subarray(64), 4, 4);
  const mip = new Uint8Array(fixture.uniqueMipBufferBytes);
  base.mipmaps = [{ data: mip, width: 2, height: 2 }];
  alternate.mipmaps = base.mipmaps;
  material.map = base;
  material.roughnessMap = alternate;
  const expected = fixture.assembledObjectCount * fixture.objectCredit + fixture.geometryCredit + fixture.materialCredit
    + fixture.materialTextureCount * fixture.textureCredit + measuredBuffers + backing.buffer.byteLength + mip.buffer.byteLength;
  await expect(estimateModelBytes([root], expected, new Slices())).resolves.toBe(expected);
});

test("refuses a cache credit when the payload size cannot be established", async () => {
  const { root, geometry, material, map } = scene();
  const check = () => expect(estimateModelBytes([root], 65_536, new Slices())).resolves.toBe(Infinity);
  map.image = null;
  await check();
  map.image = { width: 16, height: 16 };
  root.children[0] = new Mesh(geometry, new ShaderMaterial());
  await check();
  root.children[0] = new Mesh(geometry, material);
  geometry.setAttribute("unsupported", { array: undefined } as never);
  await check();
  await expect(estimateModelBytes([root], NaN, new Slices())).resolves.toBe(Infinity);
});

test("bounds wide scene scanning so cancellation is honored", async () => {
  const root = new Group();
  for (let index = 0; index < 2048; index++) root.add(new Group());
  const controller = new AbortController();
  const cancelled = new Error("cancel estimate");
  class Interrupt extends Slices {
    override spent() { return true; }
    override async pause() { controller.abort(cancelled); await super.pause(); }
  }
  await expect(estimateModelBytes([root], 4 * 1024 * 1024, new Interrupt(controller.signal))).rejects.toBe(cancelled);
});
