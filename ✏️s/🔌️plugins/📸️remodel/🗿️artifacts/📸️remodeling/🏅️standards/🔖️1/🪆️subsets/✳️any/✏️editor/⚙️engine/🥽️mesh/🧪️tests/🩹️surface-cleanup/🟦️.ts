/** 🩹️ The surface-cleanup fixture against three.js geometry: island areas, the ragged rim's roughness before and after trimming, and the error a flat or a curvature-following patch leaves in a holed sphere. */
import { expect, test } from "bun:test";
import { det, lusolve } from "mathjs";
import { SphereGeometry, Triangle, Vector3 } from "three";
import { mergeVertices } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import { BufferAttribute, BufferGeometry } from "three";
import fixture from "../🧫️fixtures/🩹️surface-cleanup.json";

const area = (radius: number) => {
  const geometry = new SphereGeometry(radius, 16, 12).toNonIndexed();
  const position = geometry.getAttribute("position");
  let sum = 0;
  for (let index = 0; index < position.count; index += 3) sum += new Triangle(...[0, 1, 2].map((corner) => new Vector3().fromBufferAttribute(position, index + corner)) as [Vector3, Vector3, Vector3]).getArea();
  return sum;
};

test("islands below the share of the largest area go", () => {
  const largest = Math.max(...fixture.islands.spheres.map((sphere) => area(sphere.radius)));
  for (const sphere of fixture.islands.spheres) expect(area(sphere.radius) >= fixture.islands.minimumShare * largest).toBe(sphere.kept);
});

const key = (a: number, b: number) => (a < b ? `${a},${b}` : `${b},${a}`);

const rim = (triangles: number[][]) => {
  const edges = new Map<string, { directed: number[]; faces: number }>();
  for (const triangle of triangles) {
    for (let side = 0; side < 3; side++) {
      const directed = [triangle[side], triangle[(side + 1) % 3]];
      const edge = edges.get(key(directed[0], directed[1])) ?? { directed, faces: 0 };
      edge.faces++;
      edges.set(key(directed[0], directed[1]), edge);
    }
  }
  return [...edges.values()].filter((edge) => edge.faces === 1).map((edge) => edge.directed);
};

const roughness = (positions: Vector3[], triangles: number[][]) => {
  const next = new Map(rim(triangles).map(([a, b]) => [a, b]));
  const loop = [next.keys().next().value as number];
  while (next.get(loop[loop.length - 1]) !== loop[0]) loop.push(next.get(loop[loop.length - 1])!);
  const length = (points: Vector3[]) => points.reduce((sum, point, index) => sum + point.distanceTo(points[(index + 1) % points.length]), 0);
  const reach = fixture.raggedRim.smoothingWindow;
  const smoothed = loop.map((_, index) => {
    const sum = new Vector3();
    for (let step = -reach; step <= reach; step++) sum.add(positions[loop[(index + step + loop.length) % loop.length]]);
    return sum.divideScalar(2 * reach + 1);
  });
  return length(loop.map((vertex) => positions[vertex])) / length(smoothed);
};

test("trimming and smoothing take the fraying out of the ragged rim", () => {
  const { cells, domeRadius, keptRadius, spikeEvery } = fixture.raggedRim;
  const size = 2 / cells;
  const dome = (x: number, y: number) => new Vector3(x, y, Math.sqrt(domeRadius * domeRadius - x * x - y * y));
  const positions: Vector3[] = [];
  for (let row = 0; row <= cells; row++) for (let column = 0; column <= cells; column++) positions.push(dome(-1 + column * size, -1 + row * size));
  const id = (column: number, row: number) => row * (cells + 1) + column;
  let triangles: number[][] = [];
  for (let row = 0; row < cells; row++) {
    for (let column = 0; column < cells; column++) {
      for (const triangle of [[id(column, row), id(column + 1, row), id(column + 1, row + 1)], [id(column, row), id(column + 1, row + 1), id(column, row + 1)]]) {
        const centre = triangle.reduce((sum, vertex) => sum.add(positions[vertex]), new Vector3()).divideScalar(3);
        if (Math.hypot(centre.x, centre.y) < keptRadius) triangles.push(triangle);
      }
    }
  }
  rim(triangles).sort((a, b) => a[0] - b[0]).forEach(([a, b], index) => {
    if (index % spikeEvery) return;
    const x = (positions[a].x + positions[b].x) / 2, y = (positions[a].y + positions[b].y) / 2, out = 1 + (2 * size) / Math.hypot(x, y);
    positions.push(dome(x * out, y * out));
    triangles.push([b, a, positions.length - 1]);
  });
  expect(roughness(positions, triangles)).toBeGreaterThanOrEqual(fixture.raggedRim.minimumRoughnessBefore);
  for (let pass = 0; pass < 3; pass++) {
    const open = new Set(rim(triangles).map(([a, b]) => key(a, b)));
    triangles = triangles.filter((triangle) => [0, 1, 2].filter((side) => open.has(key(triangle[side], triangle[(side + 1) % 3]))).length < 2);
  }
  const around = new Map<number, number[]>();
  for (const [a, b] of rim(triangles)) for (const [vertex, other] of [[a, b], [b, a]]) around.set(vertex, [...(around.get(vertex) ?? []), other]);
  for (let pass = 0; pass < 40; pass++) {
    const moved = [...around].filter(([, list]) => list.length === 2).map(([vertex, [first, second]]) => [vertex, positions[vertex].clone().lerp(positions[first].clone().add(positions[second]).multiplyScalar(0.5), pass % 2 ? -0.53 : 0.5)] as const);
    for (const [vertex, position] of moved) positions[vertex] = position;
  }
  expect(roughness(positions, triangles)).toBeLessThanOrEqual(fixture.raggedRim.maximumRoughnessAfter);
});

