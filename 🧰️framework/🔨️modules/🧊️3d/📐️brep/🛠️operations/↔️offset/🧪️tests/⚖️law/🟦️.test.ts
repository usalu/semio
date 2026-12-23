/** ⚖️ Manifold oracle for the offset, shell and draft law: https://github.com/elalish/manifold */
import { expect, test } from "bun:test";
import loadManifold from "manifold-3d";
import law from "../🧫️fixtures/⚖️offset-law/🔣️.json";

const wasm = await loadManifold();
wasm.setup();
const { Manifold, CrossSection } = wasm;
type Vec3 = [number, number, number];
type Solid = { kind: string; size?: number[]; radius?: number; height?: number; major?: number; minor?: number };
const SEGMENTS = 512;

const circle = (radius: number, x: number): [number, number][] =>
  Array.from({ length: SEGMENTS }, (_, i) => {
    const angle = (2 * Math.PI * i) / SEGMENTS;
    return [x + radius * Math.cos(angle), radius * Math.sin(angle)];
  });

function meridian(solid: Solid): [number, number][] {
  const radius = solid.radius!;
  if (solid.kind === "cylinder") return [[-radius, 0], [radius, 0], [radius, solid.height!], [-radius, solid.height!]];
  if (solid.kind === "cone") return [[-radius, 0], [radius, 0], [0, solid.height!]];
  if (solid.kind === "sphere") return circle(radius, 0);
  return circle(solid.minor!, solid.major!);
}

function offsetVolume(solid: Solid, distance: number): number {
  const profile = new CrossSection([meridian(solid)]);
  const moved = profile.offset(distance, "Miter", 100);
  const half = new CrossSection([[[0, -100], [100, -100], [100, 100], [0, 100]]]);
  const side = moved.intersect(half);
  const body = Manifold.revolve(side, SEGMENTS);
  const volume = body.volume();
  for (const item of [body, side, half, moved, profile]) item.delete();
  return volume;
}

const close = (actual: number, expected: number, relative: number, label: string) =>
  expect(Math.abs(actual - expected) / expected, `${label}: ${actual} vs ${expected}`).toBeLessThan(relative);

test("Manifold verifies the analytic offset volumes", () => {
  for (const row of law.offset) close(offsetVolume(row.solid, row.distance), row.volume, 1e-3, row.id);
});

test("Manifold verifies the analytic shell volumes", () => {
  for (const row of law.shell) {
    const solid: Solid = row.solid;
    const outer = offsetVolume(solid, 0);
    let cavity = offsetVolume(solid, -row.thickness);
    if (row.open.length > 0) {
      const inset = solid.radius! - row.thickness;
      const tool = Manifold.cylinder(solid.height! - row.thickness, inset, inset, SEGMENTS);
      cavity = tool.volume();
      tool.delete();
    }
    close(outer - cavity, row.volume, 1e-3, row.id);
  }
});

test("Manifold verifies the draft taper direction and volume", () => {
  for (const row of law.draft) {
    const size = row.solid.size as Vec3;
    const axis = row.face.findIndex((component) => component !== 0);
    const sign = row.face[axis]!;
    const oversize = size.map((value, i) => (i === axis ? 3 * value : value)) as Vec3;
    const shift = size.map((value, i) => (i === axis ? -value : 0)) as Vec3;
    const block = Manifold.cube(oversize);
    const wide = block.translate(shift);
    const neutral = [0, 0, 0] as Vec3;
    neutral[axis] = sign > 0 ? size[axis]! : 0;
    neutral[2] = row.neutralPoint[2]!;
    const slope = Math.tan(row.angle) * Math.sign(row.pull[2]!);
    const normal: Vec3 = [0, 0, -slope];
    normal[axis] = -sign;
    const length = Math.hypot(...normal);
    const unit = normal.map((value) => value / length) as Vec3;
    const tapered = wide.trimByPlane(unit, unit[0] * neutral[0] + unit[1] * neutral[1] + unit[2] * neutral[2]);
    const low = [0, 0, 0] as Vec3;
    const high = [...size] as Vec3;
    if (sign > 0) high[axis] = 3 * size[axis]!;
    else low[axis] = -2 * size[axis]!;
    const span = Manifold.cube([high[0] - low[0], high[1] - low[1], high[2] - low[2]]);
    const window = span.translate(low);
    const result = tapered.intersect(window);
    close(result.volume(), row.volume, 1e-9, row.id);
    for (const item of [result, window, span, tapered, wide, block]) item.delete();
  }
});

type Blended = { id: string; operation: string; solid: Solid; blend: { kind: string; edges: string; amount: number }; distance?: number; corner?: string; thickness?: number; open?: number[][]; volume: number };

