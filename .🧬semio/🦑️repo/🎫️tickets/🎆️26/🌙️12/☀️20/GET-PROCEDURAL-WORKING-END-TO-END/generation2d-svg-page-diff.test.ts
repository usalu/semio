/** 🔍️ Which pixels of a reviewed SVG page differ between librsvg and the preview painter, per page and per scene node. */
import { test } from "bun:test";
import { mkdirSync } from "node:fs";
import { createCanvas, Path2D } from "@napi-rs/canvas";
import sharp from "sharp";
import { paintDrawingScene } from "../../../../../../../🧰️framework/🔨️modules/◻️2d/🟦️.ts";
import fixture from "../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🖼️svg-page/🔣️.json";

Object.assign(globalThis, { Path2D });

const premultiplied = (pixels: ArrayLike<number>, at: number) => [0, 1, 2, 3].map((channel) => (channel === 3 ? pixels[at + 3]! : Math.round((pixels[at + channel]! * pixels[at + 3]!) / 255)));

async function compare(label: string, svg: string, scenes: unknown[], [x, y]: number[], out?: string) {
  const { data, info } = await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  const canvas = createCanvas(info.width, info.height);
  const context = canvas.getContext("2d");
  context.translate(x!, y!);
  for (const scene of scenes) paintDrawingScene(context as unknown as CanvasRenderingContext2D, scene as never, { clear: false });
  const expected = context.getImageData(0, 0, info.width, info.height).data;
  let painted = 0;
  const differing: { x: number; y: number; svg: number[]; canvas: number[] }[] = [];
  for (let at = 0; at < data.length; at += 4) {
    if (expected[at + 3]! > 0) painted += 1;
    const ours = premultiplied(data, at);
    const theirs = premultiplied(expected, at);
    if (ours.some((value, channel) => Math.abs(value - theirs[channel]!) > 48)) differing.push({ x: (at / 4) % info.width, y: Math.floor(at / 4 / info.width), svg: ours, canvas: theirs });
  }
  console.log(label, "painted", painted, "differing", differing.length, (differing.length / painted).toFixed(4));
  for (const pixel of differing.slice(0, 80)) console.log("  ", pixel.x, pixel.y, "svg", pixel.svg.join(","), "canvas", pixel.canvas.join(","));
  if (out) {
    const map = Buffer.alloc(info.width * info.height * 3 * 1, 255);
    for (let at = 0; at < data.length; at += 4) {
      const alpha = expected[at + 3]! / 255;
      for (let channel = 0; channel < 3; channel += 1) map[(at / 4) * 3 + channel] = Math.round(expected[at + channel]! * alpha * 0.4 + 255 * (1 - alpha * 0.4));
    }
    for (const pixel of differing) map.set([255, 0, 0], (pixel.y * info.width + pixel.x) * 3);
    const raw = { raw: { width: info.width, height: info.height, channels: 3 as const } };
    const ours = await sharp(Buffer.from(svg)).flatten({ background: "#fff" }).png().toBuffer();
    const theirs = await sharp(Buffer.from(expected.buffer), { raw: { width: info.width, height: info.height, channels: 4 } }).flatten({ background: "#fff" }).png().toBuffer();
    const panels = [ours, theirs, await sharp(map, raw).png().toBuffer()];
    await sharp({ create: { width: info.width * 3 + 16, height: info.height, channels: 3, background: "#888" } })
      .composite(panels.map((input, index) => ({ input, left: index * (info.width + 8), top: 0 })))
      .png()
      .toBuffer()
      .then((buffer) => sharp(buffer).resize({ width: (info.width * 3 + 16) * 6, kernel: "nearest" }).toFile(out));
  }
}

test("print the differing pixels of every raster page, whole and per element", async () => {
  const out = `${import.meta.dirname}/🗑️generated`;
  mkdirSync(out, { recursive: true });
  for (const [index, page] of fixture.pages.entries()) {
    if (!page.raster) continue;
    await compare(page.name, page.svg, page.scenes, page.translation, `${out}/page-${index}.png`);
    const head = page.svg.slice(0, page.svg.indexOf(">", page.svg.indexOf("<g ")) + 1);
    const elements = [...page.svg.matchAll(/(<defs>.*?<\/defs>)*<path [^>]*\/>/g)].map((match) => match[0]);
    const nodes = page.scenes.flatMap((scene) => scene.nodes);
    for (const [at, element] of elements.entries()) await compare(`element ${at}`, `${head}${element}</g></svg>`, [{ width: 512, height: 512, nodes: [nodes[at]] }], page.translation);
  }
});
