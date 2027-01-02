/** 🧪️ An excluded object cannot change the precision of a section through another object. */
import { expect, test } from "bun:test";
import { Box3, BoxGeometry, BufferGeometry, Float32BufferAttribute, Group, InstancedMesh, Matrix4, Mesh, MeshStandardMaterial, Scene, Vector3 } from "three";
import type { IconRenderRequest } from "@semio-tech/ui-styling";
import { buildIconCamera, iconRenderCameraPose } from "../../../🟦️.tsx";
import { drawIconSvg, ICON_SOURCE_LAYER } from "../../🟦️.ts";
import fixture from "./🔣️.json";
import { certifiedEdgeBounds } from "../../🔭️view/🎞️fit/🟦️.ts";
import { Slices } from "../../⏱️slices/🟦️.ts";
import { anchorLayer } from "../🟦️.ts";
import { iconRasterPlan } from "../../../🖼️raster/🟦️.ts";

function sceneFor(objects: typeof fixture.objects): Scene {
  const scene = new Scene();
  for (const { layer, center, size } of objects) {
    const mesh = new Mesh(new BoxGeometry(size[0], size[1], size[2]), new MeshStandardMaterial());
    mesh.position.fromArray(center);
    mesh.userData[ICON_SOURCE_LAYER] = layer;
    scene.add(mesh);
  }
  return scene;
}

test("layer exclusion has the same drawing as physical removal, also after a cached full draw", async () => {
  const section: IconRenderRequest["section"] = {
    origin: fixture.section.origin as [number, number, number],
    normal: fixture.section.normal as [number, number, number],
    hatch: fixture.section.hatch as "solid",
  };
  const request: IconRenderRequest = {
    assetUrl: "models.glb", width: 100, height: 100, format: "svg",
    camera: { projection: "orthographic", position: [0, 0, 10], target: [0, 0, 0], up: [0, 1, 0], zoom: 15 }, section,
  };
  const scene = sceneFor(fixture.objects);
  const camera = buildIconCamera(request);
  const options = { stroke: "#000000", cache: { model: scene, pose: "same pose" } };
  const expected = await drawIconSvg(sceneFor(fixture.objects.filter(({ layer }) => layer !== fixture.excluded)), camera, request, { stroke: options.stroke });
  expect(expected).toContain('section-fills');
  const full = await drawIconSvg(scene, camera, request, options);
  const filtered = { ...request, drawing: { layerMappings: [{ source: fixture.excluded, visible: false }] } };
  expect(await drawIconSvg(scene, camera, filtered, options)).toBe(expected);
  expect(await drawIconSvg(scene, camera, request, options)).toBe(full);
});

for (const projection of ["orthographic", "perspective"] as const) {
  test(`${projection} fit frames only the objects in the drawing`, () => {
    const request: IconRenderRequest = {
      assetUrl: "models.glb", width: 100, height: 100, format: "svg",
      camera: { projection, position: [1, 1, 10], target: [0, 0, 0], up: [0, 1, 0], zoom: 1 }, fit: { enabled: true },
    };
    const all = sceneFor(fixture.objects);
    const visible = sceneFor(fixture.objects.filter(({ layer }) => layer !== fixture.excluded));
    const expected = iconRenderCameraPose(request, visible);
    const full = iconRenderCameraPose(request, all);
    expect(full).not.toEqual(expected);
    const filtered = { ...request, drawing: { layerMappings: [{ source: fixture.excluded, visible: false }] } };
    expect(iconRenderCameraPose(filtered, all)).toEqual(expected);
    expect(iconRenderCameraPose(request, all)).toEqual(full);

    const group = new Group();
    group.visible = false;
    const hidden = all.children.find(object => object.userData[ICON_SOURCE_LAYER] === fixture.excluded)!;
    group.add(hidden);
    const withHiddenGroup = new Scene();
    withHiddenGroup.add(group, visible);
    const bounds = new Box3().setFromObject(visible);
    const fitted = iconRenderCameraPose(request, withHiddenGroup);
    expect(fitted.target).toEqual(bounds.getCenter(visible.position.clone()).toArray());
    expect(fitted).toEqual(expected);
  });
}


