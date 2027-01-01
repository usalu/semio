/** 🧪️ The shared section cut fixture, checked against manifold, three.js ray parity and polygon clipping. */
import { readFileSync } from "node:fs";
import ManifoldModule from "manifold-3d";
import polygonClipping from "polygon-clipping";
import { BufferGeometry, DoubleSide, Float32BufferAttribute, Line3, Matrix4, Mesh, MeshBasicMaterial, Plane, Raycaster, Vector3 } from "three";
import { expect, test } from "bun:test";
import { SectionCut, clipSectionSegment, cutSection, hatchSection, sectionFrame, sectionPieces, type SectionBody, type SectionPoint, type SectionPoint2, type SectionResult, type SectionTriangle } from "../🟦️.ts";
import { touchingSections, uniteSections } from "../../🧩️section-union/🟦️.ts";
import precision from "./precision.cases.json";

interface Part { box?: [number[], number[]]; triangles?: number[][][]; sphere?: [number, number, number]; body: number; flip?: boolean; omit?: string[] }
interface Expected { body: number; loops: number; area: number; perimeter: number; lines: number }
interface Case { name: string; mesh: Part[]; origin: [number, number, number]; normal: [number, number, number]; keptArea: number | null; bodies: Expected[] }
interface Union { name: string; members: { box: [number[], number[]]; look: string; body?: number }[]; origin: [number, number, number]; normal: [number, number, number]; groups: number[][]; areas: [number, number, number][] }
interface Hatch { name: string; loops: [number, number][][]; spacing: number; degrees: number; bounds: [number, number, number, number]; count: number; length: number }

interface Pieces { name: string; loops: [number, number][][]; pieces: { loops: number[]; width: number }[] }
const fixture: { cases: Case[]; hatches: Hatch[]; pieces: Pieces[]; unions: Union[] } = JSON.parse(readFileSync(new URL("../../../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🧪️tests/🧫️fixtures/🔪️section-cut/🔣️.json", import.meta.url), "utf8"));

const SIDES = { "-z": [0, 2, 3, 1], "+z": [4, 5, 7, 6], "-y": [0, 1, 5, 4], "+y": [2, 6, 7, 3], "-x": [0, 4, 6, 2], "+x": [1, 3, 7, 5] };

function box(low: number[], high: number[], omit: string[]): number[][][] {
  const corner = (index: number) => [0, 1, 2].map((axis) => ((index >> axis) & 1 ? high : low)[axis]!);
  return Object.entries(SIDES).filter(([name]) => !omit.includes(name)).flatMap(([, [a, b, c, d]]) => [[corner(a!), corner(b!), corner(c!)], [corner(a!), corner(c!), corner(d!)]]);
}

function sphere([segments, rings, radius]: [number, number, number]): number[][][] {
  const ring = (k: number, j: number) => {
    const t = (Math.PI * k) / rings, p = (2 * Math.PI * (j % segments)) / segments;
    return k === 0 ? [0, 0, radius] : k === rings ? [0, 0, -radius] : [radius * Math.sin(t) * Math.cos(p), radius * Math.sin(t) * Math.sin(p), radius * Math.cos(t)];
  };
  const out: number[][][] = [];
  for (let j = 0; j < segments; j++) for (let k = 0; k < rings; k++) {
    if (k > 0) out.push([ring(k, j), ring(k + 1, j), ring(k, j + 1)]);
    if (k < rings - 1) out.push([ring(k, j + 1), ring(k + 1, j), ring(k + 1, j + 1)]);
  }
  return out;
}

function partTriangles(part: Part): number[][][] {
  const list = part.triangles ?? (part.sphere ? sphere(part.sphere) : box(part.box![0], part.box![1], part.omit ?? []));
  return part.flip ? list.map(([a, b, c]) => [a!, c!, b!]) : list;
}

