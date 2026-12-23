/** 🫥️ Visible-only selection on the fixture the wgpu world's law reads too, with three.js raycasting as the oracle. */
import { expect, test } from "bun:test";
import { BufferAttribute, BufferGeometry, DoubleSide, Mesh, MeshBasicMaterial, OrthographicCamera, PerspectiveCamera, Raycaster, Vector3 } from "three";
import { worldOcclusionV1, type WorldOcclusionViewV1, type WorldPoint } from "../../🫥️occlusion/🟦️.ts";
import fixture from "../../🧫️fixtures/🫥️occlusion.json";

const vertex = (index: number) => fixture.positions.slice(index * 3, index * 3 + 3) as unknown as WorldPoint;
const triangles = fixture.faces.flatMap(({ corners: [a, b, c, d] }) => [a!, b!, c!, a!, c!, d!]).flatMap((index) => vertex(index));
const centre = (corners: readonly number[]) => [0, 1, 2].map((axis) => corners.reduce((sum, index) => sum + vertex(index)[axis]!, 0) / corners.length) as unknown as WorldPoint;

test("only what the eye sees is visible, as three.js raycasts it", () => {
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float32Array(triangles), 3));
  const solid = new Mesh(geometry, new MeshBasicMaterial({ side: DoubleSide }));
  for (const row of fixture.views) {
    const view = row as unknown as WorldOcclusionViewV1;
    const camera = "eye" in view ? new PerspectiveCamera(45, 1, 0.1, 100) : new OrthographicCamera(-4, 4, 4, -4, 0.1, 100);
    camera.up.set(0, "eye" in view ? 0 : 1, "eye" in view ? 1 : 0);
    camera.position.set(...("eye" in view ? view.eye : ([0, 0, 10] as const)));
    camera.lookAt(0, 0, 0);
    camera.updateMatrixWorld();
    const project = (point: WorldPoint) => {
      const clip = new Vector3(...point).project(camera);
      return [(clip.x + 1) * 50, (1 - clip.y) * 50] as const;
    };
    const visible = worldOcclusionV1(triangles, project, [100, 100], view);
    const oracle = (point: WorldPoint) => {
      const target = new Vector3(...point);
      const origin = "eye" in view ? new Vector3(...view.eye) : target.clone().addScaledVector(new Vector3(...view.direction), -20);
      const distance = origin.distanceTo(target);
      const hit = new Raycaster(origin, target.clone().sub(origin).normalize(), 0, distance - 1e-3).intersectObject(solid);
      return hit.length === 0;
    };
    const faces = fixture.faces.filter((face) => visible(centre(face.corners))).map((face) => face.name);
    expect(faces.sort()).toEqual([...row.visibleFaces].sort());
    expect(fixture.faces.filter((face) => oracle(centre(face.corners))).map((face) => face.name).sort()).toEqual(faces);
    const vertices = Array.from({ length: 8 }, (_, index) => index).filter((index) => visible(vertex(index)));
    expect(vertices).toEqual(row.visibleVertices);
  }
});