test("excluding an assembly part also excludes its analytic edges", async () => {
  const { default: assembly } = await import("./assembly.json");
  const make = (removed: boolean) => {
    const scene = new Scene();
    const breps: import("../../🔭️view/🟦️.ts").IconBrepLinework[] = [];
    for (const part of assembly.parts) {
      if (removed && part.layer === assembly.excluded) continue;
      const source = new Group();
      source.position.x = part.x;
      const mesh = new Mesh(new BoxGeometry(1, 1, 1), new MeshStandardMaterial());
      mesh.userData[ICON_SOURCE_LAYER] = part.layer;
      source.add(mesh);
      scene.add(source);
      breps.push({ source, assemblyPart: true, matrixWorld: () => source.matrixWorld.elements, payload: { version: 1, edges: [{ id: part.layer, layer: assembly.edgeLayer, curve: { kind: "line", origin: [-0.5, 0, 0.6], direction: [1, 0, 0], range: [0, 1] } }] } });
    }
    return { scene, breps };
  };
  const request: IconRenderRequest = { assetUrl: "models.glb", width: 100, height: 100, format: "svg", camera: { projection: "orthographic", position: [0, 0, 10], target: [0, 0, 0], up: [0, 1, 0], zoom: 15 }, drawing: { fill: false } };
  const camera = buildIconCamera(request);
  const full = make(false), removed = make(true);
  const standaloneBreps = removed.breps.map(brep => ({ ...brep, assemblyPart: false }));
  const standalone = await drawIconSvg(removed.scene, camera, request, { stroke: "#000", breps: standaloneBreps });
  expect(standalone).toContain(`data-layer="${assembly.edgeLayer}"`);
  const expected = await drawIconSvg(removed.scene, camera, request, { stroke: "#000", breps: removed.breps });
  const actual = await drawIconSvg(full.scene, camera, { ...request, drawing: { ...request.drawing, layerMappings: [{ source: assembly.excluded, visible: false }] } }, { stroke: "#000", breps: full.breps });
  expect(actual).toBe(expected);
  expect(expected).toContain('data-layer="Kept"');
  const fitRequest = { ...request, fit: { enabled: true } };
  full.scene.updateMatrixWorld(true);
  removed.scene.updateMatrixWorld(true);
  const filteredBounds = await certifiedEdgeBounds(full.breps, new Set([assembly.excluded]), new Slices());
  const removedBounds = await certifiedEdgeBounds(removed.breps, new Set(), new Slices());
  expect(filteredBounds.equals(removedBounds)).toBe(true);
  expect(iconRenderCameraPose({ ...fitRequest, drawing: { ...fitRequest.drawing, layerMappings: [{ source: assembly.excluded, visible: false }] } }, full.scene, undefined, filteredBounds)).toEqual(iconRenderCameraPose(fitRequest, removed.scene, undefined, removedBounds));
  const hidden = make(false);
  hidden.breps[1]!.source.children[0]!.visible = false;
  expect(await drawIconSvg(hidden.scene, camera, request, { stroke: "#000", breps: hidden.breps })).toBe(expected);
});


test("inspecting an assembly anchor stops when a preview is cancelled", async () => {
  const controller = new AbortController();
  class YieldingSlices extends Slices { override due() { return true; } }
  const source = sceneFor(fixture.objects);
  const layers = anchorLayer(source, new YieldingSlices(controller.signal));
  const reason = new Error("Cancelled during assembly layer inspection");
  controller.abort(reason);
  await expect(layers).rejects.toBe(reason);
});


test("orthographic fit keeps a large model inside the Three.js camera frustum", async () => {
  const { default: large } = await import("./large-fit.json");
  const scene = new Scene();
  const mesh = new Mesh(new BoxGeometry(large.size, large.size, large.size), new MeshStandardMaterial());
  scene.add(mesh);
  const request: IconRenderRequest = {
    assetUrl: "models.glb", width: large.width, height: large.height, format: "svg",
    camera: { projection: "orthographic", position: [0, 0, 10], target: [0, 0, 0], up: [0, 1, 0], zoom: 1 },
    fit: { enabled: true, padding: large.padding },
  };
  const pose = iconRenderCameraPose(request, scene);
  const camera = buildIconCamera(request, pose);
  camera.updateMatrixWorld(true);
  const positions = mesh.geometry.getAttribute("position");
  for (let i = 0; i < positions.count; i++) {
    const projected = new Vector3().fromBufferAttribute(positions, i).project(camera);
    expect(Math.abs(projected.x)).toBeLessThanOrEqual(1);
    expect(Math.abs(projected.y)).toBeLessThanOrEqual(1);
    expect(Math.abs(projected.z)).toBeLessThanOrEqual(1);
  }
});


for (const projection of ["orthographic", "perspective"] as const) {
  test(`${projection} manual camera retains distant model in vector output`, async () => {
    const { default: distant } = await import("./manual-depth.json");
    const scene = new Scene();
    const mesh = new Mesh(new BoxGeometry(distant.size, distant.size, distant.size), new MeshStandardMaterial());
    mesh.position.z = -distant.distance;
    scene.add(mesh);
    const request: IconRenderRequest = {
      assetUrl: "models.glb", width: distant.width, height: distant.height, format: "svg",
      camera: { projection, position: [0, 0, 0], target: [0, 0, -distant.distance], up: [0, 1, 0], zoom: projection === "orthographic" ? 0.05 : 1 },
    };
    const bounds = new Box3().setFromObject(scene);
    const camera = buildIconCamera(request, request.camera, bounds);
    const reference = buildIconCamera(request) as import("three").OrthographicCamera | import("three").PerspectiveCamera;
    reference.far = distant.distance * 2;
    reference.updateProjectionMatrix();
    camera.updateMatrixWorld(true);
    expect(camera.position.toArray()).toEqual([...request.camera.position]);
    expect((camera as import("three").PerspectiveCamera).near).toBe(0.1);
    const projected = mesh.position.clone().project(camera);
    expect(Math.abs(projected.z)).toBeLessThanOrEqual(1);
    const expected = await drawIconSvg(scene, reference, request, { stroke: "#000" });
    expect(expected).toContain("visible-lines");
    expect(await drawIconSvg(scene, camera, request, { stroke: "#000" })).toBe(expected);
  });
}


