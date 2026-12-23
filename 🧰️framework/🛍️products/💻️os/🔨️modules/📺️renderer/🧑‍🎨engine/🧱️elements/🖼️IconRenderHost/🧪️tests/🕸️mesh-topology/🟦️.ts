/** 🧪️ Checks the shared mesh topology fixtures against Three's edge extraction and face normals. */
import { readFileSync } from "node:fs";
import { expect, test } from "bun:test";
import { BufferGeometry, EdgesGeometry, Float32BufferAttribute, Line3, Triangle as ThreeTriangle, Vector3 } from "three";
import { MeshTopologyBuilder, type MeshPoint, type MeshSegment, type MeshTriangle, type MeshView } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🕸️mesh-topology/🟦️.ts";

interface Fixture {
  cases: { id: string; triangles: MeshTriangle[]; edges?: number; view: MeshPoint; creaseAngle: number; creases: MeshSegment[]; boundaries: MeshSegment[]; silhouettes: MeshSegment[]; oracle: boolean; coverage?: boolean }[];
  translation: MeshPoint;
  sphere: { latitudes: number; longitudes: number; view: MeshPoint; eye: MeshPoint };
}

const fixture: Fixture = JSON.parse(readFileSync(new URL("../../📐️projection/🧪️tests/🧫️fixtures/🕸️topology/🔣️.json", import.meta.url), "utf8"));

const key = (segment: MeshSegment) => segment.map((point) => point.join(",")).sort().join(":");
const keys = (segments: Iterable<MeshSegment>) => Array.from(segments, key).sort();

function build(triangles: readonly MeshTriangle[], normals: boolean, budget: number) {
  const builder = new MeshTopologyBuilder();
  for (const triangle of triangles) builder.add(triangle, normals ? triangle : undefined);
  for (;;) {
    const topology = builder.step(budget);
    if (topology) return topology;
  }
}

const facingOf = (topology: ReturnType<typeof build>, view: MeshPoint) =>
  Array.from({ length: topology.faces }, (_, face) => topology.normal(face).reduce((sum, value, axis) => sum + value * view[axis]!, 0));

for (const entry of fixture.cases) test(`mesh topology: ${entry.id}`, () => {
  const triangles = [...entry.triangles];
  for (const budget of [1, 7, 4096]) {
    const topology = build(triangles, false, budget);
    if (entry.edges !== undefined) expect(topology.edges).toBe(entry.edges);
    const points = (edges: Iterable<number>) => keys(Array.from(edges, (edge) => topology.points(edge)));
    expect(points(topology.creases(entry.creaseAngle))).toEqual(keys(entry.creases));
    expect(points(topology.boundaries())).toEqual(keys(entry.boundaries));
    expect(keys(topology.silhouettes({ facing: facingOf(topology, entry.view) }))).toEqual(keys(entry.silhouettes));
    triangles.reverse();
  }
  if (!entry.oracle) return;
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(entry.triangles.flat(2), 3));
  const edges = new EdgesGeometry(geometry, Math.max(entry.creaseAngle, 1));
  const positions = edges.getAttribute("position");
  const oracle: MeshSegment[] = [];
  for (let index = 0; index < positions.count; index += 2) {
    oracle.push([[positions.getX(index), positions.getY(index), positions.getZ(index)], [positions.getX(index + 1), positions.getY(index + 1), positions.getZ(index + 1)]]);
  }
  expect([...new Set(keys(oracle))]).toEqual(keys([...entry.creases, ...entry.boundaries]));
  const view = new Vector3(...entry.view), normal = new Vector3(), sides = new Map<string, boolean[]>();
  for (const [a, b, c] of entry.triangles) {
    const front = ThreeTriangle.getNormal(new Vector3(...a), new Vector3(...b), new Vector3(...c), normal).dot(view) > 0;
    for (const edge of [[a, b], [b, c], [c, a]] as const) sides.set(key(edge), [...(sides.get(key(edge)) ?? []), front]);
  }
  expect([...sides].filter(([, fronts]) => fronts.length === 2 && fronts[0] !== fronts[1]).map(([name]) => name).sort()).toEqual(keys(entry.silhouettes));
  edges.dispose();
  geometry.dispose();
});