function mesh(parts: readonly Part[]) {
  const corners: number[] = [], bodies: number[] = [];
  for (const part of parts) for (const triangle of partTriangles(part)) {
    corners.push(...triangle.flat());
    bodies.push(part.body);
  }
  return { corners: Float64Array.from(corners), bodies: Int32Array.from(bodies) };
}

const length = (a: readonly number[], b: readonly number[]) => Math.hypot(...a.map((value, axis) => value - b[axis]!));
const area = ([a, b, c]: SectionTriangle) => new Vector3(...b).sub(new Vector3(...a)).cross(new Vector3(...c).sub(new Vector3(...a))).length() / 2;
const total = (values: readonly number[]) => values.reduce((sum, value) => sum + value, 0);

function loopsArea(body: SectionBody, plane: Case): number {
  const { u, v } = sectionFrame(plane);
  const flat = (p: SectionPoint): [number, number] => [new Vector3(...p).dot(new Vector3(...u)), new Vector3(...p).dot(new Vector3(...v))];
  if (!body.loops.length) return 0;
  const [first, ...rest] = body.loops.map((loop) => [loop.map(flat)]);
  const even = polygonClipping.xor(first!, ...rest);
  const shoelace = (ring: [number, number][]) => ring.slice(1).reduce((sum, p, index) => sum + ring[index]![0] * p[1] - p[0] * ring[index]![1], 0) / 2;
  return total(even.map((polygon) => Math.abs(shoelace(polygon[0]!)) - total(polygon.slice(1).map((hole) => Math.abs(shoelace(hole))))));
}

function summary(result: SectionResult, plane: Case) {
  return result.bodies.map((body) => ({
    body: body.body,
    loops: body.loops.length,
    area: total(body.triangles.map(area)),
    even: loopsArea(body, plane),
    perimeter: total(body.loops.map((loop) => total(loop.map((p, index) => length(p, loop[(index + 1) % loop.length]!))))),
    lines: total(body.lines.map(([a, b]) => length(a, b))),
  }));
}

const keptArea = (result: SectionResult) => total(Array.from(result.sources, (_, index) => area([0, 3, 6].map((at) => [...result.corners.subarray(index * 9 + at, index * 9 + at + 3)]) as unknown as SectionTriangle)));

for (const example of fixture.cases) {
  test(`cuts ${example.name}`, () => {
    const { corners, bodies } = mesh(example.mesh);
    const result = cutSection(example, corners, bodies);
    const found = summary(result, example);
    expect(found.map((body) => [body.body, body.loops])).toEqual(example.bodies.map((body) => [body.body, body.loops]));
    for (const [index, body] of example.bodies.entries()) {
      expect(found[index]!.area).toBeCloseTo(body.area, 4);
      expect(found[index]!.even).toBeCloseTo(body.area, 4);
      expect(found[index]!.perimeter).toBeCloseTo(body.perimeter, 4);
      expect(found[index]!.lines).toBeCloseTo(body.lines, 4);
    }
    if (example.keptArea !== null) expect(keptArea(result)).toBeCloseTo(example.keptArea, 4);
    for (let index = 0; index < result.sources.length; index++) {
      const source = result.sources[index]! * 9;
      for (let corner = 0; corner < 3; corner++) {
        const weights = result.weights.subarray(index * 9 + corner * 3, index * 9 + corner * 3 + 3);
        for (let axis = 0; axis < 3; axis++) expect(total([0, 1, 2].map((k) => weights[k]! * corners[source + k * 3 + axis]!))).toBeCloseTo(result.corners[index * 9 + corner * 3 + axis]!, 6);
      }
    }
    const shuffled = [...bodies.keys()].sort((a, b) => ((a * 7919) % 104729) - ((b * 7919) % 104729));
    const again = cutSection(example, Float64Array.from(shuffled.flatMap((face) => [...corners.subarray(face * 9, face * 9 + 9)])), Int32Array.from(shuffled, (face) => bodies[face]!));
    expect(again.bodies.map((body) => ({ loops: body.loops, lines: body.lines }))).toEqual(result.bodies.map((body) => ({ loops: body.loops, lines: body.lines })));
  });
}

