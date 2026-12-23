/** ⚖️ Manifold oracle for the blend law: https://github.com/elalish/manifold */
import { expect, test } from "bun:test";
import loadManifold from "manifold-3d";
import law from "../🧫️fixtures/🎨️blend-law/🔣️.json";

const wasm = await loadManifold();
wasm.setup();
const { Manifold, CrossSection } = wasm;
type Vec3 = [number, number, number];
type Point = [number, number];
type Operation = { kind: string; radius?: number; radiusStart?: number; radiusEnd?: number; first?: number | string; second?: number | string };
const SEGMENTS = 512;

/** 📈️ The section of a variable-radius blend between perpendicular faces, per unit station radius. */
const envelope = (slope: number, x: number): number => 1 + slope * slope * x - Math.sqrt(Math.max((1 + slope * slope * x) ** 2 - (x - 1) ** 2, 0));

/** 📐️ The counter-clockwise section a blend removes from a right-angled corner, per unit station radius. */
function removed(slope: number): Point[] {
  const arc = Array.from({ length: SEGMENTS + 1 }, (_, i): Point => {
    const x = 1 - Math.cos((Math.PI / 2) * (i / SEGMENTS));
    return [x, envelope(slope, x)];
  });
  return [[0, 0], ...arc.reverse()];
}

/** 🔪️ The solid one blended box edge removes, placed by the edge's midpoint. */
function cutter(size: Vec3, midpoint: Vec3, operation: Operation) {
  const along = midpoint.findIndex((value, i) => value === size[i]! / 2);
  const [p, q] = [(along + 1) % 3, (along + 2) % 3];
  const signs = [p, q].map((axis) => (midpoint[axis] === 0 ? 1 : -1));
  const length = size[along]!;
  const start = operation.radiusStart ?? operation.radius ?? 1;
  const end = operation.radiusEnd ?? operation.radius ?? 1;
  const unit: Point[] = operation.kind === "chamfer" ? [[0, 0], [operation.first as number, 0], [0, operation.second as number]] : removed((end - start) / length);
  const scale = operation.kind === "chamfer" ? 1 : start;
  const profile = new CrossSection([unit.map(([u, v]): Point => [u * scale, v * scale])]);
  const prism = Manifold.extrude(profile, length, 0, 0, [end / start, end / start]);
  const mirrored = signs[0]! * signs[1]! < 0;
  const placed = prism.warp((vertex) => {
    const [u, v, t] = mirrored ? [vertex[1], vertex[0], vertex[2]] : [vertex[0], vertex[1], vertex[2]];
    const world: Vec3 = [0, 0, 0];
    world[p] = midpoint[p]! + signs[0]! * u;
    world[q] = midpoint[q]! + signs[1]! * v;
    world[along] = t;
    vertex[0] = world[0];
    vertex[1] = world[1];
    vertex[2] = world[2];
  });
  prism.delete();
  profile.delete();
  return placed;
}

test("Manifold verifies every accepted blend volume", () => {
  for (const row of law.accepted) {
    const size = row.solid.size as Vec3;
    let solid = Manifold.cube(size);
    const subtract = (tool: typeof solid) => {
      const next = solid.subtract(tool);
      solid.delete();
      tool.delete();
      solid = next;
    };
    for (const bore of row.solid.bores) {
      const cylinder = Manifold.cylinder(bore.to - bore.from, bore.radius, bore.radius, SEGMENTS);
      subtract(cylinder.translate([bore.center[0]!, bore.center[1]!, bore.from]));
      cylinder.delete();
    }
    for (const edge of row.edges as { midpoint: Vec3 }[]) subtract(cutter(size, edge.midpoint, row.operation));
    expect(Math.abs(solid.volume() - row.volume) / row.volume, `${row.id}: ${solid.volume()} vs ${row.volume}`).toBeLessThan(2e-5);
    expect(solid.genus(), row.id).toBe(row.solid.bores.filter((bore) => bore.to > size[2]).length);
    solid.delete();
  }
});

test("Manifold verifies every adjusted blend volume", () => {
  for (const row of law.adjusted) {
    const size = row.solid.size as Vec3;
    const used = row.used as Operation;
    let solid = Manifold.cube(size);
    if (row.edges === "all" && used.kind === "fillet") {
      const radius = used.radius!;
      const balls = [0, 1, 2, 3, 4, 5, 6, 7].map((corner) => {
        const ball = Manifold.sphere(radius, SEGMENTS);
        const moved = ball.translate(size.map((length, axis) => (corner & (1 << axis) ? length - radius : radius)) as Vec3);
        ball.delete();
        return moved;
      });
      solid.delete();
      solid = Manifold.hull(balls);
      for (const ball of balls) ball.delete();
    } else if (used.kind !== "none") {
      for (const edge of row.edges as { midpoint: Vec3 }[]) {
        const tool = cutter(size, edge.midpoint, used);
        const next = solid.subtract(tool);
        solid.delete();
        tool.delete();
        solid = next;
      }
    }
    const cavity = (row.solid as { cavity?: { origin: Vec3; size: Vec3 } }).cavity;
    if (cavity) {
      const cube = Manifold.cube(cavity.size);
      const tool = cube.translate(cavity.origin);
      const next = solid.subtract(tool);
      for (const spent of [solid, cube, tool]) spent.delete();
      solid = next;
    }
    expect(Math.abs(solid.volume() - row.volume) / row.volume, `${row.id}: ${solid.volume()} vs ${row.volume}`).toBeLessThan(1e-4);
    solid.delete();
  }
});

test("Every adjustment carries English and German text", () => {
  for (const row of law.adjusted)
    for (const line of row.adjustments) {
      const [english, german] = line.slice(line.indexOf(": ") + 2).split(" / ");
      expect(english?.length ?? 0, row.id).toBeGreaterThan(0);
      expect(german?.length ?? 0, row.id).toBeGreaterThan(0);
    }
});

test("The variable section touches every rolling ball without entering one", () => {
  for (const [start, end, length] of [[0.1, 0.5, 2], [0.2, 0.6, 2], [0.2, 0.6, 1]] as const) {
    const slope = (end - start) / length;
    for (const x of [0.05, 0.3, 0.7, 0.95]) {
      const station = length / 2;
      const radius = start + slope * station;
      const point: Vec3 = [x * radius, envelope(slope, x) * radius, station];
      const gap = (t: number) => {
        const ball = start + slope * t;
        return Math.hypot(point[0] - ball, point[1] - ball, point[2] - t) - ball;
      };
      let [low, high] = [-10, 10];
      for (let i = 0; i < 200; i++) {
        const [a, b] = [low + (high - low) / 3, high - (high - low) / 3];
        if (gap(a) < gap(b)) high = b;
        else low = a;
      }
      expect(Math.abs(gap(low)), `slope ${slope} x ${x}`).toBeLessThan(1e-9);
    }
  }
});

test("Every refusal carries English and German text", () => {
  const texts: Record<string, { en: string; de: string }> = law.texts;
  for (const row of law.refused) {
    expect(texts[row.refusal]?.en.length ?? 0).toBeGreaterThan(0);
    expect(texts[row.refusal]?.de.length ?? 0).toBeGreaterThan(0);
  }
});
