/** 🧪️ Authored glTF alpha survives a drawing material override. */
import { expect, test } from "bun:test";
import { BoxGeometry, BufferGeometry, Float32BufferAttribute, Mesh, MeshBasicMaterial, OrthographicCamera, Scene } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import fixture from "./🔣️.json";
import sectionVisibility from "./section-visibility.json";
import { applyIconMaterial, buildIconCamera } from "../../🟦️.tsx";
import { drawIconSvg } from "../../🖋️drawing/🟦️.ts";

const request = {
  assetUrl: "model.glb", width: 100, height: 100, format: "svg",
  camera: { projection: "orthographic", position: [0, 0, 10], target: [0, 0, 0], up: [0, 1, 0], zoom: 15 },
  drawing: { fillStyle: "flat", background: false }, material: fixture.shared,
} as const;

test("keeps opaque and transparent glTF primitives distinct in the SVG", async () => {
  const { parser } = await new GLTFLoader().parseAsync(JSON.stringify({
    asset: { version: "2.0" },
    materials: fixture.parts.map(({ alphaMode, alpha, doubleSided }) => ({
      alphaMode, doubleSided, pbrMetallicRoughness: { baseColorFactor: [1, 1, 1, alpha] },
    })),
  }), "");
  const materials = await Promise.all(fixture.parts.map((_, index) => parser.getDependency("material", index)));
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute([-3, -1, 0, -1, -1, 0, -2, 1, 0, 1, -1, 0, 3, -1, 0, 2, 1, 0], 3));
  geometry.addGroup(0, 3, 0);
  geometry.addGroup(3, 3, 1);
  const mesh = new Mesh(geometry, materials);
  const scene = new Scene();
  scene.add(mesh);
  const dispose = applyIconMaterial(scene, request.material);
  try {
    expect(mesh.material).toHaveLength(2);
    expect(mesh.material).not.toBe(materials);
    for (const [index, material] of mesh.material.entries()) {
      const original = materials[index];
      expect(material).not.toBe(original);
      expect(material.color.getHexString()).toBe("336699");
      expect(material.opacity).toBe(original.opacity);
      expect(material.transparent).toBe(original.transparent);
      expect(material.side).toBe(original.side);
      expect(material.depthWrite).toBe(original.depthWrite);
    }
    const svg = await drawIconSvg(scene, buildIconCamera(request), request, { stroke: "#000000" });
    expect(svg).toContain('fill-opacity="0.35"');
  } finally {
    dispose();
  }
  expect(mesh.material).toBe(materials);
});

test("source transparency respects the original glTF blend mode", async () => {
  const { parser } = await new GLTFLoader().parseAsync(JSON.stringify({
    asset: { version: "2.0" },
    materials: fixture.sourceOpacity.parts.map(({ mode, storedAlpha }) => ({
      alphaMode: mode, pbrMetallicRoughness: { baseColorFactor: [1, 1, 1, storedAlpha] },
    })),
  }), "");
  const scene = new Scene();
  const geometry = new BoxGeometry(1, 1, 1);
  const meshes = await Promise.all(fixture.sourceOpacity.parts.map(async (_, index) => {
    const mesh = new Mesh(geometry, await parser.getDependency("material", index));
    mesh.position.x = index ? 1 : -1;
    scene.add(mesh);
    return mesh;
  }));
  const originals = meshes.map(mesh => mesh.material);
  expect(originals.map(material => material.transparent)).toEqual([false, true]);
  expect(originals.map(material => material.opacity)).toEqual(fixture.sourceOpacity.parts.map(part => part.storedAlpha));
  const dispose = applyIconMaterial(scene, undefined, fixture.sourceOpacity.opacity);
  try {
    expect(meshes.map(mesh => mesh.material.opacity)).toEqual(fixture.sourceOpacity.parts.map(part => part.expectedAlpha));
    const svg = await drawIconSvg(scene, buildIconCamera(request), request, { stroke: "#000000" });
    for (const { expectedAlpha } of fixture.sourceOpacity.parts) expect(svg).toContain(`fill-opacity="${expectedAlpha}"`);
  } finally { dispose(); }
  expect(meshes.map(mesh => mesh.material)).toEqual(originals);
});

test("section contours respect each material's visibility", async () => {
  const render = async (visible: boolean, hidden: boolean) => {
    const scene = new Scene();
    for (const [include, shown, center] of [[visible, true, sectionVisibility.visibleCenter], [hidden, false, sectionVisibility.hiddenCenter]] as const) {
      if (!include) continue;
      const material = new MeshBasicMaterial();
      material.visible = shown;
      const mesh = new Mesh(new BoxGeometry(...sectionVisibility.size as [number, number, number]), material);
      mesh.position.set(...center as [number, number, number]);
      scene.add(mesh);
    }
    const camera = new OrthographicCamera(-4, 4, 4, -4, 0.1, 100);
    camera.position.z = 10;
    camera.updateMatrixWorld(true);
    const section = { origin: sectionVisibility.section.origin as [number, number, number], normal: sectionVisibility.section.normal as [number, number, number], hatch: "solid" as const };
    const svg = await drawIconSvg(scene, camera, { ...request, section }, { stroke: "#000000", sections: ["section-lines"] });
    return svg.match(/<g id="section-lines"[^>]*>.*?<\/g>/)?.[0];
  };
  expect(await render(false, true)).toBeUndefined();
  const visible = await render(true, false);
  expect(visible).toContain("<path");
  expect(await render(true, true)).toBe(visible);
});
