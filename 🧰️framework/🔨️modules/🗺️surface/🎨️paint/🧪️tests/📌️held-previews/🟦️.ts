/** 📌️ The held preview fixtures of the native host, run by the React host's ledger, and the patch views the native host must
 * show, recomposited by Sharp. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import { HeldPreviews, type PressLedger } from "../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/📌️held-previews/🟦️.ts";
import fixture from "../🧫️fixtures/📌️held-previews/🔣️.json";

type Picture = { named: string; shown: string | null };
type Step = { add?: { press: string; layer: string; target: string; seen: string }; publication?: { presses?: Record<string, PressLedger>; pictures: Record<string, Picture> }; ends?: string[] };

const picture = (pictures: Record<string, Picture>) => (layer: string, target: string) => {
  const found = pictures[`${layer}/${target}`];
  return found && { named: found.named, shown: found.shown ?? undefined };
};

test.each((fixture.ledger as { name: string; steps: Step[] }[]).map((entry) => [entry.name, entry.steps] as const))("%s", (_name, steps) => {
  const held = new HeldPreviews();
  for (const step of steps) {
    if (step.add) held.add(step.add.press, step.add.layer, step.add.target as "pixels", step.add.seen);
    else expect(held.observe({ presses: step.publication!.presses, picture: picture(step.publication!.pictures) }).map((entry) => entry.press)).toEqual(step.ends!);
  }
});

test("lagging images end exactly the presses they contain", () => {
  const { layer, strokes, lag } = fixture.sequence;
  const held = new HeldPreviews();
  const applied: string[] = [];
  const observe = (named: number, shown: number) => held.observe({ presses: { [layer]: { applied } }, picture: () => ({ named: `d${named}`, shown: `d${shown}` }) });
  for (let stroke = 1; stroke <= strokes; stroke += 1) {
    held.add(`s${stroke}`, layer, "pixels", "d0");
    applied.push(`s${stroke}`);
    observe(stroke, Math.max(stroke - lag, 0));
    expect(held.entries.map((entry) => entry.press)).toEqual(applied.slice(-Math.min(stroke, lag)));
  }
  observe(strokes, strokes);
  expect(held.entries).toEqual([]);
});

test("the patch views are what Sharp composites", async () => {
  const { size, base, strokes, views, refused } = fixture.composite;
  const [width, height] = size as [number, number];
  const solid = (rgba: number[], w: number, h: number) => Buffer.from(Array.from({ length: w * h }, () => rgba).flat());
  const render = async (presses: string[]) => {
    let pixels = solid(base, width, height);
    for (const stroke of strokes.filter((stroke) => presses.includes(stroke.press))) {
      const [left, top, right, bottom] = stroke.rect as [number, number, number, number];
      const raw = { width: right - left, height: bottom - top, channels: 4 as const };
      pixels = await sharp(pixels, { raw: { width, height, channels: 4 } })
        .composite([{ input: solid(stroke.rgba, raw.width, raw.height), raw, left, top, blend: stroke.blend === "erase" ? "dest-out" : "over" }])
        .raw()
        .toBuffer();
    }
    return pixels;
  };
  const near = (actual: Buffer, expected: number[]) => expect(Math.max(...expected.map((value, at) => Math.abs(actual[at]! - value)))).toBeLessThanOrEqual(2);
  for (const view of views) near(await render(strokes.map((stroke) => stroke.press)), view.rgba);
  near(await render(strokes.map((stroke) => stroke.press).filter((press) => press !== refused.press)), refused.rgba);
});
