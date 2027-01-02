/** 🧪️ Opaque glTF cutouts fade after the alpha test. */
import { expect, test } from "bun:test";
import { BoxGeometry, Mesh, Scene } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { applyIconMaterial } from "../../🟦️.tsx";
import { iconMaskFade } from "../mask-fade.ts";
import fixture from "./mask-fade.json";

test("preserves MASK cutoff and records the post-cutout fade", async () => {
  const { parser } = await new GLTFLoader().parseAsync(JSON.stringify({ asset: { version: "2.0" }, materials: [{ alphaMode: "MASK", alphaCutoff: fixture.cutoff }] }), "");
  const original = await parser.getDependency("material", 0);
  const mesh = new Mesh(new BoxGeometry(), original);
  const scene = new Scene();
  scene.add(mesh);
  const restore = applyIconMaterial(scene, undefined, fixture.opacity);
  try {
    expect(original.transparent).toBe(false);
    expect(mesh.material.alphaTest).toBe(fixture.cutoff);
    expect(mesh.material.opacity).toBe(original.opacity);
    expect(iconMaskFade.get(mesh.material)).toBe(fixture.opacity);
    expect(mesh.material.transparent).toBe(true);
    expect(mesh.material.depthWrite).toBe(false);
  } finally { restore(); }
  expect(mesh.material).toBe(original);
});