test("distant bodies do not change a section", () => {
  const example = fixture.cases.find(({ name }) => name === "distant-unrelated-body")!;
  const alone = mesh(example.mesh.slice(0, 1)), together = mesh(example.mesh);
  const first = cutSection(example, alone.corners, alone.bodies), both = cutSection(example, together.corners, together.bodies);
  expect([...both.corners.slice(0, 9)]).toEqual([...first.corners]);
  expect([...both.crossed.slice(0, 1)]).toEqual([1]);
  expect(both.tolerance).toBe(first.tolerance);
  expect(both.bodies[0]!.lines).toEqual(first.bodies[0]!.lines);
  const plane = new Plane().setFromNormalAndCoplanarPoint(new Vector3(...example.normal).normalize(), new Vector3(...example.origin));
  const vertices = example.mesh[0]!.triangles![0]!.map((point) => new Vector3(...point));
  const crossings = vertices.flatMap((vertex, index) => {
    const hit = plane.intersectLine(new Line3(vertex, vertices[(index + 1) % 3]!), new Vector3());
    return hit ? [hit.toArray()] : [];
  }).sort((a, b) => a[0]! - b[0]! || a[1]! - b[1]! || a[2]! - b[2]!);
  expect(crossings).toHaveLength(2);
  expect(both.bodies[0]!.lines[0]).toEqual([crossings[0]!, crossings[1]!]);
});

for (const rotation of [0, Math.PI / 5]) test(`section depth controls same-body precision at rotation ${rotation}`, () => {
  const transform = new Matrix4().makeRotationY(rotation);
  const moved = (point: number[]) => new Vector3().fromArray(point).applyMatrix4(transform).toArray();
  const plane = { origin: moved(precision.plane.origin), normal: moved(precision.plane.normal) };
  const cut = (parts: Part[]) => {
    const triangles = parts.flatMap(partTriangles).map(triangle => triangle.map(moved));
    const { corners, bodies } = mesh([{ body: 0, triangles }]);
    return cutSection(plane, corners, bodies);
  };
  const near = { body: 0, triangles: [precision.triangle.near] };
  const far = { body: 0, triangles: [precision.triangle.far] };
  const distantBelowPlane = { body: 0, triangles: [precision.triangle.far.map(([x, y, z]) => [x!, y!, z! - Math.abs(x!)])] };
  const alone = cut([near]);
  for (const extra of [far, distantBelowPlane]) {
    const together = cut([near, extra]);
    expect([...together.corners.slice(0, alone.corners.length)]).toEqual([...alone.corners]);
    expect(together.bodies[0]!.lines).toEqual(alone.bodies[0]!.lines);
  }

  const shared = precision.shared.triangles;
  const [a, b] = shared[0]!.map(point => new Vector3(...moved(point)));
  const threePlane = new Plane().setFromNormalAndCoplanarPoint(new Vector3(...plane.normal), new Vector3(...plane.origin));
  const intersection = threePlane.intersectLine(new Line3(a!, b!), new Vector3())!;
  expect(intersection.distanceTo(new Vector3(...moved(precision.shared.intersection)))).toBeLessThan(1e-10);
  for (const triangles of [shared, [...shared].reverse()]) {
    const result = cut([{ body: 0, triangles }]);
    expect(new Set([...result.sources].filter((_, index) => result.crossed[index])).size).toBe(2);
    expect(result.bodies[0]!.lines.filter(line => line.some(point => intersection.distanceTo(new Vector3(...point)) < 1e-9))).toHaveLength(2);
  }

  const boxes = precision.shell.boxes.map(([low, high]): Part => ({ body: 0, box: [low!, high!] }));
  const body = cut([...boxes, far]).bodies[0]!;
  expect(body.loops).toHaveLength(precision.shell.loops);
  expect(total(body.triangles.map(area))).toBeCloseTo(precision.shell.area, 8);
});