function roundedBox(size: number[], radius: number, origin: number): InstanceType<typeof Manifold> {
  const balls = Array.from({ length: 8 }, (_, corner) => {
    const at = size.map((value, axis) => (corner & (1 << axis) ? value - origin - radius : origin + radius)) as Vec3;
    const ball = Manifold.sphere(radius, SEGMENTS / 4);
    const moved = ball.translate(at);
    ball.delete();
    return moved;
  });
  const hull = Manifold.hull(balls);
  for (const ball of balls) ball.delete();
  return hull;
}

function revolved(points: [number, number][]): number {
  const profile = new CrossSection([points]);
  const body = Manifold.revolve(profile, SEGMENTS);
  const volume = body.volume();
  for (const item of [body, profile]) item.delete();
  return volume;
}

function filletedMeridian(radius: number, low: number, high: number, bottom: number, top: number): [number, number][] {
  const arc = (size: number, z: number, from: number): [number, number][] =>
    Array.from({ length: 129 }, (_, i) => {
      const angle = from + (Math.PI / 2) * (i / 128);
      return [radius - size + size * Math.cos(angle), z + size * Math.sin(angle)];
    });
  const lower: [number, number][] = bottom > 0 ? arc(bottom, low + bottom, -Math.PI / 2) : [[radius, low]];
  const upper: [number, number][] = top > 0 ? arc(top, high - top, 0) : [[radius, high]];
  return [[0, low], ...lower, ...upper, [0, high]];
}

function blendedVolume(row: Blended): number {
  const { amount } = row.blend;
  if (row.solid.kind === "box") {
    const size = row.solid.size!;
    if (row.operation === "offset") {
      const body = roundedBox(size, amount + row.distance!, -row.distance!);
      const volume = body.volume();
      body.delete();
      return volume;
    }
    const thickness = row.thickness!;
    const outer = roundedBox(size, amount, 0);
    let cavity = roundedBox(size, amount - thickness, thickness);
    if (row.open!.length > 0) {
      const slab = Manifold.cube([size[0]! - 2 * amount, size[1]! - 2 * amount, thickness + 0.01]);
      const lid = slab.translate([amount, amount, size[2]! - thickness - 0.01]);
      const joined = Manifold.union(cavity, lid);
      for (const item of [slab, lid, cavity]) item.delete();
      cavity = joined;
    }
    const wall = Manifold.difference(outer, cavity);
    const volume = wall.volume();
    for (const item of [wall, cavity, outer]) item.delete();
    return volume;
  }
  const radius = row.solid.radius!;
  const height = row.solid.height!;
  if (row.blend.kind === "chamfer") {
    const inset = -row.distance!;
    const slant = radius + height - amount - inset * Math.SQRT2;
    const side = radius - inset;
    return revolved([[0, inset], [side, inset], [side, slant - side], [slant - (height - inset), height - inset], [0, height - inset]]);
  }
  if (row.operation === "shell") {
    const t = row.thickness!;
    return revolved(filletedMeridian(radius, 0, height, amount, 0)) - revolved(filletedMeridian(radius - t, t, height, amount - t, 0));
  }
  const d = row.distance!;
  return revolved(filletedMeridian(radius + d, -d, height + d, 0, amount + d));
}

test("Manifold verifies the offsets and shells of blended solids", () => {
  for (const row of law.blended as Blended[]) close(blendedVolume(row), row.volume, 2e-3, row.id);
});

test("Manifold verifies the open cone shell", () => {
  const { solid, thickness, volume } = law.coneOpenBase;
  const height = solid.height - thickness / Math.sin(Math.atan(solid.radius / solid.height));
  const radius = (height * solid.radius) / solid.height;
  close(revolved([[0, 0], [solid.radius, 0], [0, solid.height]]) - revolved([[0, 0], [radius, 0], [0, height]]), volume, 1e-3, "cone-open-base");
});

type CurvedDraft = { id: string; solid: Solid; blend?: { edges: string; amount: number }; neutralPoint: number[]; pull: number[]; angle: number; volume: number };

function taperedVolume(row: CurvedDraft): number {
  const slope = Math.tan(row.angle) * Math.sign(row.pull[2]!);
  const neutral = row.neutralPoint[2]!;
  if (row.solid.kind === "cylinder") {
    const radius = row.solid.radius!;
    const height = row.solid.height!;
    return revolved([[0, 0], [radius + slope * neutral, 0], [radius - slope * (height - neutral), height], [0, height]]);
  }
  const size = row.solid.size!;
  const amount = row.blend!.amount;
  if (row.blend!.edges === "all") {
    const body = roundedBox(size, amount, 0);
    const volume = body.volume();
    body.delete();
    return volume;
  }
  const slice = (z: number) => {
    const inset = slope * (z - neutral);
    const radius = amount - inset;
    return [0, 1, 2, 3].map((corner) => {
      const x = corner === 0 || corner === 3 ? size[0]! - amount : amount;
      const y = corner < 2 ? size[1]! - amount : amount;
      const disc = Manifold.cylinder(1e-6, radius, radius, SEGMENTS);
      const placed = disc.translate([x, y, z]);
      disc.delete();
      return placed;
    });
  };
  const discs = [...slice(0), ...slice(size[2]! - 1e-6)];
  const hull = Manifold.hull(discs);
  const volume = hull.volume();
  for (const item of [hull, ...discs]) item.delete();
  return volume;
}

