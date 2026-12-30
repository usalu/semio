/** 🧪️ The shared stroke fixture, librsvg for the outline of a hard elliptical tip and the closed form of flow build-up. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import { accumulate, replicate, stabilise, stamps, type Pose, type Tip } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const mirror = (width: number) => (points: [number, number][]): [number, number][][] => [points, points.map(([x, y]) => [width - x, y])];

test("stamps, stabiliser and coverage match the shared fixture", () => {
  for (const c of fixture.cases) {
    const points = stabilise(c.points as unknown as Pose[], c.stabiliser);
    expect(points).toEqual(c.stabilised as unknown as Pose[]);
    let list = stamps(c.tip as Tip, points);
    if (c.mirror) list = replicate(list, mirror(c.width));
    expect(list.length).toBe(c.stampCount);
    const plane = new Float64Array(c.width * c.height);
    accumulate(list, c.tip.shape as Tip["shape"], c.tip.hardness, 0, 0, c.width, plane);
    expect(Array.from(plane, (v) => Math.round(v * 255))).toEqual(c.expected);
  }
});

test("a hard elliptical tip covers what librsvg fills", async () => {
  const tip: Tip = { shape: "round", size: 40, hardness: 1, roundness: 0.5, angle: 30, spacing: 1, flow: 1, pressureSize: false, pressureFlow: false, tilt: false };
  const plane = new Float64Array(64 * 64);
  accumulate(stamps(tip, [{ x: 32, y: 32, pressure: 255, tilt: [0, 0] }]), "round", 1, 0, 0, 64, plane);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64"><rect width="64" height="64" fill="#000"/><ellipse cx="32" cy="32" rx="20" ry="10" transform="rotate(30 32 32)" fill="#fff"/></svg>`;
  const oracle = await sharp(Buffer.from(svg)).removeAlpha().toColourspace("b-w").raw().toBuffer();
  let sum = 0;
  plane.forEach((value, at) => { sum += Math.abs(value * 255 - oracle[at]!); });
  expect(sum / plane.length).toBeLessThan(3);
});

test("n stamps of flow f cover 1 - (1 - f)^n", () => {
  const tip: Tip = { shape: "square", size: 8, hardness: 1, roundness: 1, angle: 0, spacing: 1, flow: 0.25, pressureSize: false, pressureFlow: false, tilt: false };
  const one = stamps(tip, [{ x: 4, y: 4, pressure: 255, tilt: [0, 0] }]);
  const plane = new Float64Array(64);
  accumulate([...one, ...one, ...one], "square", 1, 0, 0, 8, plane);
  expect(Math.abs(plane[27]! - (1 - 0.75 ** 3))).toBeLessThan(1e-12);
});
