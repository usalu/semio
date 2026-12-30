/** 🧪️ The block 2D editing fixture checked against three.js as an independent oracle for polar geometry and HSL colour. */
import { describe, expect, test } from "bun:test";
import { Color, SRGBColorSpace, Vector2 } from "three";
import fixture from "./🧫️fixtures/🔣️.json";

const SCALE = 100;
const SNAP = 0.15;
const TURN = Math.PI * 2;
const origin = new Vector2(0, 0);
const polar = (angle: number, radius: number) => new Vector2(radius, 0).rotateAround(origin, angle);
const same = (a: number, b: number) => Math.abs(Math.atan2(Math.sin(a - b), Math.cos(a - b))) < 1e-6;

describe("block 2D edits fixture", () => {
  test("the next handle angle is farther from every occupied one than any sampled angle", () => {
    for (const { occupied, angle } of fixture.freeAngle) {
      if (occupied.length === 0) continue;
      const nearest = (at: number) => Math.min(...occupied.map((other) => polar(at, 1).distanceTo(polar(other, 1))));
      for (let step = 0; step < 720; step += 1) expect(nearest(angle)).toBeGreaterThanOrEqual(nearest((step / 720) * TURN) - 1e-9);
    }
  });

  test("drags add the offset and snap to the rim inside the band", () => {
    const rim = 0.36;
    for (const { handle, offset, expected } of fixture.translate) {
      const moved = polar(handle.angle, handle.radius).add(new Vector2(offset[0]!, offset[1]!).divideScalar(SCALE));
      const radius = Math.abs(moved.length() - rim) <= rim * SNAP ? rim : moved.length();
      expect(same(moved.angle(), expected.angle)).toBe(true);
      expect(radius).toBeCloseTo(expected.radius, 6);
    }
  });

  test("nudges add the offset without snapping", () => {
    for (const { handle, offset, expected } of fixture.nudge) {
      const moved = polar(handle.angle, handle.radius).add(new Vector2(offset[0]!, offset[1]!).divideScalar(SCALE));
      expect(same(moved.angle(), expected.angle)).toBe(true);
      expect(moved.length()).toBeCloseTo(expected.radius, 6);
    }
  });

  test("turns rotate about the centre", () => {
    for (const { handle, delta, expected } of fixture.rotate) {
      const turned = polar(handle.angle, handle.radius).rotateAround(origin, delta);
      expect(same(turned.angle(), expected.angle)).toBe(true);
      expect(turned.length()).toBeCloseTo(expected.radius, 6);
    }
  });

  test("authored hsl colours", () => {
    for (const { text, rgb } of fixture.color) {
      const [hue, saturation, lightness] = text.match(/[\d.]+/g)!.map(Number);
      const read = new Color().setHSL(hue! / 360, saturation! / 100, lightness! / 100, SRGBColorSpace).getRGB({ r: 0, g: 0, b: 0 }, SRGBColorSpace);
      [read.r, read.g, read.b].forEach((channel, at) => expect(channel).toBeCloseTo(rgb[at]!, 4));
    }
  });

  test("the forest handles are distinct points on one circle", () => {
    const { handles, radius, start, step } = fixture.forest;
    const points = Array.from({ length: handles }, (_, at) => polar(start + at * step, radius * SCALE));
    for (const point of points) expect(point.length()).toBeCloseTo(radius * SCALE, 9);
    const gap = Math.min(...points.flatMap((a, at) => points.slice(at + 1).map((b) => a.distanceTo(b))));
    const marker = radius * SCALE * 2 * 0.04;
    expect(gap).toBeGreaterThan(marker * 2);
  });
});
