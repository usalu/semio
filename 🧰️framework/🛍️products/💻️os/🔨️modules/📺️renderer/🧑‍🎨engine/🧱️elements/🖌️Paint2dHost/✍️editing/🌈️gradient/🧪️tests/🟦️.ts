/** 🧪️ Gradient drafts, their dispatch and their geometry against an independent SVG renderer. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "./🔣️.json";
import { gradientArgs, gradientColorStops, gradientGeometry, gradientKey, type GradientDraft } from "../🟦️.ts";
import type { PaintTools } from "../../🖌️tools/🟦️.ts";

const tools = fixture.tools as unknown as PaintTools;

for (const row of fixture.keyboard) test(`gradient keyboard: ${row.name}`, () => {
  let draft: GradientDraft | null = null, args: unknown = null;
  const outcomes = row.keys.map(([key, shift]) => {
    const step = gradientKey(draft, key as string, shift as boolean, null, fixture.extent)!;
    draft = step.draft;
    if (step.commit) args = gradientArgs("p", step.commit, tools);
    return step.outcome;
  });
  expect(outcomes).toEqual(row.outcomes as never);
  expect(args).toEqual(row.args);
});

test("other keys leave the gradient draft to the editor", () => {
  expect(gradientKey(null, "a", false, null, fixture.extent)).toBeNull();
});

for (const row of fixture.renders) test(`${row.shape} gradient geometry matches the SVG renderer`, async () => {
  const geometry = gradientGeometry(row.shape as PaintTools["gradientShape"], { start: row.start as [number, number], end: row.end as [number, number], stage: "drag" });
  const stops = gradientColorStops(tools).map(([offset, color]) => `<stop offset="${offset}" stop-color="${color.slice(0, 7)}"/>`).join("");
  const paint = geometry.shape === "radial"
    ? `<radialGradient id="g" gradientUnits="userSpaceOnUse" cx="${geometry.x}" cy="${geometry.y}" r="${geometry.radius}">${stops}</radialGradient>`
    : `<linearGradient id="g" gradientUnits="userSpaceOnUse" x1="${geometry.x0}" y1="${geometry.y0}" x2="${geometry.x1}" y2="${geometry.y1}">${stops}</linearGradient>`;
  const { width, height } = fixture.extent;
  const data = await sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}"><defs>${paint}</defs><rect width="100%" height="100%" fill="url(#g)"/></svg>`)).ensureAlpha().raw().toBuffer();
  for (const sample of row.samples) expect(Math.abs(data[(sample.at[1]! * width + sample.at[0]!) * 4]! - sample.grey)).toBeLessThanOrEqual(4);
});