test("a deep crossing does not hide a small crossing of the same body", () => {
  const { smallTriangle, largeTriangle, smallKept, smallSection, shell } = precision.mixedDepth;
  const [first, second] = smallSection.map(point => new Vector3().fromArray(point).toArray());
  const expectedSection = [first!, second!] as const;
  const plane = { origin: [0, 0, 0], normal: [0, 0, 1] } as const;
  for (const triangles of [[smallTriangle, largeTriangle], [largeTriangle, smallTriangle]]) {
    const { corners, bodies } = mesh([{ body: 0, triangles }]);
    const result = cutSection(plane, corners, bodies);
    expect(result.bodies[0]!.lines).toContainEqual(expectedSection);
    const smallFace = triangles.indexOf(smallTriangle);
    const at = [...result.sources].indexOf(smallFace);
    expect([...result.corners.slice(at * 9, at * 9 + 9)]).toEqual(smallKept.flat());
  }
  const alone = mesh([{ body: 0, triangles: [largeTriangle] }]);
  expect(cutSection(plane, alone.corners, alone.bodies).bodies[0]!.lines).toHaveLength(1);
  const reference = new Plane(new Vector3(...plane.normal).normalize(), 0);
  const vertices = smallTriangle.map((point) => new Vector3(point[0], point[1], point[2]));
  const crossings = vertices.flatMap((vertex, index) => {
    const hit = reference.intersectLine(new Line3(vertex, vertices[(index + 1) % 3]!), new Vector3());
    return hit ? [hit.toArray()] : [];
  }).sort((a, b) => a[0]! - b[0]! || a[1]! - b[1]! || a[2]! - b[2]!);
  expect(crossings).toEqual([...expectedSection]);
  const nested = mesh(shell.boxes.map(([low, high]) => ({ body: 0, box: [low!, high!] })));
  const body = cutSection(plane, nested.corners, nested.bodies).bodies[0]!;
  expect(body.loops).toHaveLength(shell.loops);
  expect(total(body.triangles.map(area))).toBeCloseTo(shell.area, 8);
  const oracle = polygonClipping.xor([[[0, 0], [4, 0], [4, 4], [0, 4]]], [[[1, 1], [3, 1], [3, 3], [1, 3]]]);
  expect(total(oracle.map((polygon) => ringsArea(polygon)))).toBe(shell.area);
});

test("agrees with manifold on the cut area and contour count of closed bodies", async () => {
  const manifold = await ManifoldModule();
  manifold.setup();
  const solids = ["box-middle", "octahedron-through-vertices", "cube-hexagon", "cube-through-edges", "shell-nested-contours", "sphere-equator", "translated", "t-junction"];
  for (const name of solids.filter((name) => name !== "t-junction")) {
    const example = fixture.cases.find((entry) => entry.name === name)!;
    const { normal, u, v, distance } = sectionFrame(example);
    const local = (p: number[]) => {
      const point = new Vector3(...p).sub(new Vector3(...example.origin));
      return [point.dot(new Vector3(...u)), point.dot(new Vector3(...v)), point.dot(new Vector3(...normal))];
    };
    const ids = new Map<string, number>(), vertices: number[] = [], indices: number[] = [];
    for (const triangle of example.mesh.flatMap(partTriangles)) for (const point of triangle) {
      const key = point.map((value) => value.toFixed(6)).join();
      let id = ids.get(key);
      if (id === undefined) {
        ids.set(key, (id = ids.size));
        vertices.push(...local(point));
      }
      indices.push(id);
    }
    const solid = manifold.Manifold.ofMesh(new manifold.Mesh({ numProp: 3, vertProperties: Float32Array.from(vertices), triVerts: Uint32Array.from(indices) }));
    const section = solid.slice(1e-5);
    expect(distance(example.origin)).toBeCloseTo(0, 9);
    expect(section.area()).toBeCloseTo(example.bodies[0]!.area, 3);
    expect(section.numContour()).toBe(example.bodies[0]!.loops);
    section.delete();
    solid.delete();
  }
});