test("only a patch that follows the curvature closes the sphere within the bound", () => {
  const { radius, capDegrees, maximumRadiusErrorShare } = fixture.curvedHole;
  const half = (capDegrees * Math.PI) / 180;
  const rimRadius = radius * Math.sin(half), rimHeight = radius * Math.cos(half);
  const system = [[1, rimRadius * rimRadius], [0, 2 * rimRadius]];
  expect(det(system)).not.toBe(0);
  const [[offset]] = lusolve(system, [rimHeight, -rimRadius / rimHeight]) as number[][];
  expect(Math.abs(offset - radius) / radius).toBeLessThan(maximumRadiusErrorShare);
  expect((radius - rimHeight) / radius).toBeGreaterThan(maximumRadiusErrorShare);
});

test("merging the coincident pair drops both slivers and leaves the plain grid", () => {
  const { cells, gap } = fixture.coincidentRimPair;
  const at = (row: number, column: number) => row * (cells + 1) + column;
  const positions: number[] = [];
  for (let row = 0; row <= cells; row++) for (let column = 0; column <= cells; column++) positions.push(column + 1, row + 1, 1);
  const triangles: number[][] = [];
  for (let row = 0; row < cells; row++)
    for (let column = 0; column < cells; column++) triangles.push([at(row, column), at(row, column + 1), at(row + 1, column + 1)], [at(row, column), at(row + 1, column + 1), at(row + 1, column)]);
  const plain = { triangles: triangles.length, vertices: positions.length / 3 };
  const middle = cells / 2;
  const [pair, north, south, copy] = [at(middle, middle), at(middle + 1, middle), at(middle - 1, middle), positions.length / 3];
  positions.push(middle + 1 - gap, middle + 1, 1);
  const split = triangles.map((triangle) => (triangle.every((vertex) => vertex % (cells + 1) <= middle) ? triangle.map((vertex) => (vertex === pair ? copy : vertex)) : triangle));
  split.push([pair, north, copy], [copy, south, pair]);
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float32Array(positions), 3));
  geometry.setIndex(split.flat());
  const merged = mergeVertices(geometry, 1e-6);
  const index = merged.getIndex()!;
  let kept = 0;
  for (let face = 0; face < index.count; face += 3) if (new Set([index.getX(face), index.getX(face + 1), index.getX(face + 2)]).size === 3) kept++;
  expect({ triangles: kept, vertices: merged.getAttribute("position").count }).toEqual(plain);
});

test("the depth of the surface under a rim tells an open sheet from a solid with an unseen side", () => {
  const depthShare = (cells: number, from: number, to: number, height: number) => {
    const faces: number[][][] = [];
    const quad = (a: number[], b: number[], c: number[], d: number[]) => faces.push([a, b, c], [a, c, d]);
    for (let row = 0; row < cells; row++)
      for (let column = 0; column < cells; column++)
        if (!(row >= from && row < to && column >= from && column < to)) quad([column, row, 0], [column + 1, row, 0], [column + 1, row + 1, 0], [column, row + 1, 0]);
    const corners = [[from, from], [to, from], [to, to], [from, to]];
    corners.forEach(([x, y], side) => {
      const [u, v] = corners[(side + 1) % 4];
      quad([x, y, 0], [u, v, 0], [u, v, height], [x, y, height]);
    });
    quad([from, from, height], [to, from, height], [to, to, height], [from, to, height]);
    let volume = 0;
    for (const face of faces) {
      const triangle = new Triangle(...(face.map((point) => new Vector3(...point)) as [Vector3, Vector3, Vector3]));
      volume += triangle.getMidpoint(new Vector3()).z * triangle.getNormal(new Vector3()).z * triangle.getArea();
    }
    return volume / (cells * cells) ** 1.5;
  };
  for (const box of fixture.brimmedBoxes) expect(depthShare(box.cells, box.openFrom, box.openTo, box.height) < 0.25).toBe(box.expected.openEdges > 0);
  expect(depthShare(fixture.openSheet.cells, fixture.openSheet.holeFrom, fixture.openSheet.holeTo, 0)).toBeLessThan(0.25);
});