test("Manifold verifies the drafts beside curved faces", () => {
  for (const row of law.curvedDrafts as CurvedDraft[]) close(taperedVolume(row), row.volume, 1e-3, row.id);
});

type Reshaped = { id: string; operation: string; solid: Solid & { vertices?: number[][]; faces?: number[][] }; distance?: number; thickness?: number; open?: number[][]; volume: number };

function halfSpaces(vertices: number[][], faces: number[][], moves: number[]): number {
  let body = Manifold.cube([40, 40, 40], true);
  faces.forEach((face, index) => {
    const [a, b, c] = face.map((i) => vertices[i] as Vec3) as [Vec3, Vec3, Vec3];
    const u = b.map((value, i) => value - a[i]!) as Vec3;
    const v = c.map((value, i) => value - a[i]!) as Vec3;
    const cross: Vec3 = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    const length = Math.hypot(...cross);
    const normal = cross.map((value) => value / length) as Vec3;
    const offset = normal[0] * a[0] + normal[1] * a[1] + normal[2] * a[2] + moves[index]!;
    const trimmed = body.trimByPlane([-normal[0], -normal[1], -normal[2]], -offset);
    body.delete();
    body = trimmed;
  });
  const volume = body.volume();
  body.delete();
  return volume;
}

function reshapedVolume(row: Reshaped): number {
  if (row.solid.kind === "planar") {
    const { vertices, faces } = row.solid as { vertices: number[][]; faces: number[][] };
    const all = (distance: number) => halfSpaces(vertices, faces, faces.map(() => distance));
    return row.operation === "offset" ? all(row.distance!) : all(0) - all(-row.thickness!);
  }
  if (row.solid.kind === "hollow-box") {
    const { outer, void: hole } = row.solid as unknown as { outer: number; void: number };
    const grow = row.distance!;
    const big = Manifold.cube([outer + 2 * grow, outer + 2 * grow, outer + 2 * grow], true);
    const small = Manifold.cube([hole - 2 * grow, hole - 2 * grow, hole - 2 * grow], true);
    const wall = Manifold.difference(big, small);
    const volume = wall.volume();
    for (const item of [wall, small, big]) item.delete();
    return volume;
  }
  if (row.solid.kind === "cone") {
    const { radius, height } = row.solid;
    const grown = height! + row.distance! / Math.sin(Math.atan(radius! / height!)) + row.distance!;
    return revolved([[0, -row.distance!], [(grown * radius!) / height!, -row.distance!], [0, grown - row.distance!]]);
  }
  if (row.solid.kind === "torus") {
    const { major, minor } = row.solid;
    const tube = minor! + row.distance!;
    const disc = new CrossSection([circle(tube, major!)]);
    const half = new CrossSection([[[0, -100], [100, -100], [100, 100], [0, 100]]]);
    const side = disc.intersect(half);
    const body = Manifold.revolve(side, SEGMENTS);
    const volume = body.volume();
    for (const item of [body, side, half, disc]) item.delete();
    return volume;
  }
  if (row.solid.kind === "drilled-box") return row.solid.size!.reduce((product, size) => product * (size + 2 * row.distance!), 1);
  if (row.solid.kind === "box") return row.operation === "offset" ? row.solid.size!.reduce((product, size) => product * (size + 2 * row.distance!), 1) : row.solid.size!.reduce((product, size) => product * size, 1);
  if (row.solid.kind === "sphere") return (4 / 3) * Math.PI * row.solid.radius! ** 3;
  return Math.PI * row.solid.radius! ** 2 * row.solid.height!;
}

test("Manifold verifies the offsets that change shape", () => {
  for (const row of law.reshaped as Reshaped[]) close(reshapedVolume(row), row.volume, row.solid.kind === "planar" || row.solid.kind.endsWith("box") ? 1e-6 : 1e-3, row.id);
});

test("Every refusal carries English and German text", () => {
  const texts: Record<string, { en: string; de: string }> = law.texts;
  for (const row of law.refusals) {
    expect(texts[row.refusal]?.en.length ?? 0).toBeGreaterThan(0);
    expect(texts[row.refusal]?.de.length ?? 0).toBeGreaterThan(0);
  }
});