test("agrees with three.js ray parity about which points of the plane lie inside a body", () => {
  for (const name of ["cube-hexagon", "shell-nested-contours", "t-junction", "sphere-equator"]) {
    const example = fixture.cases.find((entry) => entry.name === name)!;
    const { corners, bodies } = mesh(example.mesh);
    const [body] = cutSection(example, corners, bodies).bodies;
    const geometry = new BufferGeometry().setAttribute("position", new Float32BufferAttribute(Float32Array.from(corners), 3));
    const solid = new Mesh(geometry, new MeshBasicMaterial({ side: DoubleSide }));
    const { u, v } = sectionFrame(example);
    const ray = new Raycaster();
    const direction = new Vector3(0.531, 0.617, 0.581).normalize();
    for (let index = 0; index < 300; index++) {
      const x = 5 * (((index * 0.6180339887) % 1) - 0.5), y = 5 * (((index * 0.7548776662) % 1) - 0.5);
      const point = new Vector3(...u).multiplyScalar(x).addScaledVector(new Vector3(...v), y).add(new Vector3(...example.origin));
      ray.set(point, direction);
      const distances = ray.intersectObject(solid).map((hit) => hit.distance).filter((value, at, all) => at === 0 || value - all[at - 1]! > 1e-6);
      const covered = body!.triangles.some((triangle) => {
        const sides = triangle.map((a, at) => new Vector3(...triangle[(at + 1) % 3]!).sub(new Vector3(...a)).cross(point.clone().sub(new Vector3(...a))).dot(new Vector3(...example.normal)));
        return sides.every((side) => side >= -1e-9) || sides.every((side) => side <= 1e-9);
      });
      expect(covered).toBe(distances.length % 2 === 1);
    }
  }
});

test("clips segments to the kept half space", () => {
  const plane = { origin: [0, 0, 0] as const, normal: [0, 0, 2] as const };
  expect(clipSectionSegment(plane, 1e-6, [0, 0, -1], [0, 0, 1])).toEqual([[0, 0, -1], [0, 0, 0]]);
  expect(clipSectionSegment(plane, 1e-6, [0, 0, 1], [2, 0, -1])).toEqual([[1, 0, 0], [2, 0, -1]]);
  expect(clipSectionSegment(plane, 1e-6, [0, 0, 0], [1, 0, 0])).toEqual([[0, 0, 0], [1, 0, 0]]);
  expect(clipSectionSegment(plane, 1e-6, [0, 0, 0], [0, 0, 1])).toBeUndefined();
  expect(() => sectionFrame({ origin: [0, 0, 0], normal: [0, 0, 0] })).toThrow();
});

function drain<T>(scan: Generator<void, T>): T {
  let step = scan.next();
  while (!step.done) step = scan.next();
  return step.value;
}

for (const example of fixture.hatches) {
  test(`hatches ${example.name}`, () => {
    const segments = drain(hatchSection(example.loops, example.spacing, example.degrees, example.bounds));
    expect(segments).toHaveLength(example.count);
    expect(total(segments.map(([a, b]) => length(a, b)))).toBeCloseTo(example.length, 4);
    const even = (point: SectionPoint2) => example.loops.filter((loop) => polygonClipping.intersection([loop], [[[point[0] - 1e-6, point[1] - 1e-6], [point[0] + 1e-6, point[1] - 1e-6], [point[0], point[1] + 1e-6]]]).length).length % 2 === 1;
    for (const [a, b] of segments) if (example.degrees !== 0) expect(even([(a[0] + b[0]) / 2, (a[1] + b[1]) / 2])).toBe(true);
  });
}

