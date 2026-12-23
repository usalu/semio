import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import sharp from "sharp";
import { test } from "bun:test";
import cases from "../🧫️fixtures/🔣️cases.json";

const SIZE = [160, 120] as const;
const SCALE = 3;
const PRESERVE = { contain: "xMidYMid meet", cover: "xMidYMid slice", stretch: "none" } as const;
const OWN = new Set(["text", "substitutes", "tint"]);
const folder = process.env.SEMIO_CARD_SVG;
const pictures = process.env.SEMIO_CARD_PNG;

const render = async (svg: string) => (await sharp(Buffer.from(svg), { density: 96 }).flatten({ background: "white" }).removeAlpha().raw().toBuffer({ resolveWithObject: true }));

const nested = (source: string, preserve: string) => {
  const entities = new Map([...source.matchAll(/<!ENTITY (\S+) '([^']*)'>/g)].map((match) => [match[1]!, match[2]!]));
  const body = source.slice(source.search(/<(?:svg:)?svg[\s>]/)).replace(/&(\w+);/g, (all, name: string) => entities.get(name) ?? all);
  return body.replace(/<(?:svg:)?svg(\s[^>]*)>/, (tag, attributes: string) => {
    const read = (name: string) => new RegExp(`\\s${name}='([^']*)'`).exec(attributes)?.[1];
    const view = read("viewBox") ?? `0 0 ${parseFloat(read("width")!)} ${parseFloat(read("height")!)}`;
    return tag.replace(/\s(width|height|viewBox)='[^']*'/g, "").replace(/>$/, ` width='${SIZE[0]}' height='${SIZE[1]}' viewBox='${view}' preserveAspectRatio='${preserve}'>`);
  });
};

test.skipIf(!folder)("librsvg renders each vector card like its original", async () => {
  const failures: string[] = [];
  for (const [name, content] of Object.entries(cases as Record<string, string>)) {
    if (OWN.has(name)) continue;
    const { source, fit = "contain" } = JSON.parse(content) as { source: string; fit?: keyof typeof PRESERVE };
    const [width, height] = SIZE;
    const original = await render(`<svg xmlns="http://www.w3.org/2000/svg" width="${width * SCALE}" height="${height * SCALE}" viewBox="0 0 ${width} ${height}">${nested(source, PRESERVE[fit])}</svg>`);
    const written = readFileSync(`${folder}/vector ${name}.svg`, "utf8");
    const own = await render(written.replace(`width="${width}" height="${height}"`, `width="${width * SCALE}" height="${height * SCALE}"`));
    assert.deepEqual([own.info.width, own.info.height], [original.info.width, original.info.height], name);
    if (pictures) {
      await sharp(own.data, { raw: own.info }).png().toFile(`${pictures}/${name}.own.png`);
      await sharp(original.data, { raw: original.info }).png().toFile(`${pictures}/${name}.original.png`);
    }
    let error = 0;
    let wrong = 0;
    for (let pixel = 0; pixel < own.data.length; pixel += 3) {
      const worst = Math.max(...[0, 1, 2].map((channel) => Math.abs(own.data[pixel + channel]! - original.data[pixel + channel]!)));
      for (let channel = 0; channel < 3; channel++) error += Math.abs(own.data[pixel + channel]! - original.data[pixel + channel]!);
      if (worst > 48) wrong++;
    }
    const mean = error / own.data.length / 255;
    const share = (wrong * 3) / own.data.length;
    if (mean >= 0.004 || share >= 0.004) failures.push(`${name}: mean ${mean.toFixed(5)}, share ${share.toFixed(5)}`);
  }
  assert.deepEqual(failures, []);
});
