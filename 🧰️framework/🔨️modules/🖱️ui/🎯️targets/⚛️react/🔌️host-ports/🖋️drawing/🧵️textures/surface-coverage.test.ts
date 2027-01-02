import { expect, test } from "bun:test";
import Ajv from "ajv";
import * as THREE from "three";
import { bakeModel } from "../🧊️model/🟦️.ts";
import { Slices } from "../⏱️slices/🟦️.ts";
import { surfaceCoverage } from "./surface-coverage.ts";
import { applyIconMaterial } from "../../🟦️.tsx";
import maskFade from "../../🎨️material/🧪️tests/mask-fade.json";
import fixture from "./surface-coverage.json";
import schema from "./surface-coverage.schema.json";

function area(c: Float64Array, at: number) {
  const a = new THREE.Vector3().fromArray(c, at), b = new THREE.Vector3().fromArray(c, at + 3), d = new THREE.Vector3().fromArray(c, at + 6);
  return b.sub(a).cross(d.sub(a)).length() / 2;
}

test("binary texture coverage retains the independently calculated half-square", async () => {
  expect(new Ajv().compile(schema)(fixture)).toBe(true);
  const bytes = new Uint8Array(fixture.alpha.flatMap(a => [255, 255, 255, a]));
  const texture = new THREE.DataTexture(bytes, fixture.width, fixture.height);
  texture.magFilter = THREE.NearestFilter;
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.Float32BufferAttribute([0,0,0, 1,0,0, 1,1,0, 0,1,0], 3));
  geometry.setAttribute("uv", new THREE.Float32BufferAttribute([0,0, 1,0, 1,1, 0,1], 2));
  geometry.setIndex([0,1,2, 0,2,3]);
  const mesh = new THREE.Mesh(geometry, new THREE.MeshBasicMaterial({ map: texture, alphaTest: fixture.threshold }));
  mesh.updateMatrixWorld(true);
  const primitives = [{ object: mesh, instance: 0, layer: "" }];
  const input = await bakeModel(primitives, new Slices());
  const output = await surfaceCoverage(input, primitives, new Slices());
  let observed = 0;
  for (let face = 0; face < output.count; face++) observed += area(output.corners, face * 9);
  expect(Math.abs(observed - fixture.expectedArea)).toBeLessThan(fixture.tolerance);
  expect(input.count).toBe(2);
  expect(output.textureBasis?.sources?.length).toBe(output.count);
});

test("opaque untextured models keep their exact identity", async () => {
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.Float32BufferAttribute([0,0,0, 1,0,0, 0,1,0], 3));
  const mesh = new THREE.Mesh(geometry, new THREE.MeshBasicMaterial()); mesh.updateMatrixWorld(true);
  const primitives = [{ object: mesh, instance: 0, layer: "" }];
  const input = await bakeModel(primitives, new Slices());
  expect(await surfaceCoverage(input, primitives, new Slices())).toBe(input);
});

test("texture transform and green-channel alpha map determine the retained half", async () => {
  const data = new Uint8Array([0,255,0,255, 0,0,0,255, 0,255,0,255, 0,0,0,255]);
  const alphaMap = new THREE.DataTexture(data, 2, 2);
  alphaMap.magFilter = THREE.NearestFilter;
  alphaMap.offset.x = 0.5;
  alphaMap.wrapS = THREE.RepeatWrapping;
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.Float32BufferAttribute([0,0,0, 1,0,0, 1,1,0, 0,1,0], 3));
  geometry.setAttribute("uv", new THREE.Float32BufferAttribute([0,0, 1,0, 1,1, 0,1], 2));
  geometry.setIndex([0,1,2, 0,2,3]);
  const mesh = new THREE.Mesh(geometry, new THREE.MeshBasicMaterial({ alphaMap, alphaTest: 0.5 }));
  mesh.updateMatrixWorld(true);
  const primitives = [{ object: mesh, instance: 0, layer: "" }];
  const output = await surfaceCoverage(await bakeModel(primitives, new Slices()), primitives, new Slices());
  let left = 0, right = 0;
  for (let face = 0; face < output.count; face++) {
    const center = (output.corners[face * 9]! + output.corners[face * 9 + 3]! + output.corners[face * 9 + 6]!) / 3;
    if (center < 0.5) left += area(output.corners, face * 9); else right += area(output.corners, face * 9);
  }
  expect(left).toBeLessThan(0.08);
  expect(right).toBeGreaterThan(0.42);
});

