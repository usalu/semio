/** 🌓️ The exposure-sharpness fixture against mathjs: Scharr energy over squared brightness, the same at every exposure. */
import { expect, test } from "bun:test";
import { add, dot, mean, square } from "mathjs";
import fixture from "../🧫️fixtures/🌓️exposure-sharpness.json";

const ALONG = [-3, 0, 3, -10, 0, 10, -3, 0, 3].map((weight) => weight / 32);
const DOWN = [-3, -10, -3, 0, 0, 0, 3, 10, 3].map((weight) => weight / 32);
const wrap = (value: number, side: number) => ((value % side) + side) % side;
const mirror = (value: number, side: number) => (value < 0 ? -1 - value : value >= side ? 2 * side - 1 - value : value);

export function sharpness(side: number, gain: number, blur: number): number {
  const base = (x: number, y: number) => 40 + ((wrap(x, side) * 7 + wrap(y, side) * 13) % 11) * 16;
  const window = Array.from({ length: 2 * blur + 1 }, (_, index) => index - blur);
  const cells = Array.from({ length: side * side }, (_, index) => [index % side, Math.floor(index / side)]);
  const levels = cells.map(([x, y]) => Math.round(gain * mean(window.flatMap((dy) => window.map((dx) => base(x + dx, y + dy))))) / 255);
  const energy = mean(cells.map(([x, y]) => {
    const patch = [-1, 0, 1].flatMap((dy) => [-1, 0, 1].map((dx) => levels[mirror(y + dy, side) * side + mirror(x + dx, side)]));
    return add(square(dot(ALONG, patch)), square(dot(DOWN, patch))) as number;
  }));
  return energy / square(mean(levels));
}

test("the fixture scores are mathjs's and only blurred photos fall below the gate", () => {
  for (const { gain, blur, sharpness: expected, accepted } of fixture.photos) {
    const score = sharpness(fixture.side, gain, blur);
    expect(Math.abs(score - expected) / expected, `${gain} ${blur}`).toBeLessThan(1e-6);
    expect(score >= 0.3 * fixture.photos[0].sharpness).toBe(accepted);
  }
});