for (const example of fixture.pieces) {
  test(`pieces ${example.name}`, () => {
    const found = sectionPieces(example.loops);
    expect(found.map((piece) => piece.loops)).toEqual(example.pieces.map((piece) => piece.loops));
    found.forEach((piece, index) => {
      const origin = example.loops[piece.loops[0]!]![0]!;
      const [first, ...rest] = piece.loops.map((ring) => [example.loops[ring]!.map(([x, y]) => [x - origin[0], y - origin[1]] as [number, number])]);
      const length_ = total(piece.loops.flatMap((ring) => example.loops[ring]!.map((point, at, points) => length(point, points[(at + 1) % points.length]!))));
      const area_ = total(polygonClipping.xor(first!, ...rest).map((polygon) => polygon.reduce((sum, ring, depth) => sum + (depth ? -1 : 1) * Math.abs(ring.reduce((twice, [x, y], at) => twice + x * ring[(at + 1) % ring.length]![1] - ring[(at + 1) % ring.length]![0] * y, 0)) / 2, 0)));
      expect(Math.abs(piece.width - example.pieces[index]!.width)).toBeLessThan(Math.max(1e-12, example.pieces[index]!.width * 1e-6));
      const spare = length_ ** 2 - 16 * area_;
      expect(piece.width).toBeCloseTo(spare >= 0 ? (area_ === 0 ? 0 : (4 * area_) / (length_ + Math.sqrt(spare))) : Math.sqrt(area_), 6);
    });
  });
}

test("cuts 100k triangles in bounded steps", () => {
  const corners: number[] = [], bodies: number[] = [];
  const ball = sphere([320, 160, 1]);
  for (const triangle of ball) {
    corners.push(...triangle.flat());
    bodies.push(0);
  }
  const houses: number[] = [], owners: number[] = [];
  for (let index = 0; index < 8333; index++) {
    const x = (index % 91) * 1.5, y = Math.floor(index / 91) * 1.5;
    for (const triangle of box([x, y, -1], [x + 1, y + 1, 1], [])) {
      houses.push(...triangle.flat());
      owners.push(index);
    }
  }
  for (const [name, points, ids] of [["sphere", Float64Array.from(corners), Int32Array.from(bodies)], ["boxes", Float64Array.from(houses), Int32Array.from(owners)]] as const) {
    const cut = new SectionCut({ origin: [0, 0, 0.01], normal: [0, 0, 1] }, points, ids);
    const start = performance.now();
    let longest = 0;
    for (;;) {
      const before = performance.now();
      const step = cut.step();
      longest = Math.max(longest, performance.now() - before);
      if (step.state === "finished") {
        expect(step.result.bodies.length).toBeGreaterThan(0);
        break;
      }
    }
    console.log(`section ${name}: ${ids.length} triangles, ${(performance.now() - start).toFixed(1)} ms, longest step ${longest.toFixed(1)} ms`);
  }
});

function finish<T>(work: Generator<void, T>): T {
  for (;;) {
    const step = work.next();
    if (step.done) return step.value;
  }
}

const ringArea = (ring: readonly (readonly [number, number])[]) => Math.abs(total(ring.map(([x, y], index) => x * ring[(index + 1) % ring.length]![1] - ring[(index + 1) % ring.length]![0] * y))) / 2;
const ringsArea = (rings: readonly (readonly (readonly [number, number])[])[]) => ringArea(rings[0]!) - total(rings.slice(1).map(ringArea));
const ringsLength = (rings: readonly (readonly (readonly [number, number])[])[]) => total(rings.map((ring) => total(ring.map((point, index) => length(point, ring[(index + 1) % ring.length]!)))));

