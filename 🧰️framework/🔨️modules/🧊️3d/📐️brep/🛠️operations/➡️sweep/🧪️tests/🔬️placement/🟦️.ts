/** 🔬️ Manifold and three.js reproduce the sweep placement fixture consumed by `../🔬️unit/🦀️.rs`. */
import { expect, test } from "bun:test";
import loadManifold from "manifold-3d";
import { Matrix4, Vector3 } from "three";
import fixture from "../🧫️fixtures/🔣️placement.json";

const wasm = await loadManifold();
wasm.setup();
const { CrossSection, Manifold } = wasm;

type Profile = { polygon?: number[][]; circle?: { center: number[]; radius: number }; ellipse?: { center: number[]; major: number; minor: number }; regular?: { radius: number; sides: number } };

function ring(profile: Profile, segments = 2048): Vector3[] {
  if (profile.polygon) return profile.polygon.map((point) => new Vector3().fromArray(point));
  const center = profile.circle?.center ?? profile.ellipse?.center ?? [0, 0, 0];
  const count = profile.regular?.sides ?? segments;
  const major = profile.ellipse?.major ?? profile.circle?.radius ?? profile.regular!.radius;
  const minor = profile.ellipse?.minor ?? major;
  return Array.from({ length: count }, (_, index) => {
    const angle = (2 * Math.PI * index) / count;
    return new Vector3(center[0]! + major * Math.cos(angle), center[1]! + minor * Math.sin(angle), center[2]!);
  });
}

function stations(path: number[][]) {
  const corners = path.map((point) => new Vector3().fromArray(point));
  const result: { origin: Vector3; tangent: Vector3 }[] = [];
  for (let edge = 0; edge + 1 < corners.length; edge++) {
    const tangent = corners[edge + 1]!.clone().sub(corners[edge]!).normalize();
    for (let step = edge === 0 ? 0 : 1; step <= 4; step++) result.push({ origin: corners[edge]!.clone().lerp(corners[edge + 1]!, step / 4), tangent });
  }
  return result;
}

function frames(list: { origin: Vector3; tangent: Vector3 }[]): Matrix4[] {
  let previous = list[0]!;
  let x = new Vector3(1, 0, 0).projectOnPlane(previous.tangent).normalize();
  if (x.lengthSq() === 0) x = new Vector3(0, 1, 0).projectOnPlane(previous.tangent).normalize();
  return list.map((station, index) => {
    if (index > 0) {
      const chord = station.origin.clone().sub(previous.origin);
      const reflectedX = x.clone().reflect(chord.clone().normalize());
      const reflectedTangent = previous.tangent.clone().reflect(chord.clone().normalize());
      const bend = station.tangent.clone().sub(reflectedTangent);
      if (bend.lengthSq() > 1e-20) reflectedX.reflect(bend.normalize());
      x = reflectedX.projectOnPlane(station.tangent).normalize();
      previous = station;
    }
    return new Matrix4().makeBasis(x, station.tangent.clone().cross(x), station.tangent).setPosition(station.origin);
  });
}

function carried(profile: Vector3[], placements: Matrix4[]): Vector3[][] {
  const start = placements[0]!.clone().invert();
  return placements.map((placement) => profile.map((point) => point.clone().applyMatrix4(placement.clone().multiply(start))));
}

function volume(rings: Vector3[][]): number {
  const tetrahedron = (a: Vector3, b: Vector3, c: Vector3) => a.dot(b.clone().cross(c)) / 6;
  const fan = (points: Vector3[]) => points.slice(2).reduce((sum, point, index) => sum + tetrahedron(points[0]!, points[index + 1]!, point), 0);
  let total = fan(rings[rings.length - 1]!) - fan(rings[0]!);
  for (let station = 0; station + 1 < rings.length; station++) {
    const [a, b] = [rings[station]!, rings[station + 1]!];
    for (let index = 0; index < a.length; index++) {
      const next = (index + 1) % a.length;
      const [p, q, r, s] = [a[index]!, a[next]!, b[next]!, b[index]!];
      total += (tetrahedron(p, q, r) + tetrahedron(p, r, s) + tetrahedron(p, q, s) + tetrahedron(q, r, s)) / 2;
    }
  }
  return Math.abs(total);
}

