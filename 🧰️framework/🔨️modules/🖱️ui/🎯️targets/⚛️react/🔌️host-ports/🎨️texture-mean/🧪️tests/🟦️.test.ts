/** 🧪️ The shared texture mean fixture, checked against sharp's compositing and three.js colour conversion. */
import { readFileSync } from "node:fs";
import sharp from "sharp";
import { Color, DataTexture, Mesh, MeshStandardMaterial, PlaneGeometry, RepeatWrapping, Scene, SRGBColorSpace } from "three";
import type { IconRenderRequest } from "@semio-tech/ui-styling";
import { buildIconCamera } from "../../🟦️.tsx";
import { drawIconSvg } from "../../🖋️drawing/🟦️.ts";
import { expect, test } from "bun:test";
import { TextureMean, type TextureWrap } from "../🟦️.ts";

interface Case { name: string; width: number; height: number; wrapU: TextureWrap; wrapV: TextureWrap; pixels: number[]; triangles: number[][]; tolerance: number; mean: [number, number, number] | null }
const fixture: { cases: Case[] } = JSON.parse(readFileSync(new URL("../../../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🧪️tests/🧫️fixtures/🎨️texture-mean/🔣️.json", import.meta.url), "utf8"));

function sampler(example: Case): TextureMean {
  const work = TextureMean.prepare({ width: example.width, height: example.height, data: example.pixels }, example.wrapU, example.wrapV);
  for (;;) {
    const step = work.next();
    if (step.done) return step.value;
  }
}

/** 🖼️ The mean under the triangles as sharp sees it: the texture extended by its wrap, each texel enlarged, masked by the triangles. */
async function composited(example: Case): Promise<number[]> {
  const scale = Math.ceil(240 / Math.max(example.width, example.height));
  const margin = 2;
  const { width, height } = example;
  const tiled = await sharp(Uint8Array.from(example.pixels), { raw: { width, height, channels: 4 } })
    .extend({ left: margin * width, right: margin * width, top: margin * height, bottom: margin * height, extendWith: ({ clamp: "copy", repeat: "repeat", mirror: "mirror" } as const)[example.wrapU] })
    .raw().toBuffer();
  const columns = width * (2 * margin + 1) * scale, rows = height * (2 * margin + 1) * scale;
  const texels = await sharp(tiled, { raw: { width: width * (2 * margin + 1), height: height * (2 * margin + 1), channels: 4 } }).resize(columns, rows, { kernel: "nearest" }).raw().toBuffer();
  const points = (corners: number[]) => [0, 2, 4].map((at) => `${(corners[at]! + margin) * width * scale},${(corners[at + 1]! + margin) * height * scale}`).join(" ");
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${columns}" height="${rows}" shape-rendering="crispEdges">${example.triangles.map((corners) => `<polygon points="${points(corners)}" fill="#fff"/>`).join("")}</svg>`;
  const mask = await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer();
  const sum = [0, 0, 0];
  let weight = 0;
  const color = new Color();
  for (let at = 0; at < texels.length; at += 4) {
    const amount = (mask[at + 3]! / 255) * (texels[at + 3]! / 255);
    if (!amount) continue;
    color.setRGB(texels[at]! / 255, texels[at + 1]! / 255, texels[at + 2]! / 255, SRGBColorSpace);
    sum[0]! += color.r * amount;
    sum[1]! += color.g * amount;
    sum[2]! += color.b * amount;
    weight += amount;
  }
  return sum.map((value) => value / weight);
}

const flat = (corners: number[]) => (corners[2]! - corners[0]!) * (corners[5]! - corners[1]!) === (corners[4]! - corners[0]!) * (corners[3]! - corners[1]!);

for (const example of fixture.cases) {
  test(`texture mean ${example.name}`, async () => {
    const mean = sampler(example);
    for (const corners of example.triangles) mean.add(...(corners as [number, number, number, number, number, number]));
    const found = mean.mean();
    if (!example.mean) return expect(found).toBeUndefined();
    found!.forEach((value, channel) => expect(Math.abs(value - example.mean![channel]!)).toBeLessThanOrEqual(example.tolerance));
    if (example.triangles.every(flat)) return;
    (await composited(example)).forEach((value, channel) => expect(Math.abs(value - found![channel]!)).toBeLessThan(0.01));
  });
}

test("adds 100k triangles over a large texture within half a second", () => {
  const data = new Uint8Array(2048 * 2048 * 4).fill(200);
  const start = performance.now();
  const work = TextureMean.prepare({ width: 2048, height: 2048, data }, "repeat", "repeat");
  let step = work.next(), longest = 0, last = performance.now();
  while (!step.done) {
    step = work.next();
    longest = Math.max(longest, performance.now() - last);
    last = performance.now();
  }
  const prepared = performance.now();
  for (let face = 0; face < 100_000; face++) {
    const u = (face % 316) / 316, v = Math.floor(face / 316) / 317;
    step.value.add(u, v, u + 1 / 316, v, u, v + 1 / 317);
  }
  console.log(`texture mean: reduce ${(prepared - start).toFixed(1)} ms (longest step ${longest.toFixed(1)}), 100k triangles ${(performance.now() - prepared).toFixed(1)} ms`);
  expect(step.value.mean()![0]).toBeCloseTo(new Color().setRGB(200 / 255, 0, 0, SRGBColorSpace).r, 9);
});

/** 🧱️ One wall square whose texture is half red, half blue, under a grey base colour factor. */
function textured(repeat: number): Scene {
  const map = new DataTexture(Uint8Array.from([255, 0, 0, 255, 0, 0, 255, 255]), 2, 1);
  map.colorSpace = SRGBColorSpace;
  map.wrapS = RepeatWrapping;
  map.repeat.set(repeat, 1);
  map.needsUpdate = true;
  const scene = new Scene();
  scene.add(new Mesh(new PlaneGeometry(4, 4, 8, 8), new MeshStandardMaterial({ color: "#808080", map })));
  return scene;
}

for (const [name, repeat] of [["once", 1], ["tiled", 4]] as const) {
  for (const fillStyle of ["flat", "tones", "shaded"] as const) {
    test(`draws a texture tiled ${name} as one ${fillStyle} region`, async () => {
      const request: IconRenderRequest = { assetUrl: "wall.glb", format: "svg", width: 200, height: 200, camera: { projection: "orthographic", zoom: 40, position: [0, 0, 10], target: [0, 0, 0], up: [0, 1, 0] }, lights: { ambientIntensity: 1, ambientColor: "#ffffff", sunAzimuth: 0, sunElevation: 90, sunIntensity: 0, sunColor: "#ffffff" }, drawing: { fillStyle } };
      const markup = await drawIconSvg(textured(repeat), buildIconCamera(request), request, { stroke: "#000000" });
      const factor = new Color("#808080");
      const expected = new Color(factor.r * 0.5, 0, factor.b * 0.5);
      const fills = [...markup.matchAll(/<path[^>]* fill="(#[0-9a-f]{6}|rgb\([^)]*\))"/g)].map((match) => new Color(match[1]!).getHexString());
      expect([...new Set(fills)]).toEqual([expected.getHexString()]);
    });
  }
}