for (const entry of fixture.cases.filter((candidate) => candidate.coverage)) test(`mesh topology: lines of ${entry.id} are where Three finds one side uncovered`, () => {
  const topology = build(entry.triangles, false, 64);
  const solids = entry.triangles.map((corners) => new ThreeTriangle(...(corners.map((corner) => new Vector3(...corner)) as [Vector3, Vector3, Vector3])));
  const drawn = [...topology.boundaries(), ...topology.creases(entry.creaseAngle)].map((edge) => new Line3(...(topology.points(edge).map((point) => new Vector3(...point)) as [Vector3, Vector3])));
  const nearest = new Vector3();
  let lines = 0;
  for (const corners of entry.triangles) for (let side = 0; side < 3; side++) {
    const from = new Vector3(...corners[side]!), to = new Vector3(...corners[(side + 1) % 3]!);
    const across = new Vector3(0, 0, 1).cross(to.clone().sub(from)).normalize().multiplyScalar(1e-3);
    for (let sample = 0; sample < 32; sample++) {
      const point = from.clone().lerp(to, (sample + 0.37) / 32);
      const covered = [1, -1].map((sign) => solids.some((solid) => solid.containsPoint(point.clone().addScaledVector(across, sign))));
      const open = !(covered[0] && covered[1]);
      expect(drawn.some((line) => line.closestPointToPoint(point, true, nearest).distanceTo(point) < 1e-6)).toBe(open);
      lines += Number(open);
    }
  }
  expect(lines).toBeGreaterThan(0);
});

test("mesh topology: translating a mesh in double precision moves its lines and changes nothing else", () => {
  const move = (point: MeshPoint) => point.map((value, axis) => value + fixture.translation[axis]!) as unknown as MeshPoint;
  for (const entry of fixture.cases) {
    const near = build(entry.triangles, false, 64);
    const far = build(entry.triangles.map((corners) => corners.map(move) as unknown as MeshTriangle), false, 64);
    const facing = facingOf(near, entry.view);
    const lines = (topology: typeof near, edges: Iterable<number>, shift: (point: MeshPoint) => MeshPoint) => keys(Array.from(edges, (edge) => topology.points(edge).map(shift) as unknown as MeshSegment));
    expect(far.edges).toBe(near.edges);
    expect(lines(far, far.creases(entry.creaseAngle), (point) => point)).toEqual(lines(near, near.creases(entry.creaseAngle), move));
    expect(lines(far, far.boundaries(), (point) => point)).toEqual(lines(near, near.boundaries(), move));
    expect(keys(far.silhouettes({ facing }))).toEqual(keys(Array.from(near.silhouettes({ facing }), (segment) => segment.map(move) as unknown as MeshSegment)));
  }
});

function sphere(latitudes: number, longitudes: number): MeshTriangle[] {
  const vertex = (i: number, j: number): MeshPoint => {
    if (i === 0 || i === latitudes) return [0, i === 0 ? 1 : -1, 0];
    const polar = (Math.PI * i) / latitudes, around = (2 * Math.PI * (j % longitudes)) / longitudes;
    return [Math.fround(Math.sin(polar) * Math.cos(around)), Math.fround(Math.cos(polar)), Math.fround(Math.sin(polar) * Math.sin(around))];
  };
  const triangles: MeshTriangle[] = [];
  for (let i = 0; i < latitudes; i++) {
    for (let j = 0; j < longitudes; j++) {
      const a = vertex(i, j), b = vertex(i, j + 1), c = vertex(i + 1, j), d = vertex(i + 1, j + 1);
      if (i > 0) triangles.push([a, b, d]);
      if (i + 1 < latitudes) triangles.push([a, d, c]);
    }
  }
  return triangles;
}

test("mesh topology: interpolated sphere silhouettes are closed chains without branches", () => {
  const { latitudes, longitudes, view, eye } = fixture.sphere;
  const topology = build(sphere(latitudes, longitudes), true, 64);
  expect([...topology.boundaries()]).toEqual([]);
  for (const seen of [{ direction: view }, { eye }] as MeshView[]) {
    const segments = [...topology.silhouettes({ facing: facingOf(topology, view), view: seen })];
    expect(segments.length).toBeGreaterThan(16);
    const degree = new Map<string, number>();
    for (const end of segments.flat()) {
      degree.set(end.join(","), (degree.get(end.join(",")) ?? 0) + 1);
      const towards = "direction" in seen ? new Vector3(...seen.direction) : new Vector3(...seen.eye).sub(new Vector3(...end));
      expect(Math.abs(new Vector3(...end).dot(towards.normalize()))).toBeLessThan(0.03);
    }
    expect([...degree.values()].every((count) => count === 2)).toBe(true);
  }
});
