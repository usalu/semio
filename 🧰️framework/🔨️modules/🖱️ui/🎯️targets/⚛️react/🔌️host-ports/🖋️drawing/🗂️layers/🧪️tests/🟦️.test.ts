/** 🧪️ An excluded object cannot change the precision of a section through another object. */
import { expect, test } from "bun:test";
import { BoxGeometry, Mesh, MeshStandardMaterial, Scene } from "three";
import type { IconRenderRequest } from "@semio-tech/ui-styling";
import { buildIconCamera, iconRenderCameraPose } from "../../../🟦️.tsx";
import { drawIconSvg, ICON_SOURCE_LAYER } from "../../🟦️.ts";
import fixture from "./🔣️.json";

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
  const section = fixture.section as IconRenderRequest["section"];
  const request: IconRenderRequest = {
    assetUrl: "models.glb", width: 100, height: 100, format: "svg",
    camera: { projection: "orthographic", position: [0, 0, 10], target: [0, 0, 0], up: [0, 1, 0], zoom: 15 }, section,
  };
  const filtered = { ...request, drawing: { layerMappings: [{ source: fixture.excluded, visible: false }] } };
  const scene = sceneFor(fixture.objects);
  const camera = buildIconCamera(request);
  const options = { stroke: "#000000", cache: { model: scene, pose: "same pose" } };
  const expected = await drawIconSvg(sceneFor(fixture.objects.filter(({ layer }) => layer !== fixture.excluded)), camera, request, { stroke: options.stroke });
  expect(expected).toContain('section-fills');
  const full = await drawIconSvg(scene, camera, request, options);
  expect(await drawIconSvg(scene, camera, filtered, options)).toBe(expected);
  expect(await drawIconSvg(scene, camera, request, options)).toBe(full);
});

for (const projection of ["orthographic", "perspective"] as const) {
  test(`${projection} fit frames only the objects in the drawing`, () => {
    const request: IconRenderRequest = {
      assetUrl: "models.glb", width: 100, height: 100, format: "svg",
      camera: { projection, position: [1, 1, 10], target: [0, 0, 0], up: [0, 1, 0], zoom: 1 }, fit: { enabled: true },
    };
    const filtered = { ...request, drawing: { layerMappings: [{ source: fixture.excluded, visible: false }] } };
    const all = sceneFor(fixture.objects);
    const visible = sceneFor(fixture.objects.filter(({ layer }) => layer !== fixture.excluded));
    const expected = iconRenderCameraPose(request, visible);
    const full = iconRenderCameraPose(request, all);
    expect(full).not.toEqual(expected);
    expect(iconRenderCameraPose(filtered, all)).toEqual(expected);
    expect(iconRenderCameraPose(request, all)).toEqual(full);
  });
}
