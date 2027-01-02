/** 🎯️ The marquee box covers the same points Three.js sees in every mesh lane. */
import { expect, test } from "bun:test";
import { Box3, OrthographicCamera, Plane, Vector3 } from "three";
import { resolveClickInstanceId, resolveMarqueeComponentIds, resolveMarqueeInstanceIds } from "../../🎯️marquee-and-bridges/🟦️.tsx";
import { world3dInstanceLocalCorners } from "../../🎨️mesh-render/🪟️glb-bounds-and-styling/🟦️.ts";
import cases from "./mesh-lanes.json";
import sectionCases from "./section-lanes.json";
import sectionEdges from "./section-edges.json";

for (const row of cases.filter((entry) => !entry.boxed)) test(row.name, () => {
  const mesh = { positions: row.positions, edgePositions: row.edges, normals: [], indices: [] };
  const corners = world3dInstanceLocalCorners(mesh, undefined);
  const actual = new Box3().setFromPoints(corners.map((point) => new Vector3(...point)));
  const points: Vector3[] = [];
  for (const lane of [row.positions, row.edges]) for (let at = 0; at + 2 < lane.length; at += 3) points.push(new Vector3(lane[at], lane[at + 1], lane[at + 2]));
  const expected = new Box3().setFromPoints(points);
  expect(actual.min.toArray()).toEqual(expected.min.toArray());
  expect(actual.max.toArray()).toEqual(expected.max.toArray());
});

test("click near an outer edge can reach its mixed instance", () => {
  const row = cases.find((entry) => entry.name === "mixed")!;
  const camera = new OrthographicCamera(-10, 10, 10, -10, 0.1, 100);
  camera.position.z = 20;
  camera.updateProjectionMatrix();
  camera.updateMatrixWorld(true);
  const instance = { id: "part", meshId: "mesh" };
  const mesh = { id: "mesh", data: { positions: row.positions, edgePositions: row.edges, normals: [], indices: [] } };
  const projected = new Vector3(7, -1.5, 0).project(camera);
  const click = { x: (projected.x + 1) * 50, y: (1 - projected.y) * 50 };
  expect(resolveClickInstanceId([instance], [mesh], click, { width: 100, height: 100 } as DOMRect, camera)).toBe("part");
});

for (const row of sectionCases) test(`section: ${row.name}`, () => {
  const section = { origin: [0, 0, 0] as [number, number, number], normal: [1, 0, 0] as [number, number, number] };
  const plane = new Plane(new Vector3(-1, 0, 0), 0);
  expect(plane.distanceToPoint(new Vector3().fromArray(row.click)) >= 0).toBe(row.hit);
  const camera = new OrthographicCamera(-10, 10, 10, -10, 0.1, 100);
  camera.position.z = 20;
  camera.updateProjectionMatrix(); camera.updateMatrixWorld(true);
  const projected = new Vector3().fromArray(row.click).project(camera);
  const click = { x: (projected.x + 1) * 50, y: (1 - projected.y) * 50 };
  const mesh = { id: "mesh", data: { positions: row.positions, edgePositions: row.edges, normals: [], indices: [] } };
  const instances = [{ id: "part", meshId: "mesh" }];
  const rect = { width: 100, height: 100 } as DOMRect;
  expect(resolveClickInstanceId(instances, [mesh], click, rect, camera, section)).toBe(row.hit ? "part" : null);
  expect(resolveMarqueeInstanceIds(instances, [mesh], [{ x: 0, y: 0 }, { x: 100, y: 100 }], rect, camera, "rectangle", "full", section)).toEqual(row.hit ? ["part"] : []);
});

for (const mixed of [false, true]) test(`section: individual edges with ${mixed ? "faces" : "no faces"}`, () => {
  const section = { origin: [0, 0, 0] as [number, number, number], normal: [1, 0, 0] as [number, number, number] };
  const plane = new Plane(new Vector3(-1, 0, 0), 0);
  const expected = sectionEdges.ids.filter((id, i) => [0, 1].some((end) => plane.distanceToPoint(new Vector3().fromArray(sectionEdges.edges, i * 6 + end * 3)) >= 0));
  expect(expected).toEqual(sectionEdges.expected);
  const camera = new OrthographicCamera(-10, 10, 10, -10, 0.1, 100);
  camera.position.z = 20; camera.updateProjectionMatrix(); camera.updateMatrixWorld(true);
  const instance = { id: "part", meshId: "mesh" };
  const mesh = { id: "mesh", data: { positions: mixed ? sectionEdges.positions : [], edgePositions: sectionEdges.edges, edgeIds: sectionEdges.ids, normals: [], indices: [] } };
  const actual = resolveMarqueeComponentIds([instance], [mesh], "edge", "part", [{ x: 0, y: 0 }, { x: 100, y: 100 }], { width: 100, height: 100 } as DOMRect, camera, "rectangle", "full", section);
  expect(actual).toEqual(expected);
});
