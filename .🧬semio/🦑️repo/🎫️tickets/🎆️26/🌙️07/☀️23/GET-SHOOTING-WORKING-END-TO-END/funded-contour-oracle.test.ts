import { expect, test } from "bun:test";
import { Line3, Vector3 } from "three";
import polygonClipping from "polygon-clipping";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🧪️tests/🧫️fixtures/🪢️contour-weld/🔣️.json";

for (const sample of fixture.cases) test(sample.name, () => {
  const weld = fixture.tolerance * 4;
  const vertices: { body: number; point: Vector3 }[] = [];
  const edges = new Map<string, number>();
  let collapsed = 0;
  const vertex = (body: number, point: number[]) => {
    const at = new Vector3().fromArray(point);
    const known = vertices.findIndex(value => value.body === body && value.point.distanceTo(at) <= weld);
    if (known >= 0) return known;
    vertices.push({ body, point: at }); return vertices.length - 1;
  };
  for (const segment of sample.segments) {
    const a = vertex(segment.body, segment.points[0]), b = vertex(segment.body, segment.points[1]);
    if (a === b) { collapsed++; continue; }
    const key = [a, b].sort((x, y) => x - y).join(":");
    edges.set(key, (edges.get(key) ?? 0) + 1);
  }
  const degree = new Array(vertices.length).fill(0);
  for (const key of edges.keys()) for (const index of key.split(":").map(Number)) degree[index]++;
  expect(degree.some(value => value > 2)).toBe(sample.branching);
  expect(collapsed).toBe(sample.collapsed);
  if (sample.branching) return;
  for (const segment of sample.segments) {
    if (new Vector3().fromArray(segment.points[0]).distanceTo(new Vector3().fromArray(segment.points[1])) <= weld) continue;
    const found = sample.paths.some(path => path.body === segment.body && path.points.some((point, index) => {
      if (!path.closed && index + 1 === path.points.length) return false;
      const line = new Line3(new Vector3().fromArray(point), new Vector3().fromArray(path.points[(index + 1) % path.points.length]));
      return segment.points.every(endpoint => line.closestPointToPoint(new Vector3().fromArray(endpoint), true, new Vector3()).distanceTo(new Vector3().fromArray(endpoint)) <= weld);
    }));
    expect(found).toBe(true);
  }
  let area = 0;
  for (const path of sample.paths.filter(path => path.closed)) {
    const ring = [...path.points, path.points[0]].map(point => [point[0], point[1]] as [number, number]);
    const polygon = polygonClipping.union([ring]);
    for (const component of polygon) for (const boundary of component) {
      let twice = 0;
      for (let i = 1; i < boundary.length; i++) twice += boundary[i - 1][0] * boundary[i][1] - boundary[i][0] * boundary[i - 1][1];
      area += Math.abs(twice) / 2;
    }
  }
  expect(area).toBeCloseTo(sample.area, 10);
});