test("constant blended texture preserves material alpha and cancels before work", async () => {
  const texture = new THREE.DataTexture(new Uint8Array([255,255,255,128]), 1, 1);
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.Float32BufferAttribute([0,0,0, 1,0,0, 0,1,0], 3));
  geometry.setAttribute("uv", new THREE.Float32BufferAttribute([0,0, 1,0, 0,1], 2));
  const mesh = new THREE.Mesh(geometry, new THREE.MeshBasicMaterial({ map: texture, transparent: true, opacity: 0.5 }));
  mesh.updateMatrixWorld(true);
  const primitives = [{ object: mesh, instance: 0, layer: "" }];
  const input = await bakeModel(primitives, new Slices());
  const output = await surfaceCoverage(input, primitives, new Slices());
  expect(output.faceOpacities?.[0]).toBeCloseTo(64 / 255, 5);
  const controller = new AbortController();
  const slices = new Slices(controller.signal);
  controller.abort();
  await expect(surfaceCoverage(input, primitives, slices)).rejects.toBeDefined();
});

test("clipped world triangles use the original source face UV basis", async () => {
  const texture = new THREE.DataTexture(new Uint8Array([255,255,255,255, 255,255,255,0, 255,255,255,255, 255,255,255,0]), 2, 2);
  texture.magFilter = THREE.NearestFilter;
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.Float32BufferAttribute([0,0,0, 1,0,0, 1,1,0], 3));
  geometry.setAttribute("uv", new THREE.Float32BufferAttribute([0,0, 1,0, 1,1], 2));
  const mesh = new THREE.Mesh(geometry, new THREE.MeshBasicMaterial({ map: texture, alphaTest: 0.5 }));
  mesh.updateMatrixWorld(true);
  const primitives = [{ object: mesh, instance: 0, layer: "" }];
  const input = await bakeModel(primitives, new Slices());
  const clipped = { ...input, corners: new Float64Array([0.6,0,0, 1,0,0, 1,1,0]), textureBasis: { ...input.textureBasis!, sources: new Int32Array([0]) } };
  const output = await surfaceCoverage(clipped, primitives, new Slices());
  expect(output.count).toBe(0);
});

test("opaque colour textures do not require a readable alpha image", async () => {
  const texture = new THREE.Texture();
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.Float32BufferAttribute([0,0,0, 1,0,0, 0,1,0], 3));
  const mesh = new THREE.Mesh(geometry, new THREE.MeshBasicMaterial({ map: texture }));
  mesh.updateMatrixWorld(true);
  const primitives = [{ object: mesh, instance: 0, layer: "" }];
  const input = await bakeModel(primitives, new Slices());
  expect(await surfaceCoverage(input, primitives, new Slices())).toBe(input);
});

test("the SVG owner renders masked geometry through its real drawing path", async () => {
  const { drawIconSvg } = await import("../🟦️.ts");
  const texture = new THREE.DataTexture(new Uint8Array([255,255,255,255, 255,255,255,0, 255,255,255,255, 255,255,255,0]), 2, 2);
  texture.magFilter = THREE.NearestFilter;
  const geometry = new THREE.PlaneGeometry(1, 1);
  const scene = new THREE.Scene();
  scene.add(new THREE.Mesh(geometry, new THREE.MeshBasicMaterial({ map: texture, alphaTest: 0.5, side: THREE.DoubleSide })));
  const camera = new THREE.OrthographicCamera(-1, 1, 1, -1, 0.1, 10);
  camera.position.z = 3; camera.lookAt(0, 0, 0); camera.updateProjectionMatrix(); camera.updateMatrixWorld(true);
  const svg = await drawIconSvg(scene, camera, { width: 100, height: 100, format: "svg", drawing: { background: false } } as any, { stroke: "#000000" });
  expect(svg).toContain("<svg");
  expect(svg).toContain("<path");
});

