import { BoxGeometry, Mesh, MeshBasicMaterial, PerspectiveCamera, Raycaster, Scene, Vector2 } from "three";
import { expect, it } from "vitest";
import { createWorldStationaryHoverV1, worldStationaryHoverPointerV1 } from "../../👇️hover-and-placement/🖱️stationary-hover/🟦️.ts";
import fixture from "./stationary-hover.json";

for (const row of fixture) it(row.id, () => {
  const scene = new Scene();
  const camera = new PerspectiveCamera(50, 1, 0.1, 100);
  camera.position.z = 5;
  camera.updateMatrixWorld();
  const mesh = new Mesh(new BoxGeometry(1, 1, 1), new MeshBasicMaterial());
  scene.add(mesh);
  const raycaster = new Raycaster();
  const refresh = createWorldStationaryHoverV1(row.revisions[0]);
  let hit: string | null = null, casts = 0;
  const hits = row.revisions.map((revision, index) => {
    mesh.position.x = row.positions[index];
    refresh(revision, row.inside[index], () => {
      scene.updateMatrixWorld(true);
      raycaster.setFromCamera(new Vector2(0, 0), camera);
      hit = raycaster.intersectObject(mesh).length ? "piece" : null;
      casts++;
    });
    return hit;
  });
  expect(hits).toEqual(row.hits);
  expect(casts).toBe(row.casts);
  mesh.geometry.dispose();
  mesh.material.dispose();
});

it("tracks the actual event source and excludes controls, drags and touch", () => {
  const source = document.createElement("div"), canvas = document.createElement("canvas"), control = document.createElement("button");
  source.append(canvas);
  expect(worldStationaryHoverPointerV1(true, "mouse", 0, source, canvas)).toBe(true);
  expect(worldStationaryHoverPointerV1(true, "mouse", 0, canvas, canvas)).toBe(true);
  expect(worldStationaryHoverPointerV1(true, "mouse", 0, control, canvas)).toBe(false);
  expect(worldStationaryHoverPointerV1(false, "mouse", 0, source, canvas)).toBe(false);
  expect(worldStationaryHoverPointerV1(true, "mouse", 1, source, canvas)).toBe(false);
  expect(worldStationaryHoverPointerV1(true, "touch", 0, source, canvas)).toBe(false);
});