for (const row of fixture.cases) {
  test(`sweeping ${row.name}`, () => {
    const profile = ring(row.profile as Profile);
    expect(volume(carried(profile, frames(stations(row.path))))).toBeCloseTo(row.volume, row.profile.polygon ? 9 : 4);
    const start = new Vector3().fromArray(row.path[0]!);
    const end = new Vector3().fromArray(row.path[row.path.length - 1]!);
    if (end.x !== start.x || end.y !== start.y) return;
    const section = new CrossSection([profile.map(({ x, y }) => [x, y] as [number, number])]);
    const solid = Manifold.extrude(section, end.z - start.z);
    expect(solid.volume()).toBeCloseTo(row.volume, 4);
    if ("bounds" in row) {
      const bounds = solid.boundingBox();
      for (const [axis, value] of row.bounds![0]!.entries()) expect(bounds.min[axis]!).toBeCloseTo(value, 5);
      for (const [axis, value] of row.bounds![1]!.entries()) expect(bounds.max[axis]!).toBeCloseTo(value, 5);
    }
    solid.delete();
    section.delete();
  });
}

for (const row of fixture.helical) {
  test(`Pappus bounds ${row.name}`, () => {
    const length = row.turns * Math.hypot(2 * Math.PI * row.radius, row.pitch);
    const steps = row.turns * 24;
    const list = Array.from({ length: steps + 1 }, (_, index) => {
      const angle = (2 * Math.PI * row.turns * index) / steps;
      return {
        origin: new Vector3(row.radius * Math.cos(angle), row.radius * Math.sin(angle), (row.pitch * row.turns * index) / steps),
        tangent: new Vector3(-row.radius * Math.sin(angle), row.radius * Math.cos(angle), row.pitch / (2 * Math.PI)).normalize(),
      };
    });
    const placements = frames(list);
    const local = ring(row.profile as Profile);
    const swept = volume(placements.map((placement) => local.map((point) => point.clone().applyMatrix4(placement))));
    const exact = volume([local, local.map((point) => point.clone().add(new Vector3(0, 0, length)))]);
    expect(exact).toBeCloseTo(row.volume, 4);
    expect(Math.abs(swept - row.volume) / row.volume).toBeLessThan(fixture.helicalTolerance);
  });
}

test("three.js confirms the refused path starts in the profile plane", () => {
  const [a, b, c] = fixture.refused.profile.polygon.map((point) => new Vector3().fromArray(point));
  const normal = b!.clone().sub(a!).cross(c!.clone().sub(a!)).normalize();
  const [from, to] = fixture.refused.path.map((point) => new Vector3().fromArray(point));
  expect(Math.abs(to!.clone().sub(from!).normalize().dot(normal))).toBe(0);
});

function turned(profile: Vector3[], path: number[][]): Vector3[] {
  const start = new Vector3().fromArray(path[0]!);
  const tangent = new Vector3().fromArray(path[1]!).sub(start).normalize();
  const centroid = profile.reduce((sum, point) => sum.add(point), new Vector3()).divideScalar(profile.length);
  const [ax, ay, az] = tangent.toArray().map(Math.abs) as [number, number, number];
  const seed = ax <= ay && ax <= az ? new Vector3(1, 0, 0) : ay <= az ? new Vector3(0, 1, 0) : new Vector3(0, 0, 1);
  const x = tangent.clone().cross(seed).normalize();
  const pivot = centroid.clone().addScaledVector(tangent, -centroid.clone().sub(start).dot(tangent));
  const target = new Matrix4().makeBasis(x, tangent.clone().cross(x), tangent).setPosition(pivot);
  const align = target.multiply(new Matrix4().makeTranslation(-centroid.x, -centroid.y, -centroid.z));
  return profile.map((point) => point.clone().applyMatrix4(align));
}

for (const row of fixture.turned) {
  test(`turning ${row.name}`, () => {
    const profile = turned(ring(row.profile as Profile), row.path);
    const rings = carried(profile, frames(stations(row.path)));
    expect(volume(rings)).toBeCloseTo(row.volume, row.profile.polygon ? 9 : 4);
    if (!("bounds" in row)) return;
    const points = rings.flat();
    for (const axis of [0, 1, 2]) {
      expect(Math.min(...points.map((point) => point.getComponent(axis)))).toBeCloseTo(row.bounds![0]![axis]!, 5);
      expect(Math.max(...points.map((point) => point.getComponent(axis)))).toBeCloseTo(row.bounds![1]![axis]!, 5);
    }
  });
}

test(`Pappus measures ${fixture.turnedArc.name}`, () => {
  const { radius, pathRadius, angle, volume: expected } = fixture.turnedArc;
  expect(Math.PI * radius * radius * pathRadius * angle).toBeCloseTo(expected, 12);
});
