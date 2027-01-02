/** 🧪️ Authored glTF alpha survives a drawing material override. */
import { expect, test } from "bun:test";
import { BoxGeometry, BufferGeometry, Float32BufferAttribute, Mesh, MeshBasicMaterial, OrthographicCamera, PerspectiveCamera, Raycaster, Scene, Vector2, Vector3 } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import fixture from "./🔣️.json";
import sectionVisibility from "./section-visibility.json";
import shadowOpacity from "./shadow-opacity.json";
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


test("surfaces that are fully transparent do not enter the raster shadow pass", () => {
  const geometry = new BoxGeometry(1, 1, 1);
  try {
    for (const { sourceOpacity, authoredOpacity, transparent, castsShadow } of shadowOpacity) {
      const material = new MeshBasicMaterial({ opacity: authoredOpacity, transparent });
      const mesh = new Mesh(geometry, material);
      mesh.castShadow = !castsShadow;
      const restore = applyIconMaterial(mesh, request.material, sourceOpacity);
      try { expect(mesh.castShadow).toBe(castsShadow); }
      finally { restore(); material.dispose(); }
      expect(mesh.castShadow).toBe(!castsShadow);
      expect(mesh.material).toBe(material);
    }
  } finally { geometry.dispose(); }
});

test("an opaque foreground body hides a cut contour when viewed from the retained side", async () => {
  const fixture = sectionVisibility.occlusion;
  for (const { cameraSide, stockOpacity, coverOpacity, visible } of fixture.cases) {
    const scene = new Scene();
    const stock = new Mesh(new BoxGeometry(...fixture.size as [number, number, number]), new MeshBasicMaterial({ opacity: stockOpacity, transparent: stockOpacity < 1 }));
    const cover = new Mesh(new BoxGeometry(...fixture.coverSize as [number, number, number]),
      new MeshBasicMaterial({ opacity: coverOpacity, transparent: coverOpacity < 1 }));
    cover.position.fromArray(fixture.coverCenter);
    scene.add(stock, cover);
    scene.updateMatrixWorld(true);
    for (const projection of fixture.projections) {
      const camera = projection === "perspective" ? new PerspectiveCamera(45, 1, 0.1, 100) : new OrthographicCamera(-4, 4, 4, -4, 0.1, 100);
      camera.position.z = cameraSide * fixture.viewDistance;
      camera.lookAt(0, 0, 0);
      camera.updateMatrixWorld(true);
      const sample = new Vector3().fromArray(fixture.sample);
      const projected = sample.clone().project(camera);
      const ray = new Raycaster();
      ray.setFromCamera(new Vector2(projected.x, projected.y), camera);
      const opaque = [stock, cover].filter(mesh => mesh.material.opacity === 1);
      expect(cameraSide > 0 || !ray.intersectObjects(opaque).some(({ distance }) => distance < ray.ray.origin.distanceTo(sample))).toBe(visible);
      const section = { origin: [0, 0, 0], normal: [0, 0, 1], hatch: "solid" } as const;
      const drawing = { ...request.drawing, creaseAngle: 180, intersectionLines: false };
      const svg = await drawIconSvg(scene, camera, { ...request, drawing, section }, { stroke: "#000000", sections: ["section-lines"] });
      expect(svg.includes('id="section-lines"')).toBe(visible);
      if (!visible) {
        const hidden = await drawIconSvg(scene, camera, { ...request, drawing: { ...drawing, hiddenLines: true }, section },
          { stroke: "#000000", sections: ["section-lines", "hidden-lines"] });
        expect(hidden).not.toContain('id="section-lines"');
        expect(hidden).toMatch(/<g id="hidden-lines"[^>]*stroke-dasharray="[^"]+"[^>]*><path/);
      }
    }
  }
});

test("a section contour splits at the projected boundary of a foreground body", async () => {
  const { size, viewDistance, partial } = sectionVisibility.occlusion;
  const scene = new Scene();
  const stock = new Mesh(new BoxGeometry(...size as [number, number, number]), new MeshBasicMaterial({ opacity: 0.4, transparent: true }));
  const cover = new Mesh(new BoxGeometry(...partial.coverSize as [number, number, number]), new MeshBasicMaterial());
  cover.position.fromArray(partial.coverCenter);
  scene.add(stock, cover);
  scene.updateMatrixWorld(true);
  const camera = new OrthographicCamera(-4, 4, 4, -4, 0.1, 100);
  camera.position.z = -viewDistance;
  camera.lookAt(0, 0, 0);
  camera.updateMatrixWorld(true);
  const hits = partial.raySamples.map(([x, y]) =>
    new Raycaster(new Vector3(x, y, -viewDistance), new Vector3(0, 0, 1), 0, viewDistance).intersectObject(cover).length > 0);
  expect(hits).toEqual([false, true]);
  const section = { origin: [0, 0, 0], normal: [0, 0, 1], hatch: "solid" } as const;
  const svg = await drawIconSvg(scene, camera, { ...request, section }, { stroke: "#000000", sections: ["section-lines"] });
  const contours = svg.match(/<g id="section-lines"[^>]*>[\s\S]*?<\/g>/)?.[0] ?? "";
  const commands = [...contours.matchAll(/[ML](-?[\d.]+),(-?[\d.]+)/g)];
  const coordinates = commands.map(command => Number(command[1]));
  expect(Math.min(...coordinates)).toBeCloseTo(partial.visibleX[0]!, 4);
  expect(Math.max(...coordinates)).toBeCloseTo(partial.visibleX[1]!, 4);
  expect(contours).not.toMatch(/ d="[^"]*Z/);
});
