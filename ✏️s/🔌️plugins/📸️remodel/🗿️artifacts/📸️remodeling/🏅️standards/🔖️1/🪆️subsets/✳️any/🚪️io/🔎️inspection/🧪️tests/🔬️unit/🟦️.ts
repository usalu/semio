/** 🧪️ d3 (third-party) draws the same colours and layout, ajv accepts the stored forms and pngjs reads the pictures. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { scaleLinear } from "d3-scale";
import { interpolateViridis } from "d3-scale-chromatic";
import { PNG } from "pngjs";
import schema from "../../🧬️schema/🔣️.json";
import table from "../🧫️fixtures/🔣️.json";

const rgb = (text: string) => (text.startsWith("#") ? [1, 3, 5].map((at) => Number.parseInt(text.slice(at, at + 2), 16)) : text.match(/\d+/g)!.map(Number));
const stops = [0, 0.25, 0.5, 0.75, 1];
const channels = [0, 1, 2].map((channel) => scaleLinear().domain(stops).range(stops.map((stop) => rgb(interpolateViridis(stop))[channel]!)).clamp(true));
const colour = (t: number) => channels.map((channel) => Math.round(channel(t)));

test("the ramp is d3's viridis at its five stops", () => {
  expect(table.ramp.at.map(colour)).toEqual(table.ramp.colours);
});

test("the depth and confidence pixels follow from the maps", () => {
  const { depth, confidence, nearest, farthest } = table.depth;
  expect(depth.map((value) => (value > 0 ? colour((farthest - value) / (farthest - nearest)) : [0, 0, 0]))).toEqual(table.depth.depthPixels);
  expect(confidence.map((value) => (value > 0 ? colour(value) : [0, 0, 0]))).toEqual(table.depth.confidencePixels);
  const png = new PNG({ width: table.depth.width, height: table.depth.height });
  table.depth.depthPixels.forEach((pixel, at) => png.data.set([...pixel, 255], at * 4));
  expect([...PNG.sync.read(PNG.sync.write(png)).data.subarray(0, 4)]).toEqual([...table.depth.depthPixels[0]!, 255]);
});

test("picture sizes keep the aspect within 320 pixels", () => {
  for (const { from, to } of table.extents) {
    const scale = scaleLinear().domain([0, Math.max(...from)]).range([0, Math.min(320, Math.max(...from))]);
    expect(from.map((side) => Math.round(scale(side)))).toEqual(to);
  }
});

test("the match segments join the two pictures", () => {
  const { pixels, firstExtent, secondExtent, gap, segments } = table.pairs;
  const left = -(firstExtent[0]! + gap + secondExtent[0]!) / 2;
  const right = left + firstExtent[0]! + gap;
  const fraction = (value: number, side: number) => scaleLinear().domain([0, side]).range([0, 1]).clamp(true)(value);
  const stored = pixels.flatMap(([x1, y1, x2, y2]) => [fraction(x1!, firstExtent[0]!), fraction(y1!, firstExtent[1]!), fraction(x2!, secondExtent[0]!), fraction(y2!, secondExtent[1]!)]);
  stored.forEach((value, at) => expect(value).toBeCloseTo(table.pairs.stored[at]!, 5));
  const back = stored.map((value, at) => value * [firstExtent[0]!, firstExtent[1]!, secondExtent[0]!, secondExtent[1]!][at % 4]!);
  [0, 4].forEach((row, at) => {
    expect(left + back[row]!).toBeCloseTo(segments[at * 2]![0]!, 5);
    expect(back[row + 1]! - firstExtent[1]! / 2).toBeCloseTo(segments[at * 2]![1]!, 5);
    expect(right + back[row + 2]!).toBeCloseTo(segments[at * 2 + 1]![0]!, 5);
    expect(back[row + 3]! - secondExtent[1]! / 2).toBeCloseTo(segments[at * 2 + 1]![1]!, 5);
  });
});

test("a zoom window is the clamped window around its centre", () => {
  for (const { centre, side, edge, origin } of table.crops) expect(scaleLinear().domain([0, Math.max(0, side - edge)]).range([0, Math.max(0, side - edge)]).clamp(true)(Math.round(centre * side) - edge / 2)).toBe(origin);
});

test("the schema accepts the stored forms and refuses an unknown member", () => {
  const ajv = new Ajv({ strict: false });
  ajv.addSchema(schema, "inspection");
  const valid = (name: string, value: unknown) => ajv.validate(`inspection#/$defs/${name}`, value);
  expect(valid("PointQuality", { count: 1, reprojectionErrorPx: "AACAPg==", viewCount: "AgA=" })).toBe(true);
  expect(valid("DepthViews", { omitted: 0, views: [{ streamId: "s", frameIndex: 0, width: 3, height: 2, nearest: 2, farthest: 4, depthPng: "AA==", confidencePng: "AA==" }] })).toBe(true);
  expect(valid("MatchPairs", { omitted: 0, pairs: [{ first: { streamId: "s", frameIndex: 0 }, second: { streamId: "s", frameIndex: 1 }, pixels: table.pairs.stored }] })).toBe(true);
  expect(valid("MatchPairs", { omitted: 0, pairs: [], extra: 1 })).toBe(false);
});

test("ajv takes the same number arguments for whole and non-negative", () => {
  const ajv = new Ajv();
  for (const { value, text } of table.numberArgs) expect(ajv.validate({ type: "integer", minimum: 0 }, value) ? String(value) : "").toBe(text);
});
