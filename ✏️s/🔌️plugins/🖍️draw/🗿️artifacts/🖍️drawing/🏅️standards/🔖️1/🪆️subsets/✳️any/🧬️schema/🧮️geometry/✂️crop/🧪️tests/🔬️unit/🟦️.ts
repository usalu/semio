/** ✂️ Crop cases shared with Rust; Sharp independently sizes fill and fit and extracts every authored crop. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "../../../../../🧪️tests/🧫️fixtures/🧮️geometry/✂️crop/🔣️.json";
import { imageCropPan, imageCropResize, imageFill, imageFit, imageReset, imageSourceRectangle, type ImageRect } from "../../🟦️.ts";

type Pair = [number, number];
const picture = ([width, height]: Pair) => sharp({ create: { width, height, channels: 3, background: "#000" } }).png();
const resized = async (asset: Pair, [width, height]: Pair, fit: "inside" | "outside") => (await sharp(await picture(asset).toBuffer()).resize(width, height, { fit }).toBuffer({ resolveWithObject: true })).info;

for (const row of fixture.fill) test(`fill: ${row.name}`, async () => {
  const actual = imageFill(row.asset as Pair, row.frame as Pair)!;
  expect(actual).toEqual(row.expected as ReturnType<typeof imageFill> & object);
  const covered = await resized(row.asset as Pair, row.frame as Pair, "outside");
  const scale = covered.width / row.asset[0]!;
  const [, , width, height] = actual.crop ?? [0, 0, row.asset[0]!, row.asset[1]!];
  expect([width * scale, height * scale]).toEqual(row.frame);
});

for (const row of fixture.fit) test(`fit: ${row.name}`, async () => {
  const actual = imageFit(row.asset as Pair, row.frame as Pair)!;
  expect(actual).toEqual(row.expected as ReturnType<typeof imageFit> & object);
  const inside = await resized(row.asset as Pair, row.frame as Pair, "inside");
  expect(actual.size).toEqual([inside.width, inside.height]);
});

test("reset", () => {
  for (const row of fixture.reset) expect(imageReset(row.asset as Pair)).toEqual(row.expected as ReturnType<typeof imageReset>);
});

for (const [kind, rows] of [["resize", fixture.resize], ["pan", fixture.pan]] as const) for (const row of rows) test(`${kind}: ${row.name}`, async () => {
  const crop = row.crop as ImageRect | null;
  const actual = kind === "resize"
    ? imageCropResize(row.asset as Pair, crop, row.frame as Pair, (row as { handle: number }).handle, row.delta as Pair)!
    : imageCropPan(row.asset as Pair, crop, row.frame as Pair, row.delta as Pair)!;
  expect(actual).toEqual(row.expected as ReturnType<typeof imageFill> & object);
  if (!actual.crop) return;
  const [left, top, width, height] = actual.crop;
  const extracted = (await sharp(await picture(row.asset as Pair).toBuffer()).extract({ left, top, width, height }).toBuffer({ resolveWithObject: true })).info;
  expect([extracted.width, extracted.height]).toEqual([width, height]);
});

test("the whole picture around a crop", () => {
  for (const row of fixture.source) expect(imageSourceRectangle(row.asset as Pair, row.crop as ImageRect, row.frame as Pair)).toEqual(row.expected as ImageRect);
});