test("low-opacity blended fragments survive their own alpha test", async () => {
  const texture = new THREE.DataTexture(new Uint8Array([255,255,255,64]), 1, 1);
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.Float32BufferAttribute([0,0,0, 1,0,0, 0,1,0], 3));
  geometry.setAttribute("uv", new THREE.Float32BufferAttribute([0,0, 1,0, 0,1], 2));
  const mesh = new THREE.Mesh(geometry, new THREE.MeshBasicMaterial({ map: texture, transparent: true, alphaTest: 0.1 }));
  mesh.updateMatrixWorld(true);
  const primitives = [{ object: mesh, instance: 0, layer: "" }];
  const output = await surfaceCoverage(await bakeModel(primitives, new Slices()), primitives, new Slices());
  expect(output.count).toBe(1);
  expect(output.faceOpacities?.[0]).toBeCloseTo(64 / 255, 5);
});

test("material groups preserve the opaque sibling and its original face", async () => {
  const texture = new THREE.DataTexture(new Uint8Array([255,255,255,0]), 1, 1);
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.Float32BufferAttribute([0,0,0, 1,0,0, 1,1,0, 0,1,0], 3));
  geometry.setAttribute("uv", new THREE.Float32BufferAttribute([0,0, 1,0, 1,1, 0,1], 2));
  geometry.setIndex([0,1,2, 0,2,3]); geometry.addGroup(0, 3, 0); geometry.addGroup(3, 3, 1);
  const mesh = new THREE.Mesh(geometry, [new THREE.MeshBasicMaterial({ map: texture, alphaTest: 0.5 }), new THREE.MeshBasicMaterial()]);
  mesh.updateMatrixWorld(true);
  const primitives = [{ object: mesh, instance: 0, layer: "" }];
  const output = await surfaceCoverage(await bakeModel(primitives, new Slices()), primitives, new Slices());
  expect(output.count).toBe(1);
  expect([...output.materials]).toEqual([1]);
  expect([...output.textureBasis!.sources!]).toEqual([1]);
  expect(area(output.corners, 0)).toBeCloseTo(0.5);
});

test("coverage stops when cancelled at a cooperative slice", async () => {
  const texture = new THREE.DataTexture(new Uint8Array([255,255,255,255, 255,255,255,0, 255,255,255,255, 255,255,255,0]), 2, 2);
  texture.magFilter = THREE.NearestFilter;
  const geometry = new THREE.PlaneGeometry(1, 1);
  const mesh = new THREE.Mesh(geometry, new THREE.MeshBasicMaterial({ map: texture, alphaTest: 0.5 }));
  mesh.updateMatrixWorld(true);
  const primitives = [{ object: mesh, instance: 0, layer: "" }];
  const input = await bakeModel(primitives, new Slices());
  const controller = new AbortController();
  const slices = new Slices(controller.signal);
  slices.due = () => true;
  slices.pause = async () => { controller.abort(); controller.signal.throwIfAborted(); };
  await expect(surfaceCoverage(input, primitives, slices)).rejects.toBeDefined();
});

test("post-cutout fade remains below the cutoff without erasing the covered half", async () => {
  const values = new Uint8Array(fixture.alpha.flatMap(alpha => [255, 255, 255, alpha]));
  const texture = new THREE.DataTexture(values, fixture.width, fixture.height);
  texture.magFilter = THREE.NearestFilter;
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.Float32BufferAttribute([0,0,0, 1,0,0, 1,1,0, 0,1,0], 3));
  geometry.setAttribute("uv", new THREE.Float32BufferAttribute([0,0, 1,0, 1,1, 0,1], 2));
  geometry.setIndex([0,1,2, 0,2,3]);
  const mesh = new THREE.Mesh(geometry, new THREE.MeshBasicMaterial({ map: texture, alphaTest: maskFade.cutoff }));
  const restore = applyIconMaterial(mesh, undefined, maskFade.opacity);
  try {
    mesh.updateMatrixWorld(true);
    const primitives = [{ object: mesh, instance: 0, layer: "" }];
    const output = await surfaceCoverage(await bakeModel(primitives, new Slices()), primitives, new Slices());
    let observed = 0;
    for (let face = 0; face < output.count; face++) {
      observed += area(output.corners, face * 9);
      expect(output.faceOpacities?.[face]).toBeCloseTo(maskFade.opacity, 6);
    }
    expect(Math.abs(observed - fixture.expectedArea)).toBeLessThan(fixture.tolerance);
  } finally { restore(); }
});
