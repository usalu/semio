//! 🧪️ Shared scene resources, instance buffers, bounded cutoff and cooperative cancellation.
import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import * as THREE from "three";
import fixture from "./🔣️.json";
import { estimateModelBytes } from "../../📦️model-cache/🧊️estimate/🟦️.ts";
import { Slices } from "../../🖋️drawing/⏱️slices/🟦️.ts";

function scene() {
  const size = fixture.sizes;
  const shared = new ArrayBuffer(size.sharedGeometry);
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.BufferAttribute(new Float32Array(shared, 0, 9), 3));
  geometry.setAttribute("normal", new THREE.BufferAttribute(new Float32Array(shared, 64, 9), 3));
  geometry.setIndex(new THREE.BufferAttribute(new Uint16Array(shared, 128, 6), 1));
  (geometry as unknown as { indirect: THREE.BufferAttribute }).indirect = new THREE.BufferAttribute(new Uint32Array(size.indirect / 4), 1);
  geometry.morphAttributes.position = [new THREE.BufferAttribute(new Uint16Array(size.morph / 2), 1)];
  geometry.setAttribute("uv", new THREE.InterleavedBufferAttribute(new THREE.InterleavedBuffer(new Float32Array(size.interleaved / 4), 2), 2, 0));
  const pixels = new Uint8Array(size.texture);
  const texture = new THREE.DataTexture(pixels, 4, 4);
  const duplicateSource = new THREE.DataTexture(new Uint8Array(pixels.buffer), 4, 4);
  const dimensions = new THREE.Texture({ width: size.plainTextureWidth, height: size.plainTextureHeight });
  const material = new THREE.MeshStandardMaterial({ map: texture, normalMap: duplicateSource, emissiveMap: dimensions });
  const instances = new THREE.InstancedMesh(geometry, material, 3);
  instances.instanceColor = new THREE.InstancedBufferAttribute(new Float32Array(size.instanceColors / 4), 3);
  instances.morphTexture = new THREE.DataTexture(new Uint8Array(size.instanceMorph), 3, 2);
  const shader = new THREE.ShaderMaterial({ uniforms: { nested: { value: [texture] } } });
  const group = new THREE.Group();
  group.add(instances, new THREE.Mesh(geometry, material), new THREE.Mesh(geometry, shader));
  return { group, geometry, instances, pixels };
}

function oracle() {
  const db = new Database(":memory:");
  db.run("create table resources (identity text, bytes integer)");
  const put = db.prepare("insert into resources values (?, ?)");
  const s = fixture.sizes;
  for (const [id, bytes] of [["geometry",s.sharedGeometry],["geometry",s.sharedGeometry],["morph",s.morph],["interleaved",s.interleaved],["indirect",s.indirect],["instanceMorph",s.instanceMorph],["matrix",s.instances],["colors",s.instanceColors],["pixels",s.texture],["pixels",s.texture],["image",s.plainTextureWidth*s.plainTextureHeight*4]] as const) put.run(id, bytes);
  const row = db.query("select sum(bytes) as total from (select max(bytes) as bytes from resources group by identity)").get() as { total: number };
  db.close();
  return row.total;
}

test("deduplicates shared buffers and textures, including morph and instance attributes", async () => {
  const { group, instances } = scene();
  expect(instances.instanceMatrix.array.byteLength).toBe(fixture.sizes.instances);
  expect(await estimateModelBytes([group, group], 1_000_000, new Slices())).toBe(oracle());
});

test("stops before visiting later objects once the limit is exceeded", async () => {
  const { group } = scene();
  const later = new THREE.Object3D();
  Object.defineProperty(later, "geometry", { get() { throw new Error("visited after cutoff"); } });
  expect(await estimateModelBytes([group, later], fixture.limit, new Slices())).toBe(fixture.expectedOver);
});

test("yields and rejects a cancelled scan", async () => {
  const controller = new AbortController();
  class InterruptingSlices extends Slices {
    calls = 0;
    override due() { return true; }
    override async pause() { if (++this.calls === 2) controller.abort(); await super.pause(); }
  }
  const slices = new InterruptingSlices(controller.signal);
  await expect(estimateModelBytes([scene().group], 1_000_000, slices)).rejects.toMatchObject({ name: "AbortError" });
  expect(slices.calls).toBe(2);
});

test("refuses an image with non-finite depth without poisoning the estimate", async () => {
  for (const depth of [Number.NaN, Number.POSITIVE_INFINITY]) {
    const texture = new THREE.Texture({ width: 4, height: 4, depth });
    const mesh = new THREE.Mesh(new THREE.BufferGeometry(), new THREE.MeshBasicMaterial({ map: texture }));
    expect(await estimateModelBytes([mesh], 1000, new Slices())).toBe(1001);
  }
});

test("tolerates a scene roster shrinking between slices", async () => {
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.BufferAttribute(new Float32Array(3), 3));
  const roots = [new THREE.Mesh(geometry), new THREE.Object3D()];
  class ShrinkingSlices extends Slices {
    calls = 0;
    override due() { return true; }
    override async pause() { if (++this.calls === 2) roots.pop(); await super.pause(); }
  }
  expect(await estimateModelBytes(roots, 1000, new ShrinkingSlices())).toBe(12);
});

test("rounds fractional texture dimensions to conservative safe integers", async () => {
  const { width, height, depth, expected } = fixture.fractional;
  const texture = new THREE.Texture({ width, height, depth });
  const mesh = new THREE.Mesh(new THREE.BufferGeometry(), new THREE.MeshBasicMaterial({ map: texture }));
  const db = new Database(":memory:");
  const row = db.query("with dims(w,h,d) as (values(?,?,?)) select (cast(w as integer)+(w>cast(w as integer)))*(cast(h as integer)+(h>cast(h as integer)))*(cast(d as integer)+(d>cast(d as integer)))*4 as total from dims").get(width, height, depth) as { total: number };
  db.close();
  const estimate = await estimateModelBytes([mesh], 1000, new Slices());
  expect(row.total).toBe(expected);
  expect(estimate).toBe(row.total);
  expect(Number.isSafeInteger(estimate)).toBe(true);
  expect(await estimateModelBytes([mesh], expected - 1, new Slices())).toBe(expected);
});

test("returns the cutoff sentinel for invalid or unrepresentable image sizes", async () => {
  for (const image of [{ width: NaN, height: 1 }, { width: 1, height: Infinity }, { width: -1, height: 1 }, { width: 1, height: 1, depth: 0 }, { width: Number.MAX_VALUE, height: 2 }]) {
    const texture = new THREE.Texture(image);
    const mesh = new THREE.Mesh(new THREE.BufferGeometry(), new THREE.MeshBasicMaterial({ map: texture }));
    expect(await estimateModelBytes([mesh], 1000, new Slices())).toBe(1001);
  }
});
