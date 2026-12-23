/** 🔮️ Third-party oracle of the stroke history fixture: `sharp` (librsvg) renders the same discs and must show the pinned probes. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import protobuf from "protobufjs";
import { paintStroke } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/✍️editing/🟦️.ts";
import { RASTER_STROKE_PART_POINTS, rasterStrokeCoordinate, rasterStrokeParts } from "../../🟦️.ts";
import fixture from "./🔣️.json";

const { canvas, diameter, history, probes, refusal, split, seam, grid } = fixture;

/** 🖌️ The disc stroke number `index` of the history paints. */
const stroke = (index: number) => ({
  x: history.origin + ((index * history.steps[0]!) % history.modulus),
  y: history.origin + ((index * history.steps[1]!) % history.modulus),
  color: history.colorModuli.map((modulus) => Math.round(((index % modulus) * 255) / (modulus - 1))),
});

/** 🖼️ The canvas after the first `count` strokes. */
const render = (count: number) => {
  const discs = Array.from({ length: count }, (_, index) => stroke(index)).map(({ x, y, color }) => `<circle cx="${x}" cy="${y}" r="${diameter / 2}" fill="rgb(${color.join(",")})" shape-rendering="crispEdges"/>`);
  return sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${canvas}" height="${canvas}">${discs.join("")}</svg>`)).ensureAlpha().raw().toBuffer();
};

test("sharp shows the pinned probes after every stroke and after the undone ones", async () => {
  const states = [
    [await render(history.count), "after"],
    [await render(history.count - history.undone), "undone"],
  ] as const;
  for (const [pixels, state] of states) {
    for (const probe of probes) {
      const at = (probe.y * canvas + probe.x) * 4;
      expect([...pixels.subarray(at, at + 4)]).toEqual(probe[state]);
    }
  }
  expect(probes.filter((probe) => String(probe.after) !== String(probe.undone)).length).toBeGreaterThan(0);
});

/** 🔢️ The bytes protocol buffers' own zigzag varints give the grid-step deltas of `points`. */
const deltaBytes = (points: readonly (readonly [number, number])[]) => {
  const writer = protobuf.Writer.create();
  let before: [number, number] = [0, 0];
  for (const [x, y] of points) {
    const at: [number, number] = [rasterStrokeCoordinate(x) * 64, rasterStrokeCoordinate(y) * 64];
    writer.sint64(at[0] - before[0]).sint64(at[1] - before[1]);
    before = at;
  }
  return writer.finish().length;
};

/** 🐍️ The longest stroke of the fixture. */
const longest = () =>
  Array.from({ length: split.points }, (_, index): [number, number] => {
    const { origin, row, rows, rowStep, fraction } = split.path;
    const line = Math.floor(index / row);
    const across = line % 2 === 0 ? index % row : row - 1 - (index % row);
    const off = (index % fraction) / fraction;
    return [origin + across + off, origin + ((line * rowStep) % rows) + off];
  });

test("the grid rounds a drawn coordinate once", () => {
  for (const { drawn, stored } of grid) expect(rasterStrokeCoordinate(drawn)).toBe(stored);
});

test("the longest stroke is cut into parts that share their ends and each fit one sync message", () => {
  expect(RASTER_STROKE_PART_POINTS).toBe(split.partPoints);
  const points = longest();
  const parts = rasterStrokeParts(split.points);
  expect(parts.length).toBe(split.parts);
  expect(parts[0]![0]).toBe(0);
  expect(parts.at(-1)![1]).toBe(split.points);
  for (const [index, [from, to]] of parts.entries()) {
    if (index > 0) expect(from).toBe(parts[index - 1]![1] - 1);
    expect(deltaBytes(points.slice(from, to))).toBeLessThan(refusal.capacity);
  }
  expect(deltaBytes(points)).toBeLessThan(split.points * 4);
});

test("only the leaf that skipped the parts outgrows one sync message", () => {
  expect(refusal.capacity).toBe(256 * 1024 - 4096);
  for (const row of refusal.strokes) {
    const points = Array.from({ length: row.points }, (_, index): [number, number] => {
      const at = row.jump * (index % 2) + (index % 64) / 64;
      return [at, at];
    });
    expect(deltaBytes(points) > refusal.capacity).toBe(row.refused);
  }
});

test("sharp gives one half opaque coverage to a whole path and darkens the joints of separate ones", async () => {
  const render = async (paths: number[][][]) => {
    const lines = paths.map((points) => `<polyline points="${points.map((point) => point.join(",")).join(" ")}" fill="none" stroke="black" stroke-opacity="${seam.brush.opacity}" stroke-width="${seam.brush.size}" stroke-linecap="round" stroke-linejoin="round"/>`);
    return sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${canvas}" height="${canvas}">${lines.join("")}</svg>`)).ensureAlpha().raw().toBuffer();
  };
  const ends = [0, ...seam.cuts, seam.points.length - 1];
  const whole = await render([seam.points]);
  const apart = await render(ends.slice(1).map((to, index) => seam.points.slice(ends[index]!, to + 1)));
  for (const { x, y, alpha } of seam.hardProbes) expect(Math.abs(whole[(y * canvas + x) * 4 + 3]! - alpha)).toBeLessThanOrEqual(1);
  const joint = seam.points[seam.cuts[0]!]!;
  const at = ((joint[1]! - 1) * canvas + joint[0]! - 1) * 4 + 3;
  expect(apart[at]!).toBeGreaterThan(whole[at]! + 32);

  const brush = { ...seam.brush, hardness: 1, color: seam.brush.color.map((channel) => channel * 255) as [number, number, number, number] };
  const ours = await paintStroke({ width: canvas, height: canvas, pixels: new Uint8Array(canvas * canvas * 4) }, seam.points as [number, number][], brush);
  for (const { x, y, alpha } of seam.hardProbes) expect(ours.pixels[(y * canvas + x) * 4 + 3]!).toBe(alpha);
});