test("indexed fit ignores unreferenced positions for meshes and instances", async () => {
  const { default: data } = await import("./indexed-fit.json");
  const request: IconRenderRequest = { assetUrl: "models.glb", width: 100, height: 100, format: "svg", camera: { projection: "orthographic", position: [0, 0, 10], target: [0, 0, 0], up: [0, 1, 0], zoom: 1 }, fit: { enabled: true } };
  for (const instanced of [false, true]) {
    const geometry = new BufferGeometry();
    geometry.setAttribute("position", new Float32BufferAttribute(data.positions, 3));
    geometry.setIndex(data.indices);
    const material = new MeshStandardMaterial();
    const mesh = instanced ? new InstancedMesh(geometry, material, data.instances.length) : new Mesh(geometry, material);
    const reference = new Box3();
    for (const translation of instanced ? data.instances : [[0, 0, 0]]) {
      const matrix = new Matrix4().makeTranslation(translation[0]!, translation[1]!, translation[2]!);
      if (mesh instanceof InstancedMesh) mesh.setMatrixAt(data.instances.indexOf(translation), matrix);
      for (const index of data.indices) reference.expandByPoint(new Vector3().fromBufferAttribute(geometry.getAttribute("position"), index).applyMatrix4(matrix));
    }
    const scene = new Scene();
    scene.add(mesh);
    const fitted = iconRenderCameraPose(request, scene);
    expect(fitted.target).toEqual(reference.getCenter(new Vector3()).toArray());
    const clean = new BufferGeometry();
    clean.setAttribute("position", new Float32BufferAttribute(data.indices.flatMap(index => data.positions.slice(index * 3, index * 3 + 3)), 3));
    const expectedScene = new Scene();
    if (instanced) {
      const expected = new InstancedMesh(clean, material, data.instances.length);
      data.instances.forEach((v, i) => expected.setMatrixAt(i, new Matrix4().makeTranslation(v[0]!, v[1]!, v[2]!)));
      expectedScene.add(expected);
    } else expectedScene.add(new Mesh(clean, material));
    expect(fitted).toEqual(iconRenderCameraPose(request, expectedScene));
  }
});


test("fit composes instance and parent transforms before bounding", async () => {
  const { default: data } = await import("./instance-fit.json");
  const request: IconRenderRequest = { assetUrl: "models.glb", width: 100, height: 100, format: "svg", camera: { projection: "orthographic", position: [0, 0, 10], target: [0, 0, 0], up: [0, 1, 0], zoom: 1 }, fit: { enabled: true } };
  for (const indexed of [true, false]) {
    const box = new BoxGeometry(data.size[0], data.size[1], data.size[2]);
    const geometry = indexed ? box : box.toNonIndexed();
    const mesh = new InstancedMesh(geometry, new MeshStandardMaterial(), data.instances.length);
    mesh.rotation.z = data.parentRotation;
    const world = new Matrix4().makeRotationZ(data.parentRotation);
    const positions = geometry.getAttribute("position");
    const flattened: number[] = [];
    data.instances.forEach((value, index) => {
      const instance = new Matrix4().makeRotationZ(value.rotation).setPosition(...value.translation as [number, number, number]);
      mesh.setMatrixAt(index, instance);
      const transform = world.clone().multiply(instance);
      for (let i = 0; i < positions.count; i++) flattened.push(...new Vector3().fromBufferAttribute(positions, i).applyMatrix4(transform).toArray());
    });
    const scene = new Scene();
    scene.add(mesh);
    const clean = new BufferGeometry();
    clean.setAttribute("position", new Float32BufferAttribute(flattened, 3));
    const reference = new Scene();
    reference.add(new Mesh(clean, new MeshStandardMaterial()));
    const actual = iconRenderCameraPose(request, scene);
    const expected = iconRenderCameraPose(request, reference);
    actual.target.forEach((value, i) => expect(value).toBeCloseTo(expected.target[i]!, 5));
    expect(actual.zoom).toBeCloseTo(expected.zoom!, 5);
  }
});

test("a transparent fill override does not remove linework or disable shaded raster", async () => {
  const request: IconRenderRequest = {
    assetUrl: "models.glb", width: 100, height: 100, format: "svg",
    camera: { projection: "orthographic", position: [0, 0, 10], target: [0, 0, 0], up: [0, 1, 0], zoom: 15 },
    drawing: { layerMappings: [{ source: fixture.objects[0]!.layer, ...fixture.transparentFillMapping }] },
  };
  const drawing = await drawIconSvg(sceneFor(fixture.objects.slice(0, 1)), buildIconCamera(request), request, { stroke: "#000000" });
  expect(drawing).toContain('id="visible-lines"');
  const plan = iconRasterPlan(request);
  expect(plan.surfaces).toBe(true);
  expect(plan.layerOpacity.get(fixture.objects[0]!.layer)).toBe(0);
});