for (const { name, members, groups, areas, ...plane } of fixture.unions) {
  test(`united cut faces: ${name}`, () => {
    const { corners, bodies } = mesh(members.map(({ box, body }, index) => ({ box, body: body ?? index })));
    const { tolerance, bodies: cut } = cutSection(plane, corners, bodies);
    const frame = sectionFrame(plane), { u, v } = frame;
    const flat = (point: SectionPoint): [number, number] => [new Vector3(...point).sub(new Vector3(...plane.origin)).dot(new Vector3(...u)), new Vector3(...point).sub(new Vector3(...plane.origin)).dot(new Vector3(...v))];
    const unite = (faces: readonly SectionBody[]) => finish(touchingSections(frame, tolerance, faces, faces.map(({ body }) => members[body]!.look))).map((group) => ({ group: group.map((index) => faces[index]!), regions: finish(uniteSections(frame, tolerance, group.map((index) => faces[index]!))) }));
    const united = unite(cut);
    expect(united.map(({ group }) => group.map(({ body }) => body))).toEqual(groups);
    expect(cut.flatMap(({ open }) => open)).toEqual([]);
    const regions = united.flatMap(({ regions }) => regions).map((region) => region.map((loop) => loop.map(flat))).sort((a, b) => ringsArea(b) - ringsArea(a));
    expect(regions.map((region) => region.length)).toEqual(areas.map(([loops]) => loops));
    const slack = 40 * tolerance;
    for (const [index, region] of regions.entries()) {
      expect(Math.abs(ringsArea(region) - areas[index]![1])).toBeLessThan(slack);
      expect(Math.abs(ringsLength(region) - areas[index]![2])).toBeLessThan(slack);
    }
    for (const { group, regions } of united) {
      const [first, ...rest] = group.flatMap(({ loops }) => loops.map((loop) => [loop.map(flat)]));
      const oracle = polygonClipping.union(first!, ...rest);
      const own = regions.map((region) => region.map((loop) => loop.map(flat)));
      const difference = polygonClipping.xor(oracle, own);
      expect(total(difference.map((polygon) => ringsArea(polygon.map((ring) => ring.slice(1)))))).toBeLessThan(slack);
    }
    const rounded = (parts: ReturnType<typeof unite>) => parts.flatMap(({ regions }) => regions.map((region) => region.map((loop) => ringArea(loop.map(flat)).toFixed(4)).sort().join())).sort();
    expect(rounded(unite([...cut].reverse()))).toEqual(rounded(united));
  });
}

test("a thousand cut walls unite in short steps", () => {
  const boxes: Part[] = Array.from({ length: 1000 }, (_, index) => {
    const x = (index % 40) * 0.9, y = Math.floor(index / 40) * 0.9;
    return { box: [[x, y, -1], [x + 1, y + 1, 1]], body: index };
  });
  const { corners, bodies } = mesh(boxes);
  const plane = { origin: [0, 0, 0], normal: [0, 0, 1] } as const, frame = sectionFrame(plane);
  const { tolerance, bodies: cut } = cutSection(plane, corners, bodies);
  const [group, ...others] = finish(touchingSections(frame, tolerance, cut, cut.map(() => "")));
  expect([group!.length, others.length]).toEqual([1000, 0]);
  const work = uniteSections(frame, tolerance, cut);
  const start = performance.now();
  for (let steps = 1, longest = 0; ; steps++) {
    const before = performance.now(), step = work.next();
    longest = Math.max(longest, performance.now() - before);
    if (!step.done) continue;
    console.log(`united walls: ${(performance.now() - start).toFixed(1)} ms, ${steps} steps, longest ${longest.toFixed(1)} ms`);
    expect(step.value.map((region) => region.length)).toEqual([1]);
    expect(Math.abs(ringsArea(step.value[0]!.map((loop) => loop.map(([x, y]) => [x, y] as const))) - (39 * 0.9 + 1) * (24 * 0.9 + 1))).toBeLessThan(1e-3);
    expect(steps).toBeGreaterThan(20);
    break;
  }
});
